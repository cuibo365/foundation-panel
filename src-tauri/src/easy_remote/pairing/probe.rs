//! 用本机证书向对端做一次真实的 mTLS 请求，判断「到底配没配上」。
//!
//! # 为什么不能比对两个列表
//!
//! 之前的判据是「Sunshine 的 `/api/clients/list` 里有同名记录」+「本机 ini 里
//! 这个 IP 有证书」，两条都不严谨：
//!
//! - `named_devices[].name` 是 `POST /api/pin` 里的 `name` 原样存下来的**自由文本**
//!   （`nvhttp.cpp:1174` → `add_authorized_client`），Web UI 里就是个输入框；
//! - `named_devices[].uuid` 是 Sunshine 每次配对现生成的（`nvhttp.cpp:462`），
//!   Moonlight 侧根本不知道这个值，两边没有共同 uid；
//! - 本机 ini 的地址字段会被 mDNS 在局域网 IP 与隧道 IP 之间改写。
//!
//! 而 `/api/clients/list` **不返回证书**（`get_all_clients` 只给 name/uuid/enabled），
//! 所以「按证书精确比对」在 Web API 层面根本做不到。
//!
//! # 能做的：直接问对端认不认我
//!
//! GameStream 的 HTTPS 端口强制客户端证书
//! （`verify_peer | verify_fail_if_no_peer_cert`，`nvhttp.cpp:97`），握手后还要
//! 校验证书在授权列表里且未被禁用（`verify_client_certificate`，`nvhttp.cpp:367`）。
//! 所以：
//!
//! ```text
//! 用 ini [General] certificate + key 发 GET https://<ip>:<http-5>/serverinfo?uniqueid=..
//!   200 且拿得到 root.uniqueid  → 对端确实授权了本机这张证书
//!   401/403/握手失败            → 没配上（或对端把我们禁用了）
//! ```
//!
//! 这和 Moonlight 自己的判定同源：它 seek 主机时也是「有 srvcert 才走 HTTPS，
//! 成功才把 `PairStatus` 判成 1，进而 `pairState = PS_PAIRED`」
//! （`nvcomputer.cpp:205`）。
//!
//! 返回的 `uniqueid` 还有第二个用处：和 ini 里该主机条目的 `uuid` 比一比，
//! 能识别「本机记录指向的是另一台 Sunshine」（重装 / 换了机器），那种情况下
//! 证书虽然被接受，但本机存的 `srvcert` 是旧的，串流会失败，得重新配对。

use super::ini::ClientIdentity;
use super::xml;
use std::time::Duration;

/// 单次探测超时。隧道里一次 TLS 握手 + 一个 XML，8 秒足够。
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(8);

/// 探测结论。
#[derive(Debug, Clone)]
pub enum Verdict {
    /// 对端接受了本机证书，且明确回了自己的标识。
    Paired {
        server_uuid: String,
        hostname: String,
    },
    /// 对端在，但没认我们（401/403/握手被拒）。这是「未配对」的确定答案。
    NotPaired { reason: String },
    /// 连不上、超时、响应不合预期 —— 不能据此下结论。
    Unknown { reason: String },
}

impl Verdict {
    pub fn is_paired(&self) -> bool {
        matches!(self, Self::Paired { .. })
    }

    /// 一句话结论，供日志/提示用。
    #[allow(dead_code)]
    pub fn reason(&self) -> &str {
        match self {
            Self::Paired { .. } => "对端已接受本机证书",
            Self::NotPaired { reason } | Self::Unknown { reason } => reason,
        }
    }
}

/// GameStream 的 HTTPS 端口：相对配置端口的偏移是 -5（`Sunshine/src/nvhttp.h:53`）。
///
/// `port` 是 `sunshine.conf` 里的 `port`（我们钉成 48989），HTTPS 即 48984，
/// Web UI 是 +1（48990）。三者都从同一个基数派生，改端口时不用改这里。
pub fn https_port(http_port: u16) -> Option<u16> {
    http_port.checked_sub(5).filter(|p| *p != 0)
}

/// 探测 `ip` 这台主机是否已经把本机证书列进授权列表。
pub async fn probe(ip: &str, http_port: u16, identity: &ClientIdentity) -> Verdict {
    let Some(port) = https_port(http_port) else {
        return Verdict::Unknown {
            reason: format!("端口 {http_port} 无法推导 GameStream HTTPS 端口"),
        };
    };

    let client = match build_client(identity) {
        Ok(c) => c,
        Err(e) => {
            return Verdict::Unknown {
                reason: format!("构建 TLS 客户端失败：{e}"),
            }
        }
    };

    // `uniqueid` 必须带：Sunshine 只在「HTTPS + 有 uniqueid 参数」时把
    // `PairStatus` 置 1（`nvhttp.cpp:1256-1266`）。值本身不影响校验，
    // 用本机自己的；`uuid` 是 GameStream 的防缓存参数，Sunshine 忽略它。
    let uid = if identity.uniqueid.trim().is_empty() {
        "0123456789ABCDEF"
    } else {
        identity.uniqueid.trim()
    };
    let url = format!(
        "https://{ip}:{port}/serverinfo?uniqueid={uid}&uuid={}",
        random_hex()
    );

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) => return classify_error(&e),
    };

    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();

    if !status.is_success() {
        return Verdict::NotPaired {
            reason: format!("对端拒绝了本机证书（HTTP {status}）"),
        };
    }

    // Sunshine 的证书校验发生在 TLS 握手之后（`https_server.verify`），拒绝时走
    // `on_verify_failed`（nvhttp.cpp:1724）：回的 XML 是
    // `<root status_code="401" status_message="The client is not authorized..."/>`，
    // 但 **HTTP 层仍是默认的 200** —— 所以 200 不等于放行，必须再验 XML 属性。
    if let Some(code) = xml::attr(&body, "status_code") {
        if code != "200" {
            return Verdict::NotPaired {
                reason: format!(
                    "对端拒绝本机证书（status_code={code}，{}）",
                    xml::attr(&body, "status_message").unwrap_or_else(|| "无说明".to_string())
                ),
            };
        }
    }

    match xml::tag(&body, "uniqueid") {
        Some(server_uuid) => Verdict::Paired {
            server_uuid,
            hostname: xml::tag(&body, "hostname").unwrap_or_default(),
        },
        None => Verdict::Unknown {
            reason: format!(
                "serverinfo 返回 200 但缺少 uniqueid（响应前 200 字节：{}）",
                body.chars().take(200).collect::<String>()
            ),
        },
    }
}

fn build_client(identity: &ClientIdentity) -> anyhow::Result<reqwest::Client> {
    // panel 的 reqwest 是 0.12 + native-tls：没有 0.13 的 from_pem（rustls 专用），
    // 证书与私钥分开传（cert 在前、key 在后，key 必须是 PKCS#8）。
    let identity = reqwest::Identity::from_pkcs8_pem(
        identity.cert_pem.as_bytes(),
        identity.key_pem.as_bytes(),
    )
    .map_err(|e| anyhow::anyhow!("加载客户端证书失败：{e}"))?;

    // 服务端是自签证书。这里**故意**跳过链校验：探测的目的是「对端认不认我」，
    // 服务端身份由返回的 `uniqueid` 与 ini 里的 `uuid` 比对来确认（调用方做），
    // 所以不需要在这里 pin 证书。地址又是隧道内的虚拟 IP，不存在公网 MITM 面。
    Ok(reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .identity(identity)
        .no_proxy()
        .timeout(PROBE_TIMEOUT)
        .build()?)
}

/// 把 reqwest 的错误分成「对端存在但拒绝」与「压根没连上」。
fn classify_error(e: &reqwest::Error) -> Verdict {
    // reqwest::Error 的 Display 只有顶层一句（`error sending request for url ...`），
    // 真正的原因（rustls 的 `received fatal alert: HandshakeFailure` 等）藏在
    // `source()` 链里 —— 必须整条链拼起来才能匹配到 TLS 拒绝。
    let mut text = format!("{e}");
    let mut source = std::error::Error::source(e);
    while let Some(err) = source {
        text.push_str(" | ");
        text.push_str(&err.to_string());
        source = err.source();
    }

    if e.is_connect() || e.is_timeout() {
        // 连接阶段就失败：可能是对端没开、Tunnel 没通、端口不对。
        let lower = text.to_lowercase();
        if lower.contains("certificate") || lower.contains("alert") {
            // TLS 握手阶段被对端拒绝（alert），属于「对端在、但不认我」。
            return Verdict::NotPaired {
                reason: format!("TLS 握手被拒绝：{text}"),
            };
        }
        return Verdict::Unknown {
            reason: format!("连不上对端：{text}"),
        };
    }
    Verdict::Unknown { reason: text }
}

/// 16 字节随机数的 hex，只用于 `uuid` 这类防缓存参数。
fn random_hex() -> String {
    use rand::RngCore;
    let mut buf = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{b:02X}")).collect()
}
