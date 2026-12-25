//! 服务端客户端：登录、设备注册、配置同步、下发配置与本地持久化。
//!
//! ⚠️ **本流程已废弃（2026-12-18）**：标准模式/注册表路径不再维护。
//! 产品只保留直连模式（前端 `remote_client.ts` 的 `buildDirectNetworkConfig`
//! + `data.json` 的 `direct` 表单），本模块保留只为编译通过和少改模板，
//! 里面的字段、默认值、事件流都不要当活代码引用或更新。
//!
//! 分工刻意切干净：**本模块只负责「和服务端说话」以及「把下发配置渲染成 TOML」**，
//! 真正的组网交给前端调用既有的 `run_network_instance` 完成。
//!
//! 这样做的原因：
//! - 不碰 lib.rs 里 `ApplicationClient` / `NativeInstanceManager` 那套实例管理，
//!   改动风险被限制在一个新文件里；
//! - 服务模式将来只需要把「同步 + TOML 落盘」搬到服务进程，前端那半边不用动。
//!
//! 与服务端的约定见 `easy-remote-server/src/server/api/user.rs`：
//! 下发配置是**扁平结构**，并带一个 `etag` 内容指纹，客户端只比 etag 决定是否重建隧道。

use std::sync::Arc;
use std::time::Duration;

use crate::easy_remote::streaming;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;

/// 设备列表 / 网络配置的同步轮询间隔。
///
/// 在线状态不走这个通道：设备是否在线由前端根据本机 EasyTier 路由表判定
/// （且要求 p2p 直连），这里只负责把服务端的设备列表与配置拉下来保鲜。
const SYNC_INTERVAL_SECS: u64 = 60;

/// 下发配置发生变化时发给前端的 Tauri 事件名。
pub const CONFIG_CHANGED_EVENT: &str = "client://config-changed";

/// 会话失效（401）时发给前端的事件名。
pub const SESSION_LOST_EVENT: &str = "client://session-lost";

/// 同步带回的设备列表事件名。每轮同步成功都会推一次，前端据此自动刷新列表。
pub const DEVICES_EVENT: &str = "client://devices";

// ---------------------------------------------------------------------------
// 数据结构（⚠️ 注册表路径已废弃，不再维护，见模块头注释）
// ---------------------------------------------------------------------------

/// 服务端下发的完整配置，字段与 `api/user.rs` 的 `ClientConfig` 一一对应。
/// ⚠️ 已废弃：仅标准模式使用，直连模式不看这些字段。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RemoteConfig {
    /// 内容指纹，任何字段变化都会变。
    #[serde(default)]
    pub etag: String,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub network_name: String,
    #[serde(default)]
    pub network_secret: String,
    #[serde(default)]
    pub virtual_ip: String,
    #[serde(default)]
    pub prefix_len: u8,
    #[serde(default)]
    pub public_servers: Vec<String>,
    #[serde(default)]
    pub mtu: u32,
    #[serde(default)]
    pub latency_first: bool,
}

/// 同用户下的设备列表项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceItem {
    pub device_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub virtual_ip: String,
    #[serde(default)]
    pub is_self: bool,
}

/// 本地持久化配置。**落在 `<exe 同级>\data\data.json`**，与串流配置同文件：
/// 各存各的字段，写盘走 [`streaming::update_data_json`] 合并写回，互不覆盖。
/// 没有就当未登录，重新登录一次即可（不做旧 client.json 的迁移）。
///
/// **只存身份，不存密码。** 免登录靠 `token`（默认 30 天的 JWT，见服务端
/// `token_ttl_days`），令牌过期后重新输入一次密码。密码曾经明文存在旧版
/// client.json 里，现已删除；client.json 整个文件也已废弃。
///
/// 剩下这些字段同样构成不了安全边界——同机同用户本来就能读到令牌、直接冒充登录态。
/// 真要抗本机窃取只能上 DPAPI（`CryptProtectData`），那是另一个话题。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalConfig {
    #[serde(default)]
    pub server_url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub token: String,
    /// 令牌过期时间（unix 秒）。
    #[serde(default)]
    pub token_expires_at: i64,
    /// 设备 ID，首次登录时生成并固定下来。
    #[serde(default)]
    pub device_id: String,
}

impl LocalConfig {
    pub fn load() -> Self {
        // data.json 里各字段缺省即空值；文件不存在 / 坏 JSON 都当未登录。
        serde_json::from_value(streaming::read_data_json()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        streaming::update_data_json(|root| {
            let obj = root
                .as_object_mut()
                .expect("update_data_json 保证顶层是对象");
            // LocalConfig 序列化出来就是这 5 个字段，直接合并进根对象。
            if let Ok(self_val) = serde_json::to_value(self) {
                if let Some(fields) = self_val.as_object() {
                    for (key, value) in fields {
                        obj.insert(key.clone(), value.clone());
                    }
                }
            }
        })
    }
}

/// 直连模式（去中心化）的登录参数。**存 data.json 的 `direct` 子对象**，
/// 与标准模式写在根级的字段（server_url / token / …）天然区分，互不覆盖。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DirectConfig {
    /// 共享节点完整地址（含协议，如 `tcp://1.2.3.4:11010`）。
    #[serde(default)]
    pub node: String,
    /// 网络名：同一组客户端必须一致。
    #[serde(default)]
    pub network_name: String,
    /// 网络密钥：同一组客户端必须一致。
    #[serde(default)]
    pub network_secret: String,
    /// 本机虚拟 IP（完整 IPv4，不含前缀）。
    #[serde(default)]
    pub virtual_ip: String,
    /// 登录时填的设备名；留空则用本机主机名。作为 NetworkConfig.hostname 下发给
    /// core，对端路由表里显示的就是它。老配置缺该字段时按缺省（空串）处理。
    #[serde(default)]
    pub device_name: String,
    /// 稳定实例 id：缺失时 core 会当场造新 uuid，每次套用都会多出一个实例。
    #[serde(default)]
    pub instance_id: String,
    /// 是否处于「已登录」状态。
    ///
    /// 直连模式没有服务端可以问登录态，全靠本地这份标记：登录成功置 true，
    /// 用户点「退出登录」置 false。字段保留下来是为了区分「登出但记住表单值」
    /// （`node` / `network_name` / `virtual_ip` 仍在，登录页可预填）与「已登录」。
    ///
    /// 历史：早期这个标记放在 WebView 的 localStorage（`easy_remote_direct_session`），
    /// 而配置在 `data.json`。手动卸载只删 `{app}`、不删 WebView2 用户数据目录，
    /// 于是重装后出现「显示已登录、但没有任何组网配置」的脏态。现在两样东西
    /// 同存一份文件、同生共死，不会再分裂。
    #[serde(default)]
    pub session_active: bool,
}

#[tauri::command]
pub fn get_direct_config() -> DirectConfig {
    streaming::read_data_json()
        .get("direct")
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub fn set_direct_config(config: DirectConfig) -> Result<(), String> {
    // 重新编辑并保存网络（session_active=true 的写入）：网络名/密钥/网段
    // 可能全变，发现子系统的运行时状态（端口/候选/物理 IP/探测节拍）对新
    // 网络没有意义，全清（2026-12-25 拍板——全清时机只有这个和客户端重启）。
    // 登出（false）与建网失败回滚（false）不清：那是同一个网络的会话开关。
    if config.session_active {
        crate::easy_remote::runtime::clear_all();
    }
    streaming::update_data_json(|root| {
        if let Ok(v) = serde_json::to_value(&config) {
            if let Some(obj) = root.as_object_mut() {
                obj.insert("direct".to_string(), v);
            }
        }
    })
}

/// 前端可见的客户端状态快照。
#[derive(Debug, Clone, Default, Serialize)]
pub struct ClientSnapshot {
    pub logged_in: bool,
    pub username: String,
    pub server_url: String,
    pub device_id: String,
    /// 令牌过期时间（unix 秒），0 表示未登录。
    pub token_expires_at: i64,
    pub virtual_ip: String,
    pub etag: String,
    pub last_error: String,
    /// 由下发配置渲染出的 easytier TOML；未登录时为空串。
    pub toml: String,
    pub device_name: String,
}

/// 「刷新配置」的返回：`changed` 表示服务端配置相对本机发生了变化，
/// 前端据此决定要不要重建网络（没变化就什么都不做）。
#[derive(Debug, Clone, Serialize)]
pub struct RefreshResult {
    pub changed: bool,
    pub snapshot: ClientSnapshot,
}

// ---------------------------------------------------------------------------
// HTTP 客户端
// ---------------------------------------------------------------------------

/// 业务错误，`status` 用来区分「令牌失效」和别的失败。
#[derive(Debug)]
pub struct ApiErr {
    pub status: u16,
    pub message: String,
}

impl std::fmt::Display for ApiErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<ApiErr> for String {
    fn from(e: ApiErr) -> Self {
        e.message
    }
}

#[derive(Debug, Deserialize)]
struct ErrBody {
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LoginResp {
    token: String,
    #[serde(default)]
    expires_at: i64,
}

#[derive(Debug, Serialize)]
struct LoginReq<'a> {
    username: &'a str,
    password: &'a str,
}

#[derive(Debug, Serialize)]
struct DeviceReq<'a> {
    device_id: &'a str,
    name: &'a str,
    platform: &'a str,
}

#[derive(Debug, Deserialize)]
struct DeviceListResp {
    #[serde(default)]
    devices: Vec<DeviceItem>,
}

/// 注册 / 同步的响应：下发配置 + 设备列表（对应服务端 `api/user.rs` 的 `HeartbeatResp`）。
///
/// 列表跟着同步回来，所以设备列表不必单独轮询：每轮同步成功推一次事件给前端即可。
#[derive(Debug, Default, Deserialize)]
struct HeartbeatResp {
    #[serde(default)]
    config: RemoteConfig,
    #[serde(default)]
    devices: Vec<DeviceItem>,
}

/// 注册表 HTTP 客户端。地址可以不带 `http://`。
/// 与注册表服务端的 HTTP 客户端（登录/心跳/设备列表）。
/// ⚠️ 已废弃（2026-12-18）：标准模式/注册表路径不再维护，见模块头注释。
pub struct ApiClient {
    base: String,
    http: reqwest::Client,
}

impl ApiClient {
    pub fn new(raw: &str) -> Result<Self, String> {
        let mut base = raw.trim().to_owned();
        if base.is_empty() {
            return Err("服务器地址不能为空".into());
        }
        if !base.contains("://") {
            base = format!("http://{base}");
        }
        let base = base.trim_end_matches('/').to_owned();
        // 用 `url::Url` 而不是 `reqwest::Url`：reqwest 的重导出在不同小版本间挪过位置，
        // 而 `url` 是本 crate 的直接依赖，路径稳定。
        let parsed: url::Url = base
            .parse()
            .map_err(|_| format!("服务器地址不合法：{raw}"))?;
        if parsed.host_str().is_none() {
            return Err(format!("服务器地址不合法：{raw}"));
        }
        // reqwest 0.13 用的是 rustls-no-provider，进程里必须先装好加密 provider，
        // 否则一旦配了 https，建连接时会 panic。install_default 是幂等的。
        // 以前这行是 easytier::utils::init_crypto_provider()，现在 easytier 不在客户端里了。
        // ring 被标 deprecated 的原因与取舍见 lib.rs 里同一处调用。
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))?;
        Ok(Self { base, http })
    }

    async fn error_of(resp: reqwest::Response) -> ApiErr {
        let status = resp.status().as_u16();
        let message = match resp.json::<ErrBody>().await {
            Ok(body) => body
                .message
                .or(body.error)
                .unwrap_or_else(|| format!("服务器返回 {status}")),
            Err(_) => format!("服务器返回 {status}"),
        };
        ApiErr { status, message }
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<LoginResp, ApiErr> {
        let resp = self
            .http
            .post(format!("{}/api/login", self.base))
            .json(&LoginReq { username, password })
            .send()
            .await
            .map_err(|e| ApiErr {
                status: 0,
                message: format!("连接服务器失败: {e}"),
            })?;
        if !resp.status().is_success() {
            return Err(Self::error_of(resp).await);
        }
        resp.json::<LoginResp>().await.map_err(|e| ApiErr {
            status: 0,
            message: format!("解析登录响应失败: {e}"),
        })
    }

    async fn device_call(
        &self,
        path: &str,
        token: &str,
        device: &DeviceReq<'_>,
    ) -> Result<reqwest::Response, ApiErr> {
        let resp = self
            .http
            .post(format!("{}{}", self.base, path))
            .bearer_auth(token)
            .json(device)
            .send()
            .await
            .map_err(|e| ApiErr {
                status: 0,
                message: format!("连接服务器失败: {e}"),
            })?;
        if !resp.status().is_success() {
            return Err(Self::error_of(resp).await);
        }
        Ok(resp)
    }

    pub async fn register(
        &self,
        token: &str,
        device: &DeviceReq<'_>,
    ) -> Result<HeartbeatResp, ApiErr> {
        let resp = self
            .device_call("/api/devices/register", token, device)
            .await?;
        resp.json::<HeartbeatResp>().await.map_err(|e| ApiErr {
            status: 0,
            message: format!("解析注册响应失败: {e}"),
        })
    }

    /// 定期同步：服务端固定回 200 + 「配置 + 设备列表」，不再有 304。
    /// 服务端不维护在线状态，这个接口只做「拉取」。
    pub async fn sync(
        &self,
        token: &str,
        device: &DeviceReq<'_>,
    ) -> Result<HeartbeatResp, ApiErr> {
        let resp = self
            .device_call("/api/devices/sync", token, device)
            .await?;
        resp.json::<HeartbeatResp>().await.map_err(|e| ApiErr {
            status: 0,
            message: format!("解析同步响应失败: {e}"),
        })
    }

    pub async fn list_devices(
        &self,
        token: &str,
        device_id: &str,
    ) -> Result<Vec<DeviceItem>, ApiErr> {
        let resp = self
            .http
            .get(format!("{}/api/devices", self.base))
            .bearer_auth(token)
            .query(&[("device_id", device_id)])
            .send()
            .await
            .map_err(|e| ApiErr {
                status: 0,
                message: format!("连接服务器失败: {e}"),
            })?;
        if !resp.status().is_success() {
            return Err(Self::error_of(resp).await);
        }
        let body = resp.json::<DeviceListResp>().await.map_err(|e| ApiErr {
            status: 0,
            message: format!("解析设备列表失败: {e}"),
        })?;
        Ok(body.devices)
    }

    /// 删除当前用户名下的一台设备档案（DELETE /api/devices/{device_id}）。
    ///
    /// 返回服务端是否真的删了档案：设备本来就不存在时为 false（前端无需报错）。
    /// 注意这删不掉正在运行的设备——它下一轮 sync 会重新注册回来。
    pub async fn delete_device(&self, token: &str, device_id: &str) -> Result<bool, ApiErr> {
        let resp = self
            .http
            .delete(format!("{}/api/devices/{}", self.base, device_id))
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| ApiErr {
                status: 0,
                message: format!("连接服务器失败: {e}"),
            })?;
        if !resp.status().is_success() {
            return Err(Self::error_of(resp).await);
        }
        #[derive(serde::Deserialize)]
        struct DeleteResp {
            #[serde(default)]
            deleted: bool,
        }
        let body = resp.json::<DeleteResp>().await.map_err(|e| ApiErr {
            status: 0,
            message: format!("解析删除响应失败: {e}"),
        })?;
        Ok(body.deleted)
    }
}

// ---------------------------------------------------------------------------
// 全局状态
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Runtime {
    last_config: Option<RemoteConfig>,
    last_error: String,
    /// 同步循环是否已在跑（进程内只允许一个）。
    sync_running: bool,
}

pub struct Client {
    cfg: Mutex<LocalConfig>,
    runtime: Mutex<Runtime>,
}

/// 进程内单例。首次访问时从磁盘加载，因此不依赖 Tauri 的 setup 时机。
pub static CLIENT: Lazy<Arc<Client>> = Lazy::new(|| {
    Arc::new(Client {
        cfg: Mutex::new(LocalConfig::load()),
        runtime: Mutex::new(Runtime::default()),
    })
});

impl Client {
    /// 当前本机设备名，用主机名，和服务端侧保持一致。
    pub fn device_name() -> String {
        std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "windows-pc".to_owned())
    }

    fn platform() -> &'static str {
        std::env::consts::OS
    }

    async fn snapshot(&self) -> ClientSnapshot {
        let cfg = self.cfg.lock().await.clone();
        // 直连模式没有服务端可问，登录态由 `data.json` 的 `direct` 承担。
        // **必须连配置一起校验**：只有 `session_active` 标记、配置却缺字段属于脏态
        // （历史遗留：标记在 WebView 的 localStorage、配置在 data.json，卸载只删后者），
        // 放行到主界面就是「显示已登录、但一个网络实例都没有」。
        //
        // 放在锁外读：这是文件 IO，`runtime` 锁在 refresh 期间会被长时间占用。
        let direct = get_direct_config();
        let direct_ready = direct.session_active
            && !direct.node.trim().is_empty()
            && !direct.network_name.trim().is_empty()
            && !direct.virtual_ip.trim().is_empty()
            && !direct.instance_id.trim().is_empty()
            && !direct.network_secret.trim().is_empty();
        let rt = self.runtime.lock().await;
        let toml = rt
            .last_config
            .as_ref()
            .map(|c| render_toml(c, &Self::device_name(), &cfg.device_id))
            .unwrap_or_default();
        ClientSnapshot {
            logged_in: !cfg.token.trim().is_empty() || direct_ready,
            username: cfg.username.clone(),
            server_url: cfg.server_url.clone(),
            device_id: cfg.device_id.clone(),
            token_expires_at: cfg.token_expires_at,
            virtual_ip: rt
                .last_config
                .as_ref()
                .map(|c| c.virtual_ip.clone())
                .unwrap_or_default(),
            etag: rt
                .last_config
                .as_ref()
                .map(|c| c.etag.clone())
                .unwrap_or_default(),
            last_error: rt.last_error.clone(),
            toml,
            device_name: Self::device_name(),
        }
    }

    /// 用账号密码登录，成功后注册本机设备并缓存下发配置。
    pub async fn login(
        &self,
        server: &str,
        username: &str,
        password: &str,
    ) -> Result<ClientSnapshot, String> {
        let username = username.trim();
        if username.is_empty() {
            return Err("用户名不能为空".into());
        }
        // 密码不落盘（见 [`LocalConfig`] 的说明）：每次登录都必须输入。
        if password.is_empty() {
            return Err("请输入密码".into());
        }
        let api = ApiClient::new(server)?;

        // 设备 ID 首次登录时生成，之后固定不变：服务端按它分配网段、记住设备名。
        let device_id = {
            let cfg = self.cfg.lock().await;
            if cfg.device_id.trim().is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                cfg.device_id.clone()
            }
        };

        let resp = api.login(username, password).await?;

        {
            let mut cfg = self.cfg.lock().await;
            cfg.server_url = api.base.clone();
            cfg.username = username.to_owned();
            cfg.token = resp.token.clone();
            cfg.token_expires_at = resp.expires_at;
            cfg.device_id = device_id.clone();
            cfg.save()?;
        }

        let name = Self::device_name();
        let device = DeviceReq {
            device_id: &device_id,
            name: &name,
            platform: Self::platform(),
        };
        let hello = api.register(&resp.token, &device).await?;

        {
            let mut rt = self.runtime.lock().await;
            rt.last_config = Some(hello.config);
            rt.last_error.clear();
        }
        Ok(self.snapshot().await)
    }

    /// 退出登录：**先断网，再清令牌**。
    ///
    /// 顺序和「多这一步」都是必要的：网络实例活在进程内（`InstanceManager`），
    /// 与登录态无关，只清 token 的话 TUN 网卡、虚拟 IP、peer 连接会继续存在，
    /// 用户以为已经断开、实际内网仍可达。
    ///
    /// 停实例失败**不阻断**登出：清令牌是更要紧的一步，否则用户会卡在登录态。
    /// 这里只把失败写到 stderr（debug 构建是控制台程序，能看见）。
    pub async fn logout(&self, app: &AppHandle) -> Result<ClientSnapshot, String> {
        let device_id = {
            let cfg = self.cfg.lock().await;
            cfg.device_id.clone()
        };
        // 实例 id 就是本机 device_id（见 `render_toml` 的 `instance_id`），
        // 所以不用先查实例列表；非 UUID 说明从没注册过，也没有实例可停。
        if let Ok(id) = uuid::Uuid::parse_str(device_id.trim()) {
            if let Err(e) = crate::easy_remote::stop_network_instance(app, id).await {
                eprintln!("logout: failed to stop network instance {id}: {e}");
            }
        }

        {
            let mut cfg = self.cfg.lock().await;
            cfg.token.clear();
            cfg.token_expires_at = 0;
            cfg.save()?;
        }
        {
            let mut rt = self.runtime.lock().await;
            rt.last_config = None;
            rt.last_error.clear();
        }
        Ok(self.snapshot().await)
    }

    /// 界面「刷新配置」：立刻打一次同步（不等 60 秒轮询），
    /// 配置真的变了才返回 `changed = true`，前端据此重建网络。
    pub async fn refresh(&self, app: &AppHandle) -> Result<RefreshResult, String> {
        let changed = self.sync_once(app).await?;
        Ok(RefreshResult {
            changed,
            snapshot: self.snapshot().await,
        })
    }

    pub async fn list_devices(&self) -> Result<Vec<DeviceItem>, String> {
        let (api, token, device_id) = self.auth().await?;
        api.list_devices(&token, &device_id)
            .await
            .map_err(String::from)
    }

    /// 删除设备档案（标准模式）：服务端注册表里真删。
    /// 直连模式的「删除设备」不走这里（见 lib.rs 的 forget_device）。
    pub async fn delete_device(&self, device_id: &str) -> Result<bool, String> {
        let (api, token, _device_id) = self.auth().await?;
        api.delete_device(&token, device_id)
            .await
            .map_err(String::from)
    }

    /// 组装「客户端 + 令牌 + 设备 ID」，登录态无效时给出明确错误。
    async fn auth(&self) -> Result<(ApiClient, String, String), String> {
        let cfg = self.cfg.lock().await.clone();
        if cfg.token.trim().is_empty() {
            return Err("尚未登录".into());
        }
        if cfg.server_url.trim().is_empty() {
            return Err("服务器地址为空".into());
        }
        let device_id = if cfg.device_id.trim().is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            cfg.device_id.clone()
        };
        let api = ApiClient::new(&cfg.server_url)?;
        Ok((api, cfg.token, device_id))
    }

    /// 单次同步：拉配置 + 设备列表，返回「服务端配置与本机之前的是否不同」。
    ///
    /// 服务端固定回 200 完整内容（不再有 304），所以「配置有没有变」在这里比较 etag 得出。
    /// 设备列表每次成功都会 emit 给前端，前端据此自动刷新「我的设备」。
    /// 在线状态与心跳无关：服务端不维护，前端按本机路由表自行判定。
    ///
    /// 返回值语义：
    /// - `Ok(true)`  → 配置变了（或本机原本没有配置），调用方应重建网络；
    /// - `Ok(false)` → 配置没变，什么都不用做；
    /// - `Err`       → 这次请求失败，错误已写进 `last_error`。
    pub async fn sync_once(&self, app: &AppHandle) -> Result<bool, String> {
        let (api, token, device_id) = self.auth().await?;
        // 本地原配置的 etag，用来判断这次拿到的配置是不是真的变了。
        let old_etag = {
            let rt = self.runtime.lock().await;
            rt.last_config
                .as_ref()
                .map(|c| c.etag.clone())
                .unwrap_or_default()
        };
        let name = Self::device_name();
        let device = DeviceReq {
            device_id: &device_id,
            name: &name,
            platform: Self::platform(),
        };

        match api.sync(&token, &device).await {
            Ok(resp) => {
                let HeartbeatResp { config, devices } = resp;
                // 本地原本没有配置时，冷启动首轮也算「变了」——调用方需要按新配置建网络。
                let had_config = !old_etag.is_empty();
                let changed = !had_config || old_etag != config.etag;
                // 用本机 device_id 作为实例 id：套用时覆盖同一实例，而不是新建网络。
                let toml = render_toml(&config, &name, &device_id);
                {
                    let mut rt = self.runtime.lock().await;
                    rt.last_config = Some(config);
                    rt.last_error.clear();
                }
                // 设备列表每次都推，和「配置是否变化」无关，纯粹用来刷新列表。
                let _ = app.emit(DEVICES_EVENT, devices);
                // 只在「本地本来就有配置」时才广播变更：冷启动第一次同步不是配置变更，
                // 广播出去会让前端每次启动都弹一条「服务端配置已更新」的误导性提示。
                if had_config && changed {
                    let _ = app.emit(CONFIG_CHANGED_EVENT, toml);
                }
                Ok(changed)
            }
            Err(e) => {
                let session_lost = e.status == 401;
                {
                    let mut rt = self.runtime.lock().await;
                    rt.last_error = e.message.clone();
                }
                if session_lost {
                    // 令牌失效或被删除：清掉本地令牌，让界面回到登录页。
                    let mut cfg = self.cfg.lock().await;
                    cfg.token.clear();
                    let _ = cfg.save();
                    drop(cfg);
                    let _ = app.emit(SESSION_LOST_EVENT, e.message.clone());
                }
                Err(e.message)
            }
        }
    }

    /// 确保后台同步循环在跑；重复调用不会叠加。
    ///
    /// **进程启动时就要调用一次**。冷启动时本地已有令牌、用户不会经过登录页，
    /// 而这里原先只在 `client_login` 里启动过 —— 重启客户端后一次都不会拉，
    /// 配置和设备列表就一直是空（表现就是「放一会儿再点刷新，列表是空的」）。
    ///
    /// 两个刻意的设计：
    /// - **未登录不退出**，只空转等待。这样启动时无条件调用即可，
    ///   登出再登录也不用重启循环（`sync_running` 保证进程内只有一个）。
    /// - **第一轮先立刻打一次**，不等 60 秒，否则刚启动列表和配置都还是空的。
    ///
    /// 另外这一轮立即同步还顺带解决了「冷启动拿不到配置」：此时本地 etag 为空，
    /// 服务端会回 200 + 完整配置，直接填进 runtime，UI 的虚拟 IP / etag 立刻有值。
    pub fn spawn_sync(self: &Arc<Self>, app: AppHandle) {
        let me = self.clone();
        tauri::async_runtime::spawn(async move {
            {
                let mut rt = me.runtime.lock().await;
                if rt.sync_running {
                    return;
                }
                rt.sync_running = true;
            }
            loop {
                let logged_in = {
                    let cfg = me.cfg.lock().await;
                    !cfg.token.trim().is_empty()
                };
                if logged_in {
                    let _ = me.sync_once(&app).await;
                }
                tokio::time::sleep(Duration::from_secs(SYNC_INTERVAL_SECS)).await;
            }
        });
    }
}

// ---------------------------------------------------------------------------
// TOML 渲染
// ---------------------------------------------------------------------------

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 把下发配置渲染成 easytier 的 TOML。
///
/// 几点刻意的选择：
/// - `listeners = ["udp://0.0.0.0:12010"]`：监听一个 UDP 端口，供同网络设备做
///   局域网直连（见下文 listeners 处的注释）；除此之外客户端仍只主动连服务端会合点。
/// - `no_tun = false`：串流要走虚拟网卡，让未改动的 Moonlight/Sunshine 直接连虚拟 IP。
/// - `rpc_portal` **不写在这里**：easytier 只认命令行参数或 `ET_RPC_PORTAL`，
///   配置文件里的同名字段不生效。
/// - `instance_id` 必须写**稳定的本机 device_id**：`TomlConfig::get_id()` 在缺省时会当场
///   `Uuid::new_v4()` 造一个（easytier-core/src/config/toml.rs），于是每次「套用配置」解析出
///   的实例 id 都不同，core 的 `run_network_instance` 会当成全新实例创建 —— 表现就是
///   「每套用一次就多一个网络」。同 id + `overwrite = true` 才会走 replacing 覆盖分支。
/// 渲染注册表模式下发给 core 的 TOML。
/// ⚠️ 已废弃（2026-12-18）：标准模式/注册表路径不再维护，仅剩快照展示与
/// 心跳配置变更两条死路径在引用；直连模式建网走前端 `buildDirectNetworkConfig`，
/// 不经过本函数。修改 flags 默认值请去前端 `DIRECT_DEFAULTS`，改这里无效。
pub fn render_toml(cfg: &RemoteConfig, hostname: &str, instance_id: &str) -> String {
    let mut s = String::new();
    s.push_str("instance_name = \"easy-remote\"\n");
    s.push_str(&format!("hostname = {}\n", quote(hostname)));
    // 非 UUID 时宁可不写：退回 core 自己生成，也不至于写出非法 TOML 让解析失败。
    if uuid::Uuid::parse_str(instance_id.trim()).is_ok() {
        s.push_str(&format!("instance_id = {}\n", quote(instance_id.trim())));
    }

    let prefix = if cfg.prefix_len == 0 {
        24
    } else {
        cfg.prefix_len
    };
    if !cfg.virtual_ip.trim().is_empty() {
        s.push_str(&format!(
            "ipv4 = {}\n",
            quote(&format!("{}/{}", cfg.virtual_ip.trim(), prefix))
        ));
    }
    // 监听 UDP 12010，为局域网直连做准备：同网络对端的直连器会从 peer info 里
    // 拿到这条 listener（host 是 0.0.0.0 时，direct/mod.rs:506 会把它展开成本机
    // 上报的所有网卡地址逐个尝试），组合成 `udp://<对端局域网IP>:12010` 直接连上，
    // 不需要打洞。只监听 UDP —— 设备间数据面只有 UDP 打洞一条路，TCP listener
    // 没有消费方。端口 12010 与发现服务 48979（Sunshine 基口 48989 − 10）相邻，
    // 避开 easytier 默认的 11010。
    // （不再考虑与会合节点端口冲突：本项目的注册表服务端已废弃，客户端只连
    // 外部会合点，同一台机器上不会再跑一个自己部署的会合节点。）
    // 防火墙规则「easy-remote Client」按程序放行 TCP+UDP 入站，无需新增规则。
    s.push_str("listeners = [\"udp://0.0.0.0:12010\"]\n");

    s.push_str("\n[network_identity]\n");
    s.push_str(&format!("network_name = {}\n", quote(&cfg.network_name)));
    s.push_str(&format!(
        "network_secret = {}\n",
        quote(&cfg.network_secret)
    ));

    // 会合点协议偏好：服务端同时监听 tcp/udp 时只用 udp。
    //
    // 理由：两条 uri 会变成同一个 peer 下的两条 conn，core 每 5 秒按 RTT 重选一次，
    // 选中 tcp 时媒体流退化成 "TCP in TCP"，丢包引起队头阻塞，串流会明显卡顿；
    // 而 NAT 打洞本身只有 udp 才有意义（tcp 那条基本只是明文隧道转发）。
    // 只有服务端确实没开 udp（`listen_udp = 0`）时，才回落到 tcp。
    let all_servers: Vec<&str> = cfg
        .public_servers
        .iter()
        .map(|server| server.trim())
        .filter(|server| !server.is_empty())
        .collect();
    let udp_servers: Vec<&str> = all_servers
        .iter()
        .copied()
        .filter(|server| {
            // 用 get(..6) 而不是切片：非 ASCII 边界的切片会 panic。
            server
                .get(..6)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("udp://"))
        })
        .collect();
    let servers = if udp_servers.is_empty() {
        all_servers
    } else {
        udp_servers
    };

    for server in servers {
        s.push_str("\n[[peer]]\n");
        s.push_str(&format!("uri = {}\n", quote(server)));
    }

    s.push_str("\n[flags]\n");
    let mtu = if cfg.mtu == 0 { 1380 } else { cfg.mtu };
    s.push_str(&format!("mtu = {mtu}\n"));
    // 由服务端下发（`RemoteConfig::latency_first`，源是 `CLIENT_LATENCY_FIRST`）。
    s.push_str(&format!("latency_first = {}\n", cfg.latency_first));
    // 出站直连优先挑 UDP listener（打洞只有 UDP 有意义）。
    s.push_str("default_protocol = \"udp\"\n");
    // 2026-12-02 决策：全网禁用数据中继。本机不再给同网络其他设备转发数据面
    // （控制面不受影响，打洞协调照常）。代价：本机与对端打洞失败且无其他路径
    // 时彻底断连，而不是退回中继慢速可用。服务端同日已开 `disable_relay_data`。
    s.push_str("disable_relay_data = true\n");
    // 关掉 UPnP / NAT-PMP 端口映射（2026-12-07 定）：家用路由器既不响应 SSDP
    // （igd 发现 1 秒超时），也不支持 nat-pmp，映射从来没成功过，却让每个打洞
    // socket 白等 1 秒并刷两条 WARN。映射对象只是打洞临时 socket（租约 300 秒），
    // 与主监听 12010 无关，关掉后走纯 stun-only，打洞行为不变。
    s.push_str("disable_upnp = true\n");
    // 默认开启 RPC 转发（2026-12-07 用户要求）：只转发**控制面** RPC 包，
    // 打洞协调依赖它——不开时对端的 peer 信息/路由同步可能拿不到中间节点，
    // 表现为「表里有设备但一直打洞失败」。与上面的 disable_relay_data 不冲突：
    // 那条禁的是数据面，这条放的是控制面。
    s.push_str("relay_all_peer_rpc = true\n");
    // 只接受网络密钥匹配的入站连接。本机监听 `udp://0.0.0.0:12010`，此开关拦截
    // 的就是连进这个端口的连接：同网络设备走 `matches_local_network_secret()`
    // 放行（局域网直连不受影响）；主动连 PublicServer 是出站路径，不经过这个
    // 检查。陌生网络将无法借本机接入或中继。
    s.push_str("private_mode = true\n");
    s.push_str("no_tun = false\n");
    s.push_str("enable_encryption = true\n");
    // 临时实验（验证完就删）：禁用 TCP 打洞，逼 core 走 UDP 打洞。
    //
    // 起因：本机与对端 NAT 都是 PortRestricted，peer 表显示 `p2p + tcp` 直连。
    // core 的 TCP 打洞（`connectivity/hole_punch/tcp.rs`，默认 feature `tcp-hole-punch`）
    // 靠 exchange_mapped_addr + 同时打开（SYN）抢先建连，之后 select_conn 按 RTT
    // 选中它，UDP 那条可能因此不再尝试。
    // 关掉后若 UDP 打洞仍不通，两端会退回经公网服务器中继（relay），延迟和带宽都会变差。
    s.push_str("disable_tcp_hole_punching = true\n");
    s
}

// ---------------------------------------------------------------------------
// Tauri 命令（⚠️ client_login/refresh/list_devices/delete_device 属废弃的
// 注册表路径，不再维护；client_state/logout 混合了直连态，仍是活代码）
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn client_state() -> Result<ClientSnapshot, String> {
    Ok(CLIENT.snapshot().await)
}

#[tauri::command]
pub async fn client_login(
    app: AppHandle,
    server: String,
    username: String,
    password: String,
) -> Result<ClientSnapshot, String> {
    let snapshot = CLIENT.login(&server, &username, &password).await?;
    CLIENT.spawn_sync(app);
    Ok(snapshot)
}

/// 退出登录。`app` 由 Tauri 自动注入，前端调用不用传。
///
/// 需要 `AppHandle` 是因为停网络实例要走 `GUIHost`，而它要求一个 AppHandle。
#[tauri::command]
pub async fn client_logout(app: AppHandle) -> Result<ClientSnapshot, String> {
    CLIENT.logout(&app).await
}

#[tauri::command]
pub async fn client_refresh(app: AppHandle) -> Result<RefreshResult, String> {
    CLIENT.refresh(&app).await
}

#[tauri::command]
pub async fn client_list_devices() -> Result<Vec<DeviceItem>, String> {
    CLIENT.list_devices().await
}

/// 删除设备档案（标准模式）：服务端注册表里真删。
/// 返回服务端是否真的删了（false = 档案本来就不存在，前端无需报错）。
/// 在线设备下一轮 sync 会重新注册回来，这是预期行为——删除的意义是清理离线残留。
#[tauri::command]
pub async fn client_delete_device(device_id: String) -> Result<bool, String> {
    CLIENT.delete_device(&device_id).await
}
