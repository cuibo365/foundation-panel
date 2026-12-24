//! 对端 Sunshine 版本的**配对策略**抽象。
//!
//! 不同版本的 Sunshine 在「PIN 如何到达被控端」上协议细节不同，其余五阶段
//! （getservercert → clientchallenge → serverchallengeresp →
//! clientpairingsecret → pairchallenge）完全一致，由 [`super::handshake`] 统一
//! 实现。这个模块把「版本差异」收敛成一个枚举：握手只问两个问题——
//!
//! 1. 配对前要不要先去 Web UI **预取 PIN**（[`PairFlavor::acquire_preset_pin`]）；
//! 2. stage#1 挂起期间要不要**提交 PIN**（官方版要，基地版不用）。
//!
//! # 未来加新版本
//!
//! 在 [`PairFlavor`] 加变体 → `parse` 认它的配置值 → 按需实现
//! `acquire_preset_pin` / 提交行为 → 在 [`super::handshake::pair`] 的分流处
//! 补一个分支。协议主体不用动。
//!
//! # 版本来源
//!
//! 被控端发现服务直发（响应里的 `flavor` 字段，svc 端恒 `foundation`），
//! 本机已无可配置项。选错的兜底是**报错文案**（不走自动回落）：端点 404 时
//! 明确提示「版本与设置不符」。

use super::Creds;
use anyhow::{bail, Context, Result};
use reqwest::StatusCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PairFlavor {
    /// 官方 Sunshine：PIN 由本机现生成，`POST /api/pin` 批准，
    /// `GET /api/pin` 轮询挂起会话。
    Official,
    /// 基地版（AlkaidLab/foundation-sunshine）：先 `POST /api/qr-pair`
    /// 拿 120 秒有效的预置 PIN，`getservercert` 从私网（TUN 虚拟 IP 属
    /// 10.0.0.0/8 LAN 段）发起时服务端自动消费它——**没有** `GET /api/pin`。
    Foundation,
}

impl PairFlavor {
    /// 宽松解析：空 / 未知值回落官方版（与配置解析同口径）。
    pub fn parse(s: &str) -> Self {
        match crate::easy_remote::streaming::sunshine_flavor::SunshineFlavor::parse(s) {
            crate::easy_remote::streaming::sunshine_flavor::SunshineFlavor::Foundation => Self::Foundation,
            _ => Self::Official,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Foundation => "foundation",
        }
    }

    /// 配对前是否已经预取了 PIN（决定握手走哪条 stage#1 分支）。
    pub fn has_preset_pin(&self) -> bool {
        matches!(self, Self::Foundation)
    }

    /// 预取配对 PIN。不需要预取的版本返回 `Ok(None)`。
    ///
    /// 基地版：`POST {web_base}/peer/qr-pair`（`web_base` 是对端发现端口的
    /// 代理根，Basic 认证 = 网络名/密钥）→
    /// `{status, pin, host, port, url, expires_in}`。404 说明对端根本
    /// 不是基地版——按「版本与设置不符」报错（选错版本的兜底文案 A）。
    pub(crate) async fn acquire_preset_pin(
        &self,
        client: &reqwest::Client,
        web_base: &str,
        creds: &Creds,
    ) -> Result<Option<String>> {
        match self {
            Self::Official => Ok(None),
            Self::Foundation => {
                let url = format!("{web_base}/peer/qr-pair");
                let resp = client
                    .post(&url)
                    .basic_auth(&creds.username, Some(&creds.password))
                    .send()
                    .await
                    .with_context(|| format!("请求 {url} 失败"))?;
                if resp.status() == StatusCode::NOT_FOUND {
                    bail!(
                        "对端没有 /peer/qr-pair（只有基地版 Sunshine 才有扫码配对）——\
                         对端实际装的可能是官方版，请核对被控端设置页的「Sunshine 版本」"
                    );
                }
                if resp.status() == StatusCode::UNAUTHORIZED
                    || resp.status() == StatusCode::FORBIDDEN
                {
                    bail!("/peer/qr-pair 拒绝了网络凭据（两台设备可能不在同一个网络里）");
                }
                if !resp.status().is_success() {
                    bail!("/peer/qr-pair 返回 {}", resp.status());
                }
                let body: serde_json::Value = resp.json().await.context("解析 /peer/qr-pair 响应失败")?;
                // ptree 版接口把 status 写成 `"true"` 字符串，必须宽松判定，
                // 否则成功也会被判失败（详见 `super::json_bool`）。
                if !super::json_bool(body.get("status")) {
                    // 失败时把原始响应打进日志：这条端点一旦再次报错，
                    // 「未知错误」这种无信息文案就帮不上忙了。
                    super::log_line(&format!("/peer/qr-pair 原始响应：{body}"));
                    let err = body
                        .get("error")
                        .and_then(|v| v.as_str())
                        .unwrap_or("未知错误（响应里没有 error 字段）");
                    bail!("对端生成预置配对 PIN 失败：{err}");
                }
                let pin = body
                    .get("pin")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .context("对端 /api/qr-pair 响应里没有有效 PIN")?
                    .to_string();
                let expires = super::json_i64(body.get("expires_in"))
                    .map(|s| format!("，{s} 秒内有效"))
                    .unwrap_or_default();
                super::log_line(&format!(
                    "基地版扫码配对：已取到预置 PIN（{}）{expires}",
                    if pin.len() > 2 { "****" } else { pin.as_str() }
                ));
                Ok(Some(pin))
            }
        }
    }
}
