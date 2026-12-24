//! 客户端身份生成：参考 moonlight-qt `app/backend/identitymanager.cpp`。
//!
//! 全新设备上 `Moonlight.ini` 没有本机证书/私钥，moonlight 旧路径靠 Moonlight
//! 进程现场生成；自研握手不拉 Moonlight 进程，身份只能自己生成。口径与 moon
//! 完全一致，保证两边读到的是同一份身份、行为可以互换：
//!
//! - RSA-2048 私钥（PKCS#8 PEM，`BEGIN PRIVATE KEY`）
//! - 自签证书：CN = `NVIDIA GameStream Client`，有效期 20 年，SHA-256 签名
//! - `uniqueid`：随机 64 位整数的十六进制（`QString::number(uid, 16)` 同口径）
//!
//! Sunshine 对客户端证书只认指纹不挑字段，任何合法自签证书都能配对。
//! 注意：NvHTTP 协议的 stage#3 签名要求客户端证书必须是 RSA
//! （[`super::handshake`] 的签名逻辑只实现了 RSA），不能换成 ECDSA。

use anyhow::{Context, Result};
use rcgen::{
    CertificateParams, DistinguishedName, DnType, PublicKeyData, SerialNumber, SignatureAlgorithm,
    SigningKey, PKCS_RSA_SHA256,
};
use rsa::pkcs1::EncodeRsaPublicKey;
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::RsaPrivateKey;
use std::path::Path;

use super::ini::{self, ClientIdentity};

/// 证书有效期的天数：20 年（moonlight 同款）。
const VALIDITY_DAYS: i64 = 7300;

/// 证书自签有效期往前提的天数，规避两端时钟轻微不同步导致的「证书尚未生效」。
const NOT_BEFORE_MARGIN_DAYS: i64 = 1;

/// RSA 私钥 → rcgen 签名键的适配器。
///
/// rcgen 0.13 起移除了内置 RSA 签名（ring 不支持 RSA signing），只保留了
/// [`PKCS_RSA_SHA256`] 算法标记和 [`SigningKey`] 外部签名入口。这里用 rsa
/// crate 实现签名，把 RSA 能力接回来。
struct RsaSigner {
    /// RSA 公钥的**裸公钥位**（PKCS#1 RSAPublicKey DER）。rcgen 0.14 的
    /// `PublicKeyData::der_bytes` 约定传这个，SPKI 外壳（算法 OID + BIT
    /// STRING）由 rcgen 自己包；不能传整个 SPKI，否则证书里嵌的是套壳
    /// 公钥，rustls 建 mTLS 身份时会报 KeyMismatch。
    pkcs1_der: Vec<u8>,
    private: RsaPrivateKey,
}

impl PublicKeyData for RsaSigner {
    fn der_bytes(&self) -> &[u8] {
        &self.pkcs1_der
    }

    fn algorithm(&self) -> &'static SignatureAlgorithm {
        &PKCS_RSA_SHA256
    }
}

impl SigningKey for RsaSigner {
    fn sign(&self, msg: &[u8]) -> Result<Vec<u8>, rcgen::Error> {
        // 与协议 stage#3 同一套签名逻辑（PKCS#1 v1.5 + SHA-256）。
        super::handshake::sign_rsa_sha256(&self.private, msg)
            .map_err(|_| rcgen::Error::RemoteKeyError)
    }
}

/// 生成一份全新的客户端身份（不落盘）。
fn generate() -> Result<ClientIdentity> {
    let mut rng = rand::thread_rng();
    let private = RsaPrivateKey::new(&mut rng, 2048).context("生成 RSA-2048 私钥失败")?;

    // 公钥导出成裸公钥位（PKCS#1 RSAPublicKey DER）。rcgen 会把它直接写成
    // 证书 SPKI 的 BIT STRING 内容，算法 OID（rsaEncryption）由 rcgen 自带。
    let pkcs1_der = private
        .to_public_key()
        .to_pkcs1_der()
        .context("公钥序列化为 PKCS#1 失败")?
        .as_bytes()
        .to_vec();
    let signer = RsaSigner { pkcs1_der, private };

    // Subject = Issuer = CN（moon 只写了 CN，其他字段留空）。
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, "NVIDIA GameStream Client");

    let mut params = CertificateParams::new(Vec::<String>::new()).context("证书参数构造失败")?;
    params.distinguished_name = name;
    // moon 的序列号是 0；rcgen 不接受空序列号，用 1 顶替（Sunshine 不校验它）。
    params.serial_number = Some(SerialNumber::from_slice(&[0x01]));
    params.not_before =
        time::OffsetDateTime::now_utc() - time::Duration::days(NOT_BEFORE_MARGIN_DAYS);
    params.not_after = time::OffsetDateTime::now_utc() + time::Duration::days(VALIDITY_DAYS);

    let cert = params.self_signed(&signer).context("自签证书失败")?;

    // 私钥 PEM：PKCS#8（`BEGIN PRIVATE KEY`），与 moonlight 的
    // `PEM_write_bio_PrivateKey` 同格式；handshake 载入私钥、reqwest mTLS、
    // Moonlight GUI 三处读的都是它。
    let key_pem = signer
        .private
        .to_pkcs8_pem(LineEnding::LF)
        .context("私钥序列化为 PKCS#8 PEM 失败")?
        .to_string();

    // uniqueid：随机 64 位整数的十六进制，不补零（moon 同款）。
    // 注意：edition 2024 里 `gen` 是保留关键字，rand 0.8 的 `rng.gen()`
    // 写不了，走自由函数 `rand::random` 绕开。
    let uid: u64 = rand::random();

    Ok(ClientIdentity {
        cert_pem: cert.pem(),
        key_pem,
        uniqueid: format!("{uid:x}"),
    })
}

/// 取本机客户端身份：已有就直接用，没有就现场生成并写回 ini。
///
/// 写回的位置与 Moonlight 读的一致（便携模式的标准嵌套路径），这样之后无论走
/// 自研握手还是拉起 Moonlight GUI，用的都是同一份身份。
pub fn ensure(moonlight_exe: &Path) -> Result<ClientIdentity> {
    if let Some(identity) = ini::State::load(moonlight_exe).identity {
        return Ok(identity);
    }
    let identity = generate()?;
    ini::write_identity(moonlight_exe, &identity)?;
    Ok(identity)
}
