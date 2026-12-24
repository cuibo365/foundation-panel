//! 自研配对握手：在 Rust 里直接跑完 NvHTTP 配对，不再拉起 `moonlight pair`。
//!
//! 现在的流程（[`super::pair_host`]）要起一个 Moonlight 进程，成功后它会停在
//! 「Pairing completed」对话框上，只能 kill 掉，视觉上闪一下；而且客户端证书
//! 是否落盘还要靠轮询 ini 去猜。这里把协议自己实现一遍，两个问题一起消失。
//!
//! # 协议（对照 `moonlight-qt/app/backend/nvpairingmanager.cpp`）
//!
//! Sunshine 的 `appversion` 首段 >= 7，所以一律 SHA-256，hash 长度 32：
//!
//! | 阶段 | 请求参数 | 响应 |
//! |---|---|---|
//! | 1 | `phrase=getservercert&salt=<hex16>&clientcert=<hex(PEM)>` | `plaincert`（hex(PEM)）**响应会挂起直到 PIN 被批准** |
//! | 2 | `clientchallenge=<hex(AES(challenge16))>` | `challengeresponse` = AES(serverHash32 ‖ serverChallenge16) |
//! | 3 | `serverchallengeresp=<hex(AES(SHA256(serverChallenge ‖ 本机证书签名 ‖ clientSecret)))>` | `pairingsecret` = serverSecret16 ‖ serverSig256 |
//! | 4 | `clientpairingsecret=<hex(clientSecret16 ‖ RSA签名(clientSecret))>` | `paired=1` |
//! | 5 | HTTPS + mTLS：`phrase=pairchallenge` | `paired=1` |
//!
//! 关键常量：
//!
//! ```text
//! aesKey  = SHA256(salt ‖ pin)[0..16]
//! 加密    = AES-128-ECB，**不做填充**（数据长度天然是 16 的倍数）
//! 签名    = RSA PKCS#1 v1.5 + SHA-256
//! 证书字段 = hex(PEM 文本)，不是 base64
//! ```
//!
//! # 本模块的边界
//!
//! 只做协议，不碰 UI、不碰 ini 写入（那在 [`super::ini`]）。输入一个已有的
//! 客户端身份，输出服务端证书与标识；要不要落盘、怎么提示用户，由调用方决定。
//!
//! PIN 的送达方式由对端版本决定（[`super::flavor::PairFlavor`]）：
//! 官方版本模块生成 PIN 并**自动**提交给对端代理（`POST /peer/pin`，
//! 免人工）；基地版先 `POST /peer/qr-pair` 预取扫码配对的预置 PIN，
//! stage#1 由服务端自动消费、免提交免轮询。认证都是网络名/密钥
//! （[`super::Creds`] 的字段语义，2026-12-18 改版后即网络凭据）。
//!
//! 状态：已接进 [`super::pair_host`]，但默认关闭 —— 设
//! `EASY_REMOTE_PAIR_MODE=handshake` 才走这条路径，失败会自动回退到
//! moonlight 流程。真机验证通过后把开关去掉即可成为默认。

use super::ini::ClientIdentity;
use super::xml;
use super::Creds;
use anyhow::{anyhow, bail, Context, Result};
use std::time::{Duration, Instant};

use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs1v15::{Signature as RsaSignature, SigningKey, VerifyingKey};
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::RsaPrivateKey;
use sha2::{Digest, Sha256};
use x509_parser::prelude::{FromDer, X509Certificate};

/// SHA-256 的输出长度（gen7+）。
const HASH_LEN: usize = 32;
/// 双方各生成一个 16 字节 secret。
const SECRET_LEN: usize = 16;
/// 单个阶段请求的超时。stage#1 除外，它会挂起到 PIN 通过。
const STAGE_TIMEOUT: Duration = Duration::from_secs(8);
/// stage#1 的超时：要覆盖「等挂起会话出现 + 提交 PIN + 服务端跑完 stage#4」。
const STAGE1_TIMEOUT: Duration = Duration::from_secs(30);
/// 轮询 `GET /api/pin` 等挂起会话的上限。
const PENDING_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// 握手成功后拿到的全部事实。
#[derive(Debug, Clone)]
pub struct Outcome {
    pub pin: String,
    /// 服务端证书 PEM，要写进 ini 的 `srvcert`。
    pub server_cert_pem: String,
    /// 服务端 uniqueid（`serverinfo.root.uniqueid`），要写进 ini 的 `uuid`。
    pub server_uuid: String,
    pub hostname: String,
    pub elapsed_ms: u64,
}

/// 跑完整配对。`ip` 是隧道内虚拟 IP，`http_port` 是 Sunshine 的 GameStream
/// base（= 对端 WebUI 端口 − 1，控制端从发现服务反推得到，不固定 48989）。
/// `web_base` 是对端发现端口根地址（`http://{ip}:48979`；请求侧按
/// `/peer/qr-pair`、`/peer/pin` 拼接，2026-12-18 改版后 Web UI 请求一律走
/// 代理，不再直连对端 Web UI）；
/// `flavor` 决定 PIN 的送达方式（见 flavor 模块）。
pub async fn pair(
    ip: &str,
    http_port: u16,
    web_base: &str,
    identity: &ClientIdentity,
    client_name: &str,
    creds: &Creds,
    flavor: super::flavor::PairFlavor,
) -> Result<Outcome> {
    let started = Instant::now();
    let https_port = super::probe::https_port(http_port)
        .ok_or_else(|| anyhow!("端口 {http_port} 无法推导 GameStream HTTPS 端口"))?;

    // --- 本机身份 ---
    let cert_der = pem_to_der(&identity.cert_pem).context("解析本机客户端证书失败")?;
    let own_cert_sig = cert_signature(&cert_der)?;
    let private_key = load_private_key(&identity.key_pem)?;
    let client = build_client(identity)?;

    // --- 派生 AES 密钥 ---
    // 基地版：先到对端 Web UI 预取扫码配对的预置 PIN（120 秒有效，一次性）；
    // 官方版：PIN 本机现生成，等 stage#1 挂起后经 POST /api/pin 批准。
    let preset_pin = flavor.acquire_preset_pin(&client, web_base, creds).await?;
    let pin = match &preset_pin {
        Some(p) => p.clone(),
        None => random_pin(),
    };
    let salt = random_bytes::<16>();
    let aes_key = derive_aes_key(&salt, &pin);

    // --- stage 1：发请求 ---
    //
    // 官方版：Sunshine 收到 getservercert 后建会话并**不响应**，直到
    // `POST /api/pin` 把 PIN 批下来（`nvhttp.cpp:1014` → `pin()` →
    // `write_pairing_response`）。所以必须并发：一边等响应，一边提交 PIN。
    // 基地版：预置 PIN 已经挂在服务端上，`getservercert` 从私网来会被
    // **自动消费**（nvhttp/pairing.cpp:415），stage1 立即返回，无需并发。
    let stage1_url = pair_url(
        "http",
        ip,
        http_port,
        identity.uniqueid(),
        &[
            ("devicename", client_name.to_string()),
            ("updateState", "1".to_string()),
            ("phrase", "getservercert".to_string()),
            ("salt", hex(&salt)),
            ("clientcert", hex(identity.cert_pem.as_bytes())),
        ],
    );

    let stage1_client = client.clone();
    let mut stage1 = tokio::spawn(async move {
        let resp = stage1_client
            .get(&stage1_url)
            // Sunshine 每个 /pair 响应后都会主动断开连接（nvhttp.cpp 的
            // `close_connection_after_response`），但不回 `Connection: close`
            // 响应头。reqwest 的连接池感知不到，会把刚被服务端关掉的死连接
            // 复用给下一个请求 → `connection closed before message completed`。
            // 请求端声明 close 让 hyper 用完即弃，每条请求都开新连接。
            .header(reqwest::header::CONNECTION, "close")
            .timeout(STAGE1_TIMEOUT)
            .send()
            .await
            .map_err(|e| anyhow!("stage#1 请求失败：{e}"))?;
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        Ok::<(reqwest::StatusCode, String), anyhow::Error>((status, body))
    });

    let (status, body) = if preset_pin.is_some() {
        // 基地版：直接等 stage#1 返回（预置 PIN 由服务端自动消费）。
        // stage1 是 JoinHandle：第一层 ? 处理 JoinError，第二层 ? 处理任务内
        // 的 anyhow::Result（与下面官方版分支的 `??` 同口径）。
        stage1
            .await
            .map_err(|e| anyhow!("stage#1 任务异常：{e}"))??
    }
    else {
        // 官方版：等挂起会话出现 → 提交 PIN（阻塞到握手结束）。
        let approved = async {
            let pairing_id = wait_for_pending(&client, web_base, creds).await?;
            submit_pin(&client, web_base, creds, &pairing_id, &pin, client_name).await
        };

        // 两个事件谁先完成都正常，**不能**把「stage#1 先结束」当成失败：
        // Sunshine 是先 `write_pairing_response` 再 `complete_pairing` 通知提交方
        // （`nvhttp.cpp:583-592`），所以成功时 stage#1 的响应往往比 `POST /api/pin`
        // 早返回几毫秒。
        enum First {
            Stage1(Result<(reqwest::StatusCode, String)>),
            Approved(Result<bool>),
        }
        let first = tokio::select! {
            r = &mut stage1 => First::Stage1(match r {
                Ok(inner) => inner,
                Err(e) => Err(anyhow!("stage#1 任务异常：{e}")),
            }),
            a = approved => First::Approved(a),
        };

        match first {
            First::Stage1(result) => result?,
            First::Approved(result) => {
                match result {
                    Ok(true) => {}
                    Ok(false) => {
                        stage1.abort();
                        bail!("PIN 未通过：对端拒绝了这次配对（PIN 错误 / 会话过期 / 同一 uniqueid 已有会话）");
                    }
                    Err(e) => {
                        stage1.abort();
                        return Err(e);
                    }
                }
                // 授权通过后响应已经写出，这里几乎是立刻返回。
                stage1.await.map_err(|e| anyhow!("stage#1 任务异常：{e}"))??
            }
        }
    };
    if !status.is_success() {
        bail!("stage#1 返回 HTTP {status}：{}", head(&body));
    }

    let plaincert = xml::tag(&body, "plaincert")
        .ok_or_else(|| anyhow!("stage#1 响应里没有 plaincert：{}", head(&body)))?;
    let server_cert_pem = String::from_utf8(hex_decode(&plaincert)?)
        .context("plaincert 不是合法 UTF-8")?;
    let server_cert_der = pem_to_der(&server_cert_pem).context("解析服务端证书失败")?;
    let server_cert_sig = cert_signature(&server_cert_der)?;

    // --- stage 2：校验服务端知道 PIN ---
    let challenge = random_bytes::<16>();
    let enc = aes_ecb_encrypt(&aes_key, &challenge)?;
    let body = get_stage(
        &client,
        &pair_url("http", ip, http_port, identity.uniqueid(), &[
            ("clientchallenge", hex(&enc)),
        ]),
        "stage#2",
    )
    .await?;

    let resp_hex = xml::tag(&body, "challengeresponse")
        .ok_or_else(|| anyhow!("stage#2 响应里没有 challengeresponse：{}", head(&body)))?;
    let plain = aes_ecb_decrypt(&aes_key, &hex_decode(&resp_hex)?)?;
    if plain.len() < HASH_LEN + SECRET_LEN {
        bail!(
            "stage#2 的 challengeresponse 长度不足（{} < {}）",
            plain.len(),
            HASH_LEN + SECRET_LEN
        );
    }
    let server_hash = &plain[..HASH_LEN];
    let server_challenge = &plain[HASH_LEN..HASH_LEN + SECRET_LEN];

    // --- stage 3：证明持有客户端私钥 ---
    let client_secret = random_bytes::<SECRET_LEN>();
    let mut payload = Vec::with_capacity(SECRET_LEN + own_cert_sig.len() + SECRET_LEN);
    payload.extend_from_slice(server_challenge);
    payload.extend_from_slice(&own_cert_sig);
    payload.extend_from_slice(&client_secret);
    let payload_hash = sha256(&payload);
    let enc = aes_ecb_encrypt(&aes_key, &payload_hash)?;

    let body = get_stage(
        &client,
        &pair_url("http", ip, http_port, identity.uniqueid(), &[
            ("serverchallengeresp", hex(&enc)),
        ]),
        "stage#3",
    )
    .await?;

    let secret_hex = xml::tag(&body, "pairingsecret")
        .ok_or_else(|| anyhow!("stage#3 响应里没有 pairingsecret：{}", head(&body)))?;
    let pairing_secret = hex_decode(&secret_hex)?;
    if pairing_secret.len() <= SECRET_LEN {
        bail!("stage#3 的 pairingsecret 长度不足（{}）", pairing_secret.len());
    }
    let (server_secret, server_sig) = pairing_secret.split_at(SECRET_LEN);

    // 服务端用自己的私钥签了 serverSecret，能验通说明对端就是证书持有者。
    verify_rsa_sha256(&server_cert_der, server_secret, server_sig)
        .context("服务端签名校验失败（可能被中间人替换）")?;

    // 用同样的算法复算一遍，一致才说明对端拿到的是同一个 PIN。
    let mut expect = Vec::with_capacity(challenge.len() + server_cert_sig.len() + SECRET_LEN);
    expect.extend_from_slice(&challenge);
    expect.extend_from_slice(&server_cert_sig);
    expect.extend_from_slice(server_secret);
    if sha256(&expect)[..] != server_hash[..] {
        bail!("PIN 校验不通过（PIN 错误或对端不是同一个会话）");
    }

    // --- stage 4：把 clientSecret 与签名交给对端，对端据此把证书写进授权列表 ---
    let mut client_pairing_secret = Vec::with_capacity(SECRET_LEN + 256);
    client_pairing_secret.extend_from_slice(&client_secret);
    client_pairing_secret.extend_from_slice(&sign_rsa_sha256(&private_key, &client_secret)?);

    let body = get_stage(
        &client,
        &pair_url("http", ip, http_port, identity.uniqueid(), &[
            ("clientpairingsecret", hex(&client_pairing_secret)),
        ]),
        "stage#4",
    )
    .await?;
    if !xml::tag_eq(&body, "paired", "1") {
        bail!("stage#4 未被接受：{}", head(&body));
    }

    // --- stage 5：HTTPS + mTLS 复核（此时对端已授权本机证书） ---
    let body = get_stage(
        &client,
        &pair_url("https", ip, https_port, identity.uniqueid(), &[
            ("phrase", "pairchallenge".to_string()),
        ]),
        "stage#5",
    )
    .await?;
    if !xml::tag_eq(&body, "paired", "1") {
        bail!("stage#5 未被接受（对端可能没有正确保存证书）：{}", head(&body));
    }

    // --- 收尾：拿服务端标识，调用方要拿它写 ini ---
    //
    // 此时配对已经成功（stage#5 paired=1 是权威结论），这一步只补
    // uuid/hostname。拿不到就降级留空：ini 记录按地址匹配依然成立，
    // Moonlight 下次连上时会用 serverinfo 自己补全。失败不推翻配对结果。
    let info_url = format!(
        "https://{ip}:{https_port}/serverinfo?uniqueid={}&uuid={}",
        identity.uniqueid(),
        random_hex()
    );
    let mut server_uuid = String::new();
    let mut hostname = String::new();
    for attempt in 1..=2 {
        match get_stage(&client, &info_url, "serverinfo").await {
            Ok(info) => {
                server_uuid = xml::tag(&info, "uniqueid").unwrap_or_default();
                hostname = xml::tag(&info, "hostname").unwrap_or_default();
                break;
            }
            Err(e) => {
                if attempt == 1 {
                    super::log_line(&format!(
                        "serverinfo 首次失败（{e}），300ms 后重试一次"
                    ));
                    tokio::time::sleep(Duration::from_millis(300)).await;
                } else {
                    super::log_line(&format!(
                        "serverinfo 获取失败（{e}），uuid/hostname 留空，不影响配对结果"
                    ));
                }
            }
        }
    }

    Ok(Outcome {
        pin,
        server_cert_pem,
        server_uuid,
        hostname,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

// ---------------------------------------------------------------------------
// HTTP
// ---------------------------------------------------------------------------

fn build_client(identity: &ClientIdentity) -> Result<reqwest::Client> {
    // panel 的 reqwest 是 0.12 + native-tls：没有 0.13 的 from_pem（rustls 专用），
    // 证书与私钥分开传（cert 在前、key 在后，key 必须是 PKCS#8）。
    let identity = reqwest::Identity::from_pkcs8_pem(
        identity.cert_pem.as_bytes(),
        identity.key_pem.as_bytes(),
    )
    .map_err(|e| anyhow!("加载客户端证书/私钥失败：{e}"))?;

    // 服务端是自签证书，链路无法验证；身份确认靠 stage#3 的服务端签名校验
    // （用 stage#1 拿到的证书验），所以这里跳过链验证是安全的。
    Ok(reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .identity(identity)
        .no_proxy()
        .timeout(STAGE_TIMEOUT)
        .build()?)
}

/// 拼 GameStream 的 `/pair` 地址。
///
/// 所有参数都要带 `uniqueid`：Sunshine 的 `pair()` 缺它会直接 400
/// （`nvhttp.cpp:1104`）。Moonlight 是把它无条件拼在每个请求上的
/// （`nvhttp.cpp:493`），这里照做。`uuid` 是 GFE 的防缓存参数，Sunshine 忽略。
fn pair_url(scheme: &str, ip: &str, port: u16, uid: &str, params: &[(&str, String)]) -> String {
    let mut url = format!(
        "{scheme}://{ip}:{port}/pair?uniqueid={}&uuid={}",
        urlencode(uid),
        random_hex()
    );
    for (key, value) in params {
        url.push('&');
        url.push_str(key);
        url.push('=');
        url.push_str(&urlencode(value));
    }
    url
}

async fn get_stage(client: &reqwest::Client, url: &str, stage: &str) -> Result<String> {
    let resp = client
        .get(url)
        // 理由同 stage#1：Sunshine 响应后即断连，不复用池里的旧连接。
        .header(reqwest::header::CONNECTION, "close")
        .send()
        .await
        .with_context(|| format!("{stage} 请求失败"))?;
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        bail!("{stage} 返回 HTTP {status}：{}", head(&body));
    }
    Ok(body)
}

/// 轮询 `GET /api/pin`，直到出现挂起会话，返回它的 id。
async fn wait_for_pending(
    client: &reqwest::Client,
    web_base: &str,
    creds: &Creds,
) -> Result<String> {
    let deadline = Instant::now() + PENDING_TIMEOUT;
    loop {
        let resp = client
            .get(format!("{web_base}/peer/pin"))
            .basic_auth(&creds.username, Some(&creds.password))
            .send()
            .await
            .with_context(|| format!("请求 {web_base}/peer/pin 失败"))?;
        if resp.status() == reqwest::StatusCode::UNAUTHORIZED
            || resp.status() == reqwest::StatusCode::FORBIDDEN
        {
            bail!("/api/pin 拒绝了网络凭据（两台设备可能不在同一个网络里）");
        }
        if !resp.status().is_success() {
            if resp.status() == reqwest::StatusCode::NOT_FOUND {
                bail!(
                    "GET /api/pin 返回 404——基地版 Sunshine 没有这个端点，\
                     对端实际装的版本可能和被控端设置页选的「Sunshine 版本」不符，请去核对"
                );
            }
            bail!("/api/pin 返回 {}", resp.status());
        }
        let body: serde_json::Value = resp.json().await.context("解析 /api/pin 失败")?;
        if let Some(item) = body
            .get("pairings")
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.last())
        {
            if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
                return Ok(id.to_string());
            }
        }
        if Instant::now() >= deadline {
            bail!(
                "{} 秒内对端没有出现配对会话（stage#1 没送达，或被对端提前拒绝）",
                PENDING_TIMEOUT.as_secs()
            );
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

/// 提交 PIN。服务端会一直阻塞到握手结束，`true` 才代表它把证书写进了授权列表。
async fn submit_pin(
    client: &reqwest::Client,
    web_base: &str,
    creds: &Creds,
    pairing_id: &str,
    pin: &str,
    name: &str,
) -> Result<bool> {
    let resp = client
        .post(format!("{web_base}/peer/pin"))
        .basic_auth(&creds.username, Some(&creds.password))
        .timeout(STAGE1_TIMEOUT)
        .json(&serde_json::json!({
            "pairing_id": pairing_id,
            "pin": pin,
            "name": name,
        }))
        .send()
        .await
        .context("提交 PIN 失败")?;
    if !resp.status().is_success() {
        bail!("POST /api/pin 返回 {}", resp.status());
    }
    let body: serde_json::Value = resp.json().await.context("解析 POST /api/pin 结果失败")?;
    Ok(super::json_bool(body.get("status")))
}

// ---------------------------------------------------------------------------
// 密码学
// ---------------------------------------------------------------------------

/// `aesKey = SHA256(salt ‖ pin)[0..16]`，见 `nvpairingmanager.cpp:255-258`。
fn derive_aes_key(salt: &[u8], pin: &str) -> [u8; 16] {
    let mut buf = Vec::with_capacity(salt.len() + pin.len());
    buf.extend_from_slice(salt);
    buf.extend_from_slice(pin.as_bytes());
    let digest = sha256(&buf);
    let mut key = [0u8; 16];
    key.copy_from_slice(&digest[..16]);
    key
}

/// AES-128-ECB，**不做填充**。调用方保证长度是 16 的倍数。
fn aes_ecb_encrypt(key: &[u8; 16], data: &[u8]) -> Result<Vec<u8>> {
    let cipher = aes::Aes128::new_from_slice(key).map_err(|e| anyhow!("初始化 AES 失败：{e}"))?;
    let mut out = data.to_vec();
    if out.is_empty() || out.len() % 16 != 0 {
        bail!("AES 输入长度 {} 不是 16 的倍数", out.len());
    }
    for block in out.chunks_exact_mut(16) {
        cipher.encrypt_block(GenericArray::from_mut_slice(block));
    }
    Ok(out)
}

fn aes_ecb_decrypt(key: &[u8; 16], data: &[u8]) -> Result<Vec<u8>> {
    let cipher = aes::Aes128::new_from_slice(key).map_err(|e| anyhow!("初始化 AES 失败：{e}"))?;
    let mut out = data.to_vec();
    if out.is_empty() || out.len() % 16 != 0 {
        bail!("AES 输入长度 {} 不是 16 的倍数", out.len());
    }
    for block in out.chunks_exact_mut(16) {
        cipher.decrypt_block(GenericArray::from_mut_slice(block));
    }
    Ok(out)
}

fn load_private_key(pem: &str) -> Result<RsaPrivateKey> {
    // Moonlight 生成的是 PKCS#8（`BEGIN PRIVATE KEY`），兼容性起见再试 PKCS#1。
    RsaPrivateKey::from_pkcs8_pem(pem)
        .or_else(|_| RsaPrivateKey::from_pkcs1_pem(pem))
        .map_err(|e| anyhow!("加载客户端私钥失败：{e}"))
}

/// RSA PKCS#1 v1.5 + SHA-256 签名，等价于 OpenSSL 的 `EVP_DigestSign(EVP_sha256())`。
/// RSA PKCS#1 v1.5 + SHA-256 签名。`pub(super)` 给 identity.rs 复用：
/// 证书自签与协议 stage#3 用的是同一套签名逻辑。
pub(super) fn sign_rsa_sha256(key: &RsaPrivateKey, message: &[u8]) -> Result<Vec<u8>> {
    let signing_key = SigningKey::<Sha256>::new(key.clone());
    Ok(signing_key.sign(message).to_vec())
}

fn verify_rsa_sha256(cert_der: &[u8], message: &[u8], signature: &[u8]) -> Result<()> {
    let public_key = cert_public_key(cert_der)?;
    let verifying_key = VerifyingKey::<Sha256>::new(public_key);
    let sig = RsaSignature::try_from(signature)
        .map_err(|e| anyhow!("签名格式不合法：{e}"))?;
    verifying_key
        .verify(message, &sig)
        .map_err(|e| anyhow!("签名校验失败：{e}"))
}

/// 取证书 `signatureValue` 的原始字节（RSA-2048 是 256 字节）。
///
/// 这个值会参与两处运算：stage#3 里作为「本机证书指纹」拼进哈希，
/// stage#2 的 PIN 校验里作为「服务端证书指纹」拼进哈希。
fn cert_signature(cert_der: &[u8]) -> Result<Vec<u8>> {
    let (_, cert) =
        X509Certificate::from_der(cert_der).map_err(|e| anyhow!("解析 X.509 失败：{e}"))?;
    Ok(cert.signature_value.data.to_vec())
}

fn cert_public_key(cert_der: &[u8]) -> Result<rsa::RsaPublicKey> {
    let (_, cert) =
        X509Certificate::from_der(cert_der).map_err(|e| anyhow!("解析 X.509 失败：{e}"))?;
    let spki = cert.tbs_certificate.subject_pki.raw;
    rsa::RsaPublicKey::from_public_key_der(spki)
        .map_err(|e| anyhow!("解析证书公钥失败：{e}"))
}

fn pem_to_der(pem: &str) -> Result<Vec<u8>> {
    let (_, block) = x509_parser::pem::parse_x509_pem(pem.as_bytes())
        .map_err(|e| anyhow!("解析 PEM 失败：{e}"))?;
    Ok(block.contents)
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

// ---------------------------------------------------------------------------
// 小工具
// ---------------------------------------------------------------------------

fn hex(bytes: &[u8]) -> String {
    // Sunshine 的 `hex_vec(_, true)` 是正常顺序的大写 hex；`from_hex` 大小写都吃。
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02X}"));
    }
    out
}

fn hex_decode(text: &str) -> Result<Vec<u8>> {
    let text = text.trim();
    if text.len() % 2 != 0 {
        bail!("hex 长度是奇数：{}", text.len());
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    let bytes = text.as_bytes();
    for chunk in bytes.chunks(2) {
        let hi = hex_nibble(chunk[0])?;
        let lo = hex_nibble(chunk[1])?;
        out.push(hi << 4 | lo);
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => bail!("非法 hex 字符：{}", b as char),
    }
}

fn random_bytes<const N: usize>() -> [u8; N] {
    use rand::RngCore;
    let mut buf = [0u8; N];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    buf
}

fn random_hex() -> String {
    hex(&random_bytes::<16>())
}

/// 4 位数字 PIN。Sunshine 的 `is_valid_pairing_pin` 只认这个形态。
fn random_pin() -> String {
    use rand::Rng;
    let n: u32 = rand::thread_rng().gen_range(0..10000);
    format!("{n:04}")
}

/// 只给 URL 参数用的最小百分号编码（保留 unreserved 字符）。
fn urlencode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// 日志/报错里截断响应体，避免把整段 hex 打出来。
fn head(body: &str) -> String {
    const LIMIT: usize = 200;
    let trimmed = body.trim();
    if trimmed.len() <= LIMIT {
        return trimmed.to_string();
    }
    // 按字符边界截，避免把 UTF-8 切断。
    let mut end = LIMIT;
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &trimmed[..end])
}

impl ClientIdentity {
    /// 空 uniqueid 兜底：Sunshine 只要求参数存在，值不参与校验。
    fn uniqueid(&self) -> &str {
        let value = self.uniqueid.trim();
        if value.is_empty() {
            "0123456789ABCDEF"
        } else {
            value
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let data = b"hello";
        assert_eq!(hex_decode(&hex(data)).unwrap(), data);
        assert_eq!(hex(&[0x0f, 0xa0]), "0FA0");
        assert!(hex_decode("abc").is_err());
        assert!(hex_decode("zz").is_err());
    }

    #[test]
    fn aes_ecb_matches_known_vector() {
        // AES-128 单块标准向量（FIPS-197 附录 C.1）。
        let key: [u8; 16] = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let plain: [u8; 16] = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let expect = "69C4E0D86A7B0430D8CDB78070B4C55A";
        let cipher = aes_ecb_encrypt(&key, &plain).unwrap();
        assert_eq!(hex(&cipher), expect);
        assert_eq!(aes_ecb_decrypt(&key, &cipher).unwrap(), plain);
    }

    #[test]
    fn aes_rejects_partial_block() {
        let key = [0u8; 16];
        assert!(aes_ecb_encrypt(&key, &[1, 2, 3]).is_err());
        assert!(aes_ecb_decrypt(&key, &[]).is_err());
    }

    #[test]
    fn derive_key_uses_salt_then_pin() {
        let salt = [0u8; 16];
        let key = derive_aes_key(&salt, "1234");

        let mut buf = vec![0u8; 16];
        buf.extend_from_slice(b"1234");
        let expect = sha256(&buf);
        assert_eq!(&key[..], &expect[..16]);
    }

    #[test]
    fn pin_is_four_digits() {
        for _ in 0..64 {
            let pin = random_pin();
            assert_eq!(pin.len(), 4, "pin = {pin}");
            assert!(pin.chars().all(|c| c.is_ascii_digit()));
        }
    }

    #[test]
    fn urlencode_keeps_unreserved() {
        assert_eq!(urlencode("aZ0-_.~"), "aZ0-_.~");
        assert_eq!(urlencode("a b"), "a%20b");
        assert_eq!(urlencode("中文"), "%E4%B8%AD%E6%96%87");
    }

    #[test]
    fn head_truncates_on_char_boundary() {
        let long = "中".repeat(200);
        let out = head(&long);
        assert!(out.ends_with('…'));
        assert!(out.len() < long.len());
    }
}
