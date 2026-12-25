//! Sunshine 自动配对 —— 发起方（A 侧）。
//!
//! 目标：用户点一次「连接」，不再手抄 PIN。
//!
//! 模块分工：
//!
//! - [`ini`]：读 `Moonlight.ini`（本机客户端证书 / 私钥 / 主机记录），写 `srvcert`
//! - [`probe`]：用本机证书对 `https://<ip>:48984/serverinfo` 做 mTLS，**精确**判断配没配上
//! - [`handshake`]：自研的 5 阶段 NvHTTP 配对协议，不启 Moonlight 进程（暂未接入主流程）
//! - 本模块：串联流程 —— 判定 → 清残留会话 → 起 `moonlight pair` → 提交 PIN → 等证书落盘
//!
//! # 为什么判定要探测而不是比对列表
//!
//! Sunshine 的 `/api/clients/list` 只返回 `name` / `uuid` / `enabled`，**没有证书**；
//! 而 `name` 是 `POST /api/pin` 里原样存下来的自由文本（`nvhttp.cpp:1174`），
//! `uuid` 每次配对都现生成、Moonlight 侧不知道。拿它俩当身份都不严谨。
//!
//! 唯一精确的判据是「拿本机证书去问对端认不认」：GameStream 的 HTTPS 端口强制
//! 客户端证书，能通就说明证书在授权列表里。详见 [`probe`]。
//!
//! # 目前仍然起 Moonlight 进程的原因
//!
//! [`handshake`] 虽然把协议实现了，但还没接进主流程（要先在真机上跑通）。
//! 所以现在仍然沿用「起 `moonlight pair` + 代填 PIN」：Moonlight 负责生成/持有
//! 客户端身份并落盘，我们只负责批准 PIN。
//!
//! 三条来自上游源码的硬约束，决定了这里为什么这么写：
//!
//! 1. **`moonlight pair` 不会自己退出**。成功后它停在
//!    「Pairing completed successfully」对话框，只有用户点 OK 才
//!    `Qt.quit()`（`moonlight-qt/app/gui/CliPair.qml`）；失败同样弹
//!    `errorDialog`。Windows 包里也没有 `qoffscreen.dll`，没法用
//!    `-platform offscreen` 藏起来。所以本模块**从不等待进程自然退出**：
//!    拿到 `/api/pin` 的结论就 kill，进程靠 `kill_on_drop` 兜底。
//!
//! 2. **`POST /api/pin` 自己会阻塞**，最长 `ping_timeout`（默认 10s），
//!    见 `Sunshine/src/nvhttp.cpp` 的 `pin()`。超时必须给足。
//!
//! 3. **等 PIN 的会话不会被自动驱逐**（`evict_abandoned_pair_session`
//!    对 `PAIR_PHASE::NONE` 直接返回 false），而 Moonlight 的 `uniqueid`
//!    是持久化的 —— 上一次失败留下的会话会让这次 stage#1 直接吃 409。
//!    所以起进程之前必须先清空挂起列表。
//!
//! 4. **证书是本机异步落盘的**。`POST /api/pin` 返回 true 只表示服务端收完了
//!    stage#4；客户端要再跑 `saveHost()` → 唤醒后台刷盘线程 → 才把 `srvcert`
//!    写进 `Moonlight.ini`（`computermanager.cpp:621-625`）。刷盘不在主线程，
//!    所以拿到 true 之后**不能立刻 kill**，必须等 ini 里出现新证书再收进程。
//!
//! 端口与凭据：对端被控端设置页配置的 Sunshine 端口，配对前**必须**先查对端
//! 的发现服务（`crate::easy_remote::discovery`）拿真实值——查不到视为对端未启动客户端，
//! 直接报错。host 上显式写的端口会被剥离、不生效。
//!
//! **Web UI 请求一律走对端代理**（2026-12-18 改版）：所有 `/api/pin`、
//! `/api/qr-pair` 请求发到对端发现端口（48979 = Sunshine 基口 − 10）的
//! `/peer/*`，由 svc 用 local-auth.token（基地版）或用户配置的账密
//! （官方版）认证本机 Sunshine。控制端认证用 HTTP Basic = 网络名 / 网络密钥
//! ——**Sunshine 账密不再出现在控制端**，[Creds] 的字段语义就是网络凭据。

mod flavor;
mod handshake;
mod identity;
mod ini;
mod probe;
mod xml;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

/// 等配对会话出现的上限。
///
/// Moonlight 先 seek 主机（上限 10s，`cli/pair.cpp` 的 `COMPUTER_SEEK_TIMEOUT`），
/// 再发 stage#1；请求一落地 Sunshine 就建会话，`/api/pin` 立刻查得到。
///
/// 上限不能给大：stage#1 请求自身的超时是 **5 秒**（`nvhttp.cpp` 的
/// `REQUEST_TIMEOUT_MS`），超过它 Moonlight 已经自己放弃，再等只是让用户干等。
const PENDING_TIMEOUT: Duration = Duration::from_secs(4);

/// 提交 PIN 后等「两端真正可用」的上限。
///
/// 判据见 `wait_until_usable` 的注释：对端认本机证书 + 本机 ini 里有对应记录。
const VERIFY_TIMEOUT: Duration = Duration::from_secs(10);

/// 复核的轮询间隔。
///
/// 每轮是一次完整的 mTLS 握手，不能太密；500ms 下 10 秒最多 20 次，对
/// Sunshine 来说没有压力。
const VERIFY_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// 优雅关闭 Moonlight 触发配置落盘后，留给最后一轮复核的时间。
///
/// Moonlight 退出时 QSettings 析构会强制 flush（`QConfFile` 写出），落盘通常
/// 毫秒级；5 秒是给磁盘慢 / 杀毒软件扫描 ini 文件等情况留的余量。
const RESCUE_RECHECK_TIMEOUT: Duration = Duration::from_secs(5);

/// `POST /api/pin` 的超时。它阻塞到握手结束，最长 `ping_timeout`（默认 10s）。
const SUBMIT_TIMEOUT: Duration = Duration::from_secs(25);

/// 轮询间隔。
const POLL_INTERVAL: Duration = Duration::from_millis(400);

/// 单次请求的超时。
const PROBE_TIMEOUT: Duration = Duration::from_secs(8);

// ---------------------------------------------------------------------------
// 对外类型
// ---------------------------------------------------------------------------

/// 配对结果。字段全部给前端直接用，`stage` 用来说明卡在哪一步。
#[derive(Debug, Clone, Serialize)]
pub struct PairReport {
    pub ok: bool,
    /// 本来就配过，没起 Moonlight 进程。
    pub already_paired: bool,
    /// 完成到哪一步：`check` / `cancel` / `launch` / `pending` / `submit` /
    /// `auth`（对端代理拒绝了网络凭据）/ `saved`（对端与本机都完成）/
    /// `persist`（对端完成、本机没写盘）。
    pub stage: String,
    pub message: String,
    /// 对端代理拒绝了网络凭据（401/403）。含义=两台设备不在同一个网络；
    /// 前端据此弹提示，不再让用户输入账号（Sunshine 账密已不出控制端）。
    pub creds_rejected: bool,
    pub pin: String,
    pub pairing_id: String,
    pub elapsed_ms: u64,
}

impl PairReport {
    fn done(started: Instant, stage: &str, ok: bool, message: String) -> Self {
        Self {
            ok,
            already_paired: false,
            stage: stage.to_string(),
            message,
            creds_rejected: false,
            pin: String::new(),
            pairing_id: String::new(),
            elapsed_ms: started.elapsed().as_millis() as u64,
        }
    }
}

/// 对端代理的认证凭据：**网络名 / 网络密钥**（不是 Sunshine 账密）。
///
/// 2026-12-18 改版后所有 Web UI 请求都走对端发现端口的代理
/// （`http://{host}:48979/peer/*`），svc 收到后用网络凭据校验控制端、
/// 用 local-auth.token（基地版）或用户配置账密（官方版）认证本机 Sunshine。
/// 字段名保留 username/password 是为了少动调用点，语义按网络凭据读。
#[derive(Debug, Clone)]
pub struct Creds {
    pub username: String,
    pub password: String,
}

// ---------------------------------------------------------------------------
// 上游 Web API 的响应体
// ---------------------------------------------------------------------------

/// `GET /api/pin` 里的一项。字段见 `Sunshine/src/nvhttp.cpp` 的 `get_pending_pairings`。
#[derive(Debug, Clone, Deserialize)]
struct Pending {
    id: String,
    #[serde(default)]
    #[allow(dead_code)]
    name: String,
    #[serde(default)]
    #[allow(dead_code)]
    address: String,
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------

/// 在 `host` 上完成一次配对。`host` 可以是 `10.144.0.2` 或 `10.144.0.2:48989`。
///
/// `client_name` 会作为配对名写进对端的已配对列表，用主机名即可。
///
/// Web UI 凭据 = 查发现服务时命中的**网络凭据**（网络名 / 网络密钥）；
/// 对端 401 意味着两台设备不在同一个网络，而不是账号错了。
///
/// `force_handshake` 为 `true` 时强制走自研握手且**失败不回退**（前端「静默配对」
/// 测试按钮用）：测试要暴露的就是自研路径本身的问题，回退反而掩盖结论。
pub async fn pair_host(
    app: &tauri::AppHandle,
    raw_host: &str,
    client_name: &str,
    force_handshake: bool,
) -> Result<PairReport> {
    let started = Instant::now();

    // host 上可能残留 `:端口` 后缀（旧数据 / 手输），剥离后统一以发现服务
    // 下发的端口为准。查不到发现服务 = 对端没启动客户端或不在同一个网络
    // = 直接报错，不允许拿默认端口盲连。
    let host = crate::easy_remote::discovery::split_host(raw_host);
    if host.is_empty() {
        anyhow::bail!("主机地址为空");
    }

    // 端口/凭据来源（2026-12-24/25 用户拍板）：只读运行时内存态（调度器每
    // 5s 刷新），不做现查兜底。端口状态由被控端 svc 自己说了算（discover
    // 的 200/503），控制端不二次验证。
    //
    // 凭据：统一取本机唯一那套网络配置——凭据不一致则组网都不可能成功，
    // 路由表在线 = 同网已证，配对路径不需要操心凭据验证。
    let access = crate::easy_remote::resolve_peer_state(app, &host)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let creds = Creds {
        username: access.creds.0,
        password: access.creds.1,
    };
    // 版本恒为基地版：svc 是自家代码，discover 响应里 flavor 写死
    // "foundation"（官方版没有 easy-remote-svc 宿主，discover 端点本身
    // 就是基地版专属）。
    let flavor = flavor::PairFlavor::Foundation;
    let http_port = access.port;
    // 2026-12-25 拍板：有物理直连地址就优先直连物理地址（绕过隧道）。
    // `base`（Web UI 代理地址）和 `nv_addr`（Sunshine 串流地址）都用它；
    // 没有物理地址才用虚拟 IP 走隧道。两种形态都是 `IP:端口`，调用方
    // 无需区分。
    //
    // 配对状态与地址无关：Moonlight 按服务端 UUID 索引主机记录与证书
    // （`computermanager.cpp:870` 的 `m_KnownHosts.value(uuid)`），换地址
    // 拿到的 serverinfo 里 uuid 不变，已配对设备不会因此变未配对。
    let route = access.route_kind;
    let target_host = access.physical_ip.clone().unwrap_or_else(|| host.clone());
    // 路由类型给 Moonlight 的 `--route` 参数用。2026-12-25 用户拍板：控制端
    // 先恒传，moon 侧的参数解析由用户自己去加（注意：旧版 moon 的
    // `handleUnknownOptions()` 遇未知参数会 exit(1)，moon 侧加好前跑旧包会
    // 直接失败）。
    let route_arg = route.as_str();
    // 所有 Web UI 请求走对端发现端口的代理（svc 用 local-auth.token 认证
    // 本机 Sunshine），不再直连对端 Web UI。scheme 恒 http（发现服务本身
    // 是明文 HTTP），网络凭据已在发现查询里验证过。
    let base = format!(
        "http://{target_host}:{}",
        crate::easy_remote::discovery::discovery_port()
    );
    let nv_addr = format!("{target_host}:{http_port}");
    log_line(&format!(
        "发现服务：对端串流 base={nv_addr}（版本={}，路由={route_arg}），Web UI 请求走代理 {base}",
        flavor.as_str(),
    ));

    let client = http_client()?;
    // Moonlight 路径唯一来源是「控制端设置」页的配置（data/data.json）。
    let exe = crate::easy_remote::streaming::resolve_moonlight_path()
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    // 本机 ini 快照：客户端身份（用来探测）+ 主机记录（用来判断「是否已配对」）。
    // 注意：ini 的**路径**不能在这里锁死 —— 全新目录首配时 Moonlight 会现场
    // 创建 `Moonlight Game Streaming Project\` 子目录，轮询必须每轮重新定位
    // （见 `current_ini_path`）。
    let state = ini::State::load(&exe);

    log_line(&format!(
        "=== 配对开始 {raw_host}（client_name={client_name}）==="
    ));
    log_line(&format!(
        "Moonlight exe={}，Sunshine HTTP={nv_addr}，Web UI={base}",
        exe.display()
    ));
    dump_state("开始前", &state);

    // --- 1. 精确判断是不是已经配过 ---
    //
    // 判据只有一条：**拿本机证书去敲对端的 GameStream HTTPS**。能通就说明对端
    // 已经把这张证书列进授权列表了（`verify_client_certificate`），通不了就是没配。
    // 不比对名字和 IP —— 那两个都不是身份，理由见 `probe` 模块头。
    //
    // 先判再起进程还有一个实际好处：已配对时 `moonlight pair` 会在 seek 阶段
    // 直接报 "already paired" 退出（`cli/pair.cpp:79-84`），白闪一个窗口。
    //
    // 探测用 `target_host`（实际要连的地址，物理 IP 优先）：问的是「这台
    // 主机认不认我的证书」，连的地址和探的地址必须一致，否则会出现
    // 「探的是虚拟 IP、连的是物理 IP」这种错位。
    if let Some(paired) = check_already_paired(&state, &target_host, http_port, started).await {
        return Ok(paired);
    }

    // --- 1.5 自研握手（唯一配对路径） ---
    //
    // 2026-12-25 拍板：**官方（moonlight pair 子进程）配对流程的调用已摘除**，
    // 配对恒走自研握手，失败直接上报，不再回退到下面的 moonlight 流程。
    //
    // 原因：flavor 写死 Foundation（本函数上方），`has_preset_pin()` 恒为
    // true，所以这个 if 条件**恒真**；而基地版没有 `GET /api/pin` 端点，
    // moonlight 流程对基地版必然失败，回退只会多失败一次还多闪一个窗口。
    //
    // 条件保留不简化（`force_handshake` / `use_handshake_mode()` 照旧引用），
    // 官方流程的函数（fetch_pending / wait_for_pending / submit_pin /
    // wait_until_usable / rescue_flush 等）也**全部保留未删**——将来若要支持
    // 官方版 Sunshine，把这里的 match 改回「Err 时继续往下走」即可接回。
    if force_handshake || use_handshake_mode() || flavor.has_preset_pin() {
        match pair_direct(
            &exe,
            &target_host,
            http_port,
            &base,
            flavor,
            client_name,
            &creds,
            started,
        )
        .await
        {
            Ok(report) => return Ok(report),
            Err(e) => return Err(e),
        }
    }

    // ------------------------------------------------------------------
    // ↓↓↓ 官方（moonlight pair 子进程）配对流程 ↓↓↓
    //
    // **2026-12-25 起不再被调用**（上方自研握手失败已直接 return Err，
    // 永远走不到这里）。代码保留未删，接回方法见上方注释。
    // ------------------------------------------------------------------

    // --- 2. 清掉挂起会话 ---
    // 不清的话，同一 uniqueid 的上次残留会让这次 stage#1 直接 409。
    // `/api/pin` 只列出「等 PIN」的会话，都是没人批准过的，清掉不会影响已配对设备。
    // 已知代价：若同一时刻别人也在这台机器上配对，会一并清掉（配对是低频操作，可接受）。
    let pending = match fetch_pending(&client, &base, &creds).await {
        Ok(pending) => pending,
        Err(e) => return auth_report_or_err(started, e),
    };
    let mut cancelled = 0usize;
    for item in &pending {
        if cancel(&client, &base, &creds, &item.id).await.is_ok() {
            cancelled += 1;
        }
    }
    if cancelled > 0 {
        log_line(&format!("清掉 {cancelled} 个挂起配对会话"));
    }

    // --- 3. 起 moonlight pair ---
    let pin = gen_pin();
    let mut cmd = Command::new(&exe);
    cmd.arg("pair")
        .arg(&nv_addr)
        .arg("--pin")
        .arg(&pin)
        // 路由类型（2026-12-25 用户拍板）：恒传，告诉 Moonlight 这次走的是
        // 哪条路（lan / p2p / relay）。moon 侧的参数解析由用户自己加。
        .arg("--route")
        .arg(route_arg)
        // 便携版把 cache/ 放 exe 同级目录，cwd 跟着 exe 走最稳。
        .current_dir(exe.parent().unwrap_or(Path::new(".")))
        // 它的 UI 会停在对话框上，函数任何路径退出都要把它带走。
        .kill_on_drop(true)
        .stdin(Stdio::null())
        // 输出转发到调试日志：Moonlight 报什么（连不上 / already paired /
        // 证书错误）只有它自己知道，之前这两路被丢弃，失败时只能瞎猜。
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .with_context(|| format!("启动 Moonlight 失败（{}）", exe.display()))?;
    log_line(&format!(
        "拉起 moonlight pair {nv_addr} --pin {pin}（pid {:?}）",
        child.id()
    ));
    // 两条流类型不同（ChildStdout / ChildStderr），装箱抹平后统一转发。
    // `+ Send` 是 tokio::spawn 的硬要求（future 要能跨线程调度）。
    let streams: [(&str, Option<Box<dyn tokio::io::AsyncRead + Unpin + Send>>); 2] = [
        (
            "out",
            child.stdout.take().map(|s| Box::new(s) as _),
        ),
        (
            "err",
            child.stderr.take().map(|s| Box::new(s) as _),
        ),
    ];
    for (name, stream) in streams {
        if let Some(stream) = stream {
            tokio::spawn(async move {
                let mut lines = BufReader::new(stream).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    log_line(&format!("[moonlight {name}] {line}"));
                }
            });
        }
    }

    // --- 4. 等会话出现 ---
    let pairing_id = match wait_for_pending(&client, &base, &creds, &mut child).await {
        Ok(Some(id)) => id,
        Ok(None) => {
            // 进程还在但没会话，两种可能：
            //   a) Moonlight 自己认为已配对，在 seek 阶段就报 "already paired" 退出
            //      （`cli/pair.cpp:79-84`）—— 但它只在 HTTPS 探测成功时才这么判，
            //      而我们在第 1 步已经用同样的方式探过且失败了，所以这种情况说明
            //      两边对「证书是否有效」的看法不一致；
            //   b) 它连不上 48989。
            // （2026-12-18 删掉此处对 GET /api/clients/list 的诊断调用：列表只有
            //   name/uuid 数量，既证明不了本机记录在不在里面，"删旧记录"的建议还
            //   可能误导用户删掉其他设备的配对。失败结论只留 mTLS 探测结果。）
            let alive = child.try_wait().ok().flatten().is_none();
            kill_child(&mut child).await;
            // 连不上 = 网络问题：让物理链路探测立刻重跑一次，别让用户干等
            // 60 秒复核周期。**不动物理 IP 本身**（存废只由探测结果决定）。
            crate::easy_remote::runtime::trigger_probe_now(&host);
            return Ok(PairReport::done(
                started,
                "pending",
                false,
                if alive {
                    format!(
                        "{} 秒内对端没有出现配对请求，Moonlight 可能认为已配对而提前退出（看它弹出的窗口）",
                        PENDING_TIMEOUT.as_secs()
                    )
                }
                else {
                    format!("Moonlight 提前退出，未能连上 {nv_addr}")
                },
            ));
        }
        Err(e) => {
            kill_child(&mut child).await;
            // Web UI 请求失败：网络类错误（连接被拒 / 超时）才触发重探，
            // 凭据被拒（401/403）不是网络问题，不触发。
            if !e.downcast_ref::<AuthRejected>().is_some() {
                crate::easy_remote::runtime::trigger_probe_now(&host);
            }
            return auth_report_or_err(started, e);
        }
    };

    // --- 5. 提交 PIN ---
    let submitted = submit_pin(&client, &base, &creds, &pairing_id, &pin, client_name).await;
    let ok = match submitted {
        Ok(v) => v,
        Err(e) => {
            kill_child(&mut child).await;
            return auth_report_or_err(started, e);
        }
    };
    log_line(&format!("POST /api/pin 返回 status={ok}"));

    // --- 6. 等两端真正打通 ---
    //
    // 判据只有一个：**对端认本机证书（probe 通过）且本机 ini 里有对应的可用记录**。
    // 与 `check_already_paired` 完全同源，见 `wait_until_usable` 的注释。
    // 复核用 `target_host`（实际连的地址），ini 记录兜底匹配用 `host`
    //（虚拟 IP）——ini 里的主机记录是当初连接的地址写的。
    let mut usable = ok && wait_until_usable(&exe, &target_host, &host, http_port).await;

    // 轮询没等到时，先别急着判失败：Moonlight 的主机记录可能还躺在它进程内的
    // QSettings 缓存里（全新设备首次配对时尤其明显 —— ini 文件都是它现场创建
    // 的）。优雅关闭逼它落盘，再给最后一轮复核机会；仍不行才按失败上报。
    // 顺序很重要：救援失败后的 `kill_child` 是强杀，会丢未 flush 的缓存，
    // 所以救援必须在强杀之前。
    if ok && !usable {
        usable = rescue_flush(&mut child, &exe, &target_host, &host, http_port).await;
    }

    // 无论成败，这里都要收进程：它的窗口不会自己关。
    let exited = child.try_wait().ok().flatten();
    kill_child(&mut child).await;

    let (stage, message, final_ok) = if !ok {
        (
            "submit",
            format!(
                "PIN 未通过，握手失败{}；请重试一次",
                if exited.is_some() { "（Moonlight 已退出）" } else { "" },
            ),
            false,
        )
    }
    else if usable {
        (
            "verified",
            format!("配对成功：{client_name} ↔ {nv_addr}（已用证书向对端复核通过）"),
            true,
        )
    }
    else {
        (
            "unverified",
            format!(
                "对端已接受配对，但 {} 秒内（含优雅关闭后的最后复核）未能确认本机记录。\
                 配对很可能已经完成：稍等几秒再点一次进入桌面即可，无需重新配对",
                VERIFY_TIMEOUT.as_secs()
            ),
            false,
        )
    };

    log_line(&format!(
        "=== 配对结束 stage={stage} ok={final_ok} 耗时 {} ms ===",
        started.elapsed().as_millis()
    ));
    if !final_ok && ok {
        // 失败收尾时把 ini 终态也留档，方便和「开始前」的快照对比。
        dump_state("结束时", &ini::State::load_at(&current_ini_path(&exe)));
    }

    Ok(PairReport {
        ok: final_ok,
        already_paired: false,
        stage: stage.into(),
        message,
        creds_rejected: false,
        pin,
        pairing_id,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

// ---------------------------------------------------------------------------
// 本机配对状态（纯读 ini，不联网）
// ---------------------------------------------------------------------------

/// 本机 `Moonlight.ini` 里对某台主机的配对记录，给「设备详情」页决定按钮用。
#[derive(Debug, Clone, Serialize)]
pub struct LocalPairStatus {
    /// 可以认为已配对：本机身份 + 该主机有真证书，两者都满足。
    pub paired: bool,
    /// `[General]` 里有没有本机客户端证书/私钥（没有 = 从未配对过任何主机）。
    pub has_identity: bool,
    /// 这台主机的记录里有没有真证书（空壳证书不算）。
    pub host_cert: bool,
    /// 命中的 ini 路径，`None` = 这台机器上还没有 Moonlight.ini。
    pub ini_path: Option<String>,
}

/// 读本机 `Moonlight.ini` 判断 `raw_host` 是否已配对。纯文件读取，不联网。
///
/// 地址按 IP 部分比对（`ini` 里的 `manualaddress` 就是串流时传的虚拟 IP）；
/// 不探测对端，所以对端单方面抹掉配对时这里仍会报「已配对」，那一层由
/// 串流启动结果（`LaunchReport.reason == "not_paired"`）兜底。
pub fn local_pair_status(exe: &Path, raw_host: &str) -> LocalPairStatus {
    let ip = crate::easy_remote::discovery::split_host(raw_host);
    let state = ini::State::load(exe);
    let has_identity = state.identity.is_some();
    let host_cert = !ip.is_empty() && state.certified_at(&ip).is_some();
    LocalPairStatus {
        paired: has_identity && host_cert,
        has_identity,
        host_cert,
        ini_path: state.path.map(|p| p.display().to_string()),
    }
}

// ---------------------------------------------------------------------------
// HTTP 细节
// ---------------------------------------------------------------------------

/// 配对状态探测结果，给「设备详情」页展示用。
#[derive(Debug, Clone, Serialize)]
pub struct PairStatusReport {
    /// 本机证书是否被对端接受。
    pub paired: bool,
    /// 探测是否得出了**确定**结论。`false` 表示连不上/超时，`paired` 只是猜测
    /// （前端展示成「无法确认」）；`true` 时 paired 就是权威答案。
    pub certain: bool,
    /// 一句话说明（已配对的原因 / 未配对的原因 / 为什么确认不了）。
    pub message: String,
}

/// 探测 `raw_host` 这台设备与本机的配对状态。
///
/// 判据与配对流程的 [`check_already_paired`] 完全同源（[`probe`] 问对端认不认
/// 本机证书），但没有 ini 记录时直接给「未配对」的确定结论 —— 探测是只读的，
/// 不会拉起任何进程。
///
/// **【已废弃，2026-12-24】前端没有任何调用点**（全仓 grep 只有本函数与
/// `main.rs` 的命令注册），设备详情页的配对状态走 `check_local_pair`
/// （只读本机 `Moonlight.ini`，不联网）。保留此命令只为不破坏可能的
/// 外部 invoke 调用；新代码不要往这儿加逻辑。
pub async fn pair_status(app: &tauri::AppHandle, raw_host: &str) -> Result<PairStatusReport, String> {
    let host = crate::easy_remote::discovery::split_host(raw_host);
    if host.is_empty() {
        return Err("主机地址为空".to_string());
    }
    // 端口来源：运行时内存态（调度器每 5s 刷新）；内存里没有 → 现查一次
    // 发现服务兜底。查不到直接报错（见 resolve_peer_state）。
    let http_port = crate::easy_remote::resolve_peer_state(app, &host).await?.port;
    let exe = crate::easy_remote::streaming::resolve_moonlight_path()?;
    let state = ini::State::load(&exe);

    let Some(identity) = state.identity.as_ref() else {
        return Ok(PairStatusReport {
            paired: false,
            certain: true,
            message: "本机还没有 Moonlight 身份（从未配对/串流过）".to_string(),
        });
    };
    if !state.hosts.iter().any(|h| h.has_cert()) {
        return Ok(PairStatusReport {
            paired: false,
            certain: true,
            message: "本机没有任何已配对主机记录".to_string(),
        });
    }

    Ok(match probe::probe(&host, http_port, identity).await {
        probe::Verdict::Paired { .. } => PairStatusReport {
            paired: true,
            certain: true,
            message: "对端已接受本机证书".to_string(),
        },
        probe::Verdict::NotPaired { reason } => PairStatusReport {
            paired: false,
            certain: true,
            message: reason,
        },
        probe::Verdict::Unknown { reason } => PairStatusReport {
            paired: false,
            certain: false,
            message: reason,
        },
    })
}

fn http_client() -> Result<reqwest::Client> {
    // 隧道内的地址绝不能走代理。
    //
    // `dev.bat` 会设 `HTTPS_PROXY=http://127.0.0.1:10080` 给 cargo 拉依赖用，
    // 子进程（也就是本程序）会继承它；reqwest 默认读这些环境变量，于是发往
    // 10.144.x.x 的请求被塞给代理，代理连不到隧道 IP，握手阶段直接 RST
    // （`os error 10054 远程主机强迫关闭了一个现有的连接`）。
    // 显式 `no_proxy()` 关掉这条继承链，隧道流量一律直连。
    let env_proxy = ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"]
        .iter()
        .find(|name| std::env::var_os(name).is_some())
        .copied();
    if let Some(name) = env_proxy {
        log_line(&format!(
            "检测到 {name}，配对请求已强制直连（不走代理）"
        ));
    }

    reqwest::Client::builder()
        // Sunshine 的 HTTPS 用自签证书；Moonlight 靠配对后的证书 pinning 校验，
        // 我们在配对之前没有可校验的对象，只能跳过链验证。
        // 这不降低实际安全性：目标地址是隧道内的虚拟 IP，且只用于提交 PIN。
        .danger_accept_invalid_certs(true)
        .no_proxy()
        .timeout(PROBE_TIMEOUT)
        .build()
        .context("构建 HTTPS 客户端失败")
}

/// 把 401/403 翻译成「密码被改过」，而不是让 reqwest 抛一个裸状态码。
/// Sunshine Web UI 拒绝了凭据（401/403）。
///
/// 单独成类型（而不是普通 `bail!`）是为了让 [`pair_host`] 能把它从一堆错误里
/// 精确认出来，转成 `creds_rejected=true` 的结构化报告 —— 2026-12-18 改版后
/// 401/403 只可能来自对端代理的网络凭据校验（网络名/密钥不匹配），即两台
/// 设备不在同一个网络；前端只弹提示。
#[derive(Debug)]
struct AuthRejected(String);

impl std::fmt::Display for AuthRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AuthRejected {}

fn check_auth(status: reqwest::StatusCode, what: &str) -> Result<()> {
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(AuthRejected(format!(
            "{what} 返回 {status}：对端代理拒绝了网络凭据（两台设备可能不在同一个网络里）"
        ))
        .into());
    }
    Ok(())
}

/// 宽松读响应里的布尔值。
///
/// **Sunshine 的 Web API 有两套序列化**：老接口（`/api/pin`、`/api/qr-pair`
/// 等）用 Boost.PropertyTree 的 `pt::write_json`，而 ptree 的值只有字符串一种
/// 类型 —— `outputTree.put("status", true)` 落到 JSON 里是 `"status": "true"`
/// 而不是布尔 `true`；新接口用 nlohmann::json，才是真布尔。
///
/// 只认 `as_bool()` 会把「成功」判成「失败」：基地版扫码配对曾因此报
/// 「对端生成预置配对 PIN 失败：未知错误」（status 是 `"true"` 字符串、
/// 又没有 `error` 字段，于是错误文案只能填「未知错误」）。
/// 这里两种形态都接受，另外兼容 `1` / `"1"`。
fn json_bool(value: Option<&serde_json::Value>) -> bool {
    match value {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::String(s)) => {
            matches!(s.trim().to_ascii_lowercase().as_str(), "true" | "1")
        }
        Some(serde_json::Value::Number(n)) => n.as_i64().map(|v| v != 0).unwrap_or(false),
        _ => false,
    }
}

/// 宽松读响应里的整数，理由同 [`json_bool`]：ptree 会把 `120` 写成 `"120"`。
fn json_i64(value: Option<&serde_json::Value>) -> Option<i64> {
    match value {
        Some(serde_json::Value::Number(n)) => n.as_i64(),
        Some(serde_json::Value::String(s)) => s.trim().parse().ok(),
        _ => None,
    }
}

/// 把「凭据被拒」从普通错误里拆出来转成结构化报告；其余错误原样上抛。
///
/// 前端看到 `creds_rejected=true` 会弹凭据对话框，用户输入后带凭据重试。
fn auth_report_or_err(started: Instant, e: anyhow::Error) -> Result<PairReport> {
    if e.downcast_ref::<AuthRejected>().is_some() {
        return Ok(PairReport {
            ok: false,
            already_paired: false,
            stage: "auth".into(),
            message: format!("{e:#}"),
            creds_rejected: true,
            pin: String::new(),
            pairing_id: String::new(),
            elapsed_ms: started.elapsed().as_millis() as u64,
        });
    }
    Err(e)
}

async fn fetch_pending(client: &reqwest::Client, base: &str, creds: &Creds) -> Result<Vec<Pending>> {
    let resp = client
        .get(format!("{base}/api/pin"))
        .basic_auth(&creds.username, Some(&creds.password))
        .send()
        .await
        .with_context(|| format!("请求 {base}/api/pin 失败"))?;
    check_auth(resp.status(), "/api/pin")?;
    if !resp.status().is_success() {
        anyhow::bail!("/api/pin 返回 {}", resp.status());
    }
    let body: serde_json::Value = resp.json().await.context("解析 /api/pin 失败")?;
    let arr = body
        .get("pairings")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(arr
        .iter()
        .filter_map(|v| serde_json::from_value::<Pending>(v.clone()).ok())
        .collect())
}

async fn cancel(
    client: &reqwest::Client,
    base: &str,
    creds: &Creds,
    pairing_id: &str,
) -> Result<()> {
    let resp = client
        .delete(format!("{base}/api/pin"))
        .basic_auth(&creds.username, Some(&creds.password))
        .json(&serde_json::json!({ "pairing_id": pairing_id }))
        .send()
        .await?;
    if !resp.status().is_success() {
        anyhow::bail!("DELETE /api/pin 返回 {}", resp.status());
    }
    Ok(())
}

/// 轮询直到出现挂起会话。
///
/// 返回 `Ok(None)` 表示超时（进程可能还活着，交给调用方判断原因）。
async fn wait_for_pending(
    client: &reqwest::Client,
    base: &str,
    creds: &Creds,
    child: &mut tokio::process::Child,
) -> Result<Option<String>> {
    let deadline = Instant::now() + PENDING_TIMEOUT;
    loop {
        let pending = fetch_pending(client, base, creds).await?;
        // `get_pending_pairings` 按 expires_at 升序排，刚建的会话排最后。
        // 不按来源 IP 过滤：跨 NAT/中继时对端看到的地址未必等于本机虚拟 IP，
        // 而此刻正常情况下只会有一条。
        if let Some(item) = pending.last() {
            log_line(&format!(
                "对端出现配对会话：id={} name={} address={}",
                item.id, item.name, item.address
            ));
            return Ok(Some(item.id.clone()));
        }

        if let Ok(Some(status)) = child.try_wait() {
            // 进程已退出却仍无会话：它一定在 stage#1 之前就失败了。
            log_line(&format!("moonlight 提前退出，状态 {status:?}"));
            return Ok(None);
        }
        if Instant::now() >= deadline {
            return Ok(None);
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

/// 提交 PIN。阻塞到握手结束，`true` 表示配对成功。
async fn submit_pin(
    client: &reqwest::Client,
    base: &str,
    creds: &Creds,
    pairing_id: &str,
    pin: &str,
    name: &str,
) -> Result<bool> {
    let resp = client
        .post(format!("{base}/api/pin"))
        .basic_auth(&creds.username, Some(&creds.password))
        .timeout(SUBMIT_TIMEOUT)
        .json(&serde_json::json!({
            "pairing_id": pairing_id,
            "pin": pin,
            "name": name,
        }))
        .send()
        .await
        .with_context(|| "提交 PIN 失败（可能是握手超时）")?;
    check_auth(resp.status(), "POST /api/pin")?;
    if !resp.status().is_success() {
        anyhow::bail!("POST /api/pin 返回 {}", resp.status());
    }
    let body: serde_json::Value = resp.json().await.context("解析 POST /api/pin 结果失败")?;
    Ok(json_bool(body.get("status")))
}

async fn kill_child(child: &mut tokio::process::Child) {
    if let Ok(Some(_)) = child.try_wait() {
        return;
    }
    log_line("强杀 Moonlight 进程（TerminateProcess，未 flush 的缓存会丢）");
    if let Err(e) = child.kill().await {
        log_line(&format!("结束 Moonlight 进程失败（可忽略）: {e}"));
    }
    // 回收僵尸，避免句柄残留。
    let _ = child.wait().await;
}

// ---------------------------------------------------------------------------
// 配对态判定
// ---------------------------------------------------------------------------

/// **每轮都重新定位** ini，不要锁死配对开始时的路径。
///
/// Moonlight 便携模式把 QSettings 写在 `<exe 同级>\Moonlight Game Streaming
/// Project\Moonlight.ini`，但首次运行前这个子目录**不存在**——`write_target`
/// 当时只能给出扁平的 `<exe 同级>\Moonlight.ini`。Moonlight 一跑就会现场
/// 创建子目录，之后正确的路径变成嵌套那个；开始时锁死扁平路径，轮询会
/// 一直读一个永远不会出现的文件（2026-12-02 全新目录首配 unverified 的根因）。
fn current_ini_path(exe: &Path) -> PathBuf {
    ini::locate(exe).unwrap_or_else(|| ini::write_target(exe))
}

/// 删除本机 Moonlight.ini 里指定地址的配对记录（「删除设备」功能的本机清理）。
///
/// `ip` 是被删设备的虚拟 IP（不带端口）。删掉 `[hosts]` 里地址匹配的条目
/// —— 含对端服务端证书 —— 下次连它需要重新配对。
/// 返回删除的条目数：0 表示本来就没有记录（没配过对 / ini 不存在），不算错误。
pub fn forget_host_records(exe: &Path, ip: &str) -> anyhow::Result<usize> {
    let ini_path = current_ini_path(exe);
    ini::remove_host_by_addr(&ini_path, ip)
}

/// 用「拿本机证书敲对端」的方式判断是不是已经配好了。
///
/// 返回 `Some(report)` 表示**确定已配对**，调用方可以直接进桌面；`None` 表示
/// 没配上、或者判断不了，继续走配对流程。
///
/// 三条分支的处理原则是**只有确定已配对才短路**：网络不通、超时这类「判断不了」
/// 一律当作未配对。多跑一次配对的代价只是几秒，而误判成已配对会让用户点一次
/// 失败一次，且自己没有自愈的办法。
///
/// 判定由两半拼成，缺一不可：
///
/// 1. **对端认不认本机证书** —— 由 [`probe`] 直接问，这是唯一可靠的身份判据；
/// 2. **本机 ini 里有没有能用的记录** —— 按服务端 uuid 找（Moonlight 合并主机
///    记录时也是按 uuid 认人的），地址匹配只作兜底。找不到就说明记录被清过，
///    得重新配对把 `srvcert` 写回去，否则串流照样失败。
async fn check_already_paired(
    state: &ini::State,
    host: &str,
    http_port: u16,
    started: Instant,
) -> Option<PairReport> {
    // 没有客户端身份（Moonlight 还没运行过）→ 不可能配过。
    let identity = state.identity.as_ref()?;

    // 从来没和任何主机配上过，就不必探测了：对端离线时探测要白等一个超时。
    if !state.hosts.iter().any(|h| h.has_cert()) {
        return None;
    }

    let (server_uuid, hostname) = match probe::probe(host, http_port, identity).await {
        probe::Verdict::Paired {
            server_uuid,
            hostname,
        } => (server_uuid, hostname),
        probe::Verdict::NotPaired { reason } => {
            log_line(&format!("探测结论：未配对（{reason}）"));
            return None;
        }
        probe::Verdict::Unknown { reason } => {
            log_line(&format!("探测无法下结论（{reason}），按未配对处理"));
            return None;
        }
    };

    let record = state
        .with_uuid(&server_uuid)
        .filter(|h| h.has_cert())
        .or_else(|| {
            state
                .hosts
                .iter()
                .find(|h| h.has_cert() && h.matches_addr(host))
        });
    if record.is_none() {
        log_line(&format!(
            "对端（uuid={server_uuid}）认本机证书，但本机 ini 里没有对应记录，需要重新配对补写 srvcert"
        ));
        return None;
    }

    let label = if hostname.trim().is_empty() {
        host.to_string()
    } else {
        hostname
    };
    Some(PairReport {
        already_paired: true,
        ..PairReport::done(
            started,
            "check",
            true,
            format!("已配对：对端「{label}」接受了本机证书（{host}）"),
        )
    })
}

// ---------------------------------------------------------------------------
// 自研握手接入点（临时开关，验证完删掉开关即可变成默认路径）
// ---------------------------------------------------------------------------

/// 是否走自研握手。
fn use_handshake_mode() -> bool {
    std::env::var("EASY_REMOTE_PAIR_MODE")
        .map(|v| v.eq_ignore_ascii_case("handshake"))
        .unwrap_or(false)
}

/// 用 [`handshake`] 完成配对，并把服务端证书写回 `Moonlight.ini`。
///
/// 与 moonlight 路径的区别：不启动任何子进程，所以没有窗口闪现，也不用轮询
/// 「证书到底落盘没有」—— 写盘是我们自己做的，写完即确定。
async fn pair_direct(
    moonlight_exe: &Path,
    host: &str,
    http_port: u16,
    web_base: &str,
    flavor: flavor::PairFlavor,
    client_name: &str,
    creds: &Creds,
    started: Instant,
) -> Result<PairReport> {
    // 客户端身份：已有就用现有的；全新设备现场生成一份（RSA-2048 自签，口径
    // 与 moonlight-qt 一致）并写回 ini —— 之后 Moonlight 读到的也是这份身份。
    // 不再要求「先启动一次 Moonlight」才能静默配对。
    let identity = identity::ensure(moonlight_exe)
        .with_context(|| "准备本机客户端身份失败")?;
    log_line(&format!(
        "客户端身份：uniqueid={}，cert={} 字节",
        identity.uniqueid,
        identity.cert_pem.len()
    ));

    let outcome =
        handshake::pair(host, http_port, web_base, &identity, client_name, creds, flavor).await?;
    log_line(&format!(
        "自研握手完成：{} ms，服务端 uuid={}",
        outcome.elapsed_ms, outcome.server_uuid
    ));

    // 写入路径要与 Moonlight 读的一致：便携模式 QSettings 固定落在
    // `<exe 同级>\Moonlight Game Streaming Project\Moonlight.ini`。
    // 子目录不存在时现场建出来，不能退回扁平路径（Moonlight 根本不读那里）。
    let ini_path = match ini::locate(moonlight_exe) {
        Some(path) => path,
        None => {
            let dir = moonlight_exe.parent().unwrap_or(Path::new("."));
            let nested = dir.join("Moonlight Game Streaming Project");
            let _ = std::fs::create_dir_all(&nested);
            nested.join("Moonlight.ini")
        }
    };
    ini::upsert_host_cert(
        &ini_path,
        host,
        http_port,
        &outcome.hostname,
        &outcome.server_uuid,
        &outcome.server_cert_pem,
    )?;

    // 落盘之后用同一套判据复核一遍，避免「写了但格式不对」被静默吞掉。
    let after = ini::State::load_at(&ini_path);
    let verified = match after.identity.as_ref() {
        Some(id) => probe::probe(host, http_port, id).await.is_paired(),
        None => false,
    };

    Ok(PairReport {
        ok: verified,
        already_paired: false,
        stage: if verified {
            "handshake"
        } else {
            "handshake-unverified"
        }
        .into(),
        message: if verified {
            format!("配对成功（自研握手）：{client_name} ↔ {host}:{http_port}")
        } else {
            "自研握手已把证书写进 Moonlight.ini，但复核未通过；对端可能没保存，请再试一次"
                .to_string()
        },
        creds_rejected: false,
        pin: outcome.pin,
        pairing_id: String::new(),
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

/// 轮询等待「两端真正可用」，返回是否等到。
///
/// 判据与 [`check_already_paired`] 完全同源，只有一条：
///
/// 1. **对端认本机证书** —— probe 用本机身份对 GameStream HTTPS 做 mTLS 握手，
///    能通说明对端已把这张证书授权（`verify_client_certificate`）；
/// 2. **本机 ini 里有对应的可用记录** —— 按服务端 uuid 找，地址匹配兜底。
///
/// **不要**用「ini 里的证书有没有变化」当判据。`srvcert` 保存的是**被控端**的
/// 服务端证书，重新配对时这张证书本身不变 —— Sunshine 删除配对后本机 ini 还有
/// 残留时，这条记录从一开始就是对的，任何「条数变多 / 长度变长」的增量判据都
/// 等不到，会把一次成功的配对误报成失败（旧实现的 bug，见 2026-12-02 复盘）。
///
/// probe 成功但 ini 里还没有记录时继续等：那是 Moonlight 的异步刷盘
/// （`saveHost()` → 后台线程 → `pairingCompleted`，`computermanager.cpp:621`）。
async fn wait_until_usable(exe: &Path, host: &str, addr_fallback: &str, http_port: u16) -> bool {
    let deadline = Instant::now() + VERIFY_TIMEOUT;
    loop {
        let ini_path = current_ini_path(exe);
        if check_usable_once(&ini_path, host, addr_fallback, http_port).await {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(VERIFY_POLL_INTERVAL).await;
    }
}

/// 轮询体的单次判定：probe 通过 **且** 本机 ini 有对应记录。
///
/// 每一分支都打日志 —— 2026-12-02 的「全新设备首次配对误报」排查时发现，
/// `identity` 缺失的分支是静默跳过的，10 秒窗口里连一行日志都没有，无法区分
/// 「ini 还没落盘」和「根本没有轮询」。盲区一律补齐。
///
/// `host` 是**实际要连的地址**（物理 IP 优先，2026-12-25），`addr_fallback`
/// 是它在 ini 记录里可能出现的另一个形态（虚拟 IP）——ini 里的主机记录是
/// 按当初连接的地址写的，可能只有虚拟 IP。地址兜底匹配两个都认。
async fn check_usable_once(
    ini_path: &Path,
    host: &str,
    addr_fallback: &str,
    http_port: u16,
) -> bool {
    let state = ini::State::load_at(ini_path);
    let Some(identity) = state.identity.as_ref() else {
        log_line("复核等待中：本机 ini 还没有客户端身份（Moonlight 尚未落盘）");
        return false;
    };
    match probe::probe(host, http_port, identity).await {
        probe::Verdict::Paired { server_uuid, .. } => {
            let record = state
                .with_uuid(&server_uuid)
                .filter(|h| h.has_cert())
                .or_else(|| {
                    state.hosts.iter().find(|h| {
                        h.has_cert() && (h.matches_addr(host) || h.matches_addr(addr_fallback))
                    })
                });
            if record.is_some() {
                log_line("复核通过：对端认本机证书，本机 ini 也有对应记录");
                return true;
            }
            log_line(&format!(
                "对端已认可本机证书（server_uuid={server_uuid}），等 Moonlight 把记录刷进 ini；本机 ini 主机记录：{}",
                summarize_hosts(&state)
            ));
            false
        }
        probe::Verdict::NotPaired { reason } => {
            log_line(&format!("复核未通过：未配对（{reason}）"));
            false
        }
        probe::Verdict::Unknown { reason } => {
            log_line(&format!("复核无法下结论（{reason}）"));
            false
        }
    }
}

/// 轮询超时后的救援：优雅关闭 Moonlight，逼 QSettings 把内存里的改动 flush 落盘，
/// 然后给最后一轮复核机会。返回是否 rescue 成功。
///
/// 背景（2026-12-02 全新设备首次配对误报）：Moonlight 配对成功后主机记录先进
/// QSettings 的进程内缓存，落盘时机不受我们控制；而 [`kill_child`] 的
/// `Child::kill()` 是 `TerminateProcess` **强杀** —— 不走 Qt 退出流程，
/// 未 flush 的缓存会直接丢失。强杀前必须先给 Moonlight 一个正常退出的机会。
///
/// 做法：`taskkill /PID <pid>`（不带 `/F`）给主窗口发 `WM_CLOSE` →
/// `CliPair.qml` 的完成对话框关闭 → `Qt.quit()` → 正常退出 →
/// QSettings 析构时强制落盘。之后等它退出（最多 3 秒）再复核一轮。
async fn rescue_flush(
    child: &mut tokio::process::Child,
    exe: &Path,
    host: &str,
    addr_fallback: &str,
    http_port: u16,
) -> bool {
    if matches!(child.try_wait(), Ok(Some(_))) {
        log_line("Moonlight 已自行退出，等它的配置落盘后做最后一轮复核");
    } else if let Some(pid) = child.id() {
        log_line("复核超时，优雅关闭 Moonlight 以触发配置落盘");
        let closed = tokio::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string()])
            .status()
            .await;
        match closed {
            Ok(status) if status.success() => {
                // 给 Qt 的退出/flush 流程 3 秒。
                let deadline = Instant::now() + Duration::from_secs(3);
                loop {
                    if matches!(child.try_wait(), Ok(Some(_))) {
                        break;
                    }
                    if Instant::now() >= deadline {
                        log_line("优雅关闭 3 秒未退出，放弃等待（稍后仍会强杀兜底）");
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
            _ => log_line("taskkill 优雅关闭失败（可能有窗口弹层拒绝），继续直接复核"),
        }
    } else {
        log_line("拿不到 Moonlight 的 PID，跳过优雅关闭，直接复核");
    }

    // 落盘（或尽力了）之后给最后一轮机会：等一小段，让写盘动作完成。
    let deadline = Instant::now() + RESCUE_RECHECK_TIMEOUT;
    loop {
        let ini_path = current_ini_path(exe);
        if check_usable_once(&ini_path, host, addr_fallback, http_port).await {
            log_line("救援成功：Moonlight 退出后配置已落盘，复核通过");
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(VERIFY_POLL_INTERVAL).await;
    }
}

// ---------------------------------------------------------------------------
// 小工具
// ---------------------------------------------------------------------------

/// 把 ini 快照摘要进日志（身份 + 每条主机记录的关键字段）。
///
/// 排查「首配失败」必备：删除 ini / 删除 Sunshine 配对之后，本机到底还剩什么
/// 身份和记录，直接决定第 1 步判定和第 6 步复核走哪个分支。
fn dump_state(when: &str, state: &ini::State) {
    match &state.path {
        Some(p) => log_line(&format!("{when}：ini 路径 {}", p.display())),
        None => log_line(&format!("{when}：ini 不存在（Moonlight 还没运行过）")),
    }
    match &state.identity {
        Some(id) => log_line(&format!(
            "{when}：本机身份 uniqueid={} cert_pem={} 字节",
            id.uniqueid,
            id.cert_pem.len()
        )),
        None => log_line(&format!(
            "{when}：本机无客户端身份（[General] 缺 certificate/key）"
        )),
    }
    if state.hosts.is_empty() {
        log_line(&format!("{when}：[hosts] 无记录"));
    }
    for h in &state.hosts {
        log_line(&format!(
            "{when}：host[{}] name={} uuid={} addrs={:?} srvcert_len={}",
            h.index, h.hostname, h.uuid, h.addrs, h.cert_len
        ));
    }
}

/// 主机记录的单行摘要（复核日志用）。
fn summarize_hosts(state: &ini::State) -> String {
    if state.hosts.is_empty() {
        return "（空）".into();
    }
    state
        .hosts
        .iter()
        .map(|h| {
            format!(
                "[{}]uuid={} addrs={:?} cert_len={}",
                h.index, h.uuid, h.addrs, h.cert_len
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// 4 位数字 PIN。Sunshine 的 `is_valid_pairing_pin` 只接受这个形态。
fn gen_pin() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    // 用纳秒低位而不是随机数：这里不需要密码学强度，Sunshine 的窗口只有 5 分钟
    // 且必须由隧道内对端主动发起。
    format!("{:04}", (nanos / 1000) % 10000)
}

/// 日志走 eprintln，跟 client 其它模块一致（debug 控制台可见）。
///
/// 便携包是 release 构建、没有控制台，eprintln 全部不可见，所以额外落一份
/// 文件：`<exe 同级>\logs\pairing.log`，随安装目录走，不污染用户目录。
/// 写失败（只读目录等）静默跳过，绝不影响配对流程本身。
fn log_line(msg: &str) {
    eprintln!("[pairing] {msg}");
    log_file(msg);
}

/// 追加一条到调试日志文件。
fn log_file(msg: &str) {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    let path = PATH.get_or_init(|| {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|d| d.join("logs")));
        dir.and_then(|dir| {
            std::fs::create_dir_all(&dir).ok()?;
            Some(dir.join("pairing.log"))
        })
    });
    let Some(path) = path else { return };
    let _guard = LOCK.lock();
    use std::io::Write as _;
    let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    else {
        return;
    };
    let _ = writeln!(f, "[{}] {msg}", timestamp());
}

/// 本地时间戳（按 UTC+8 固定偏移，调试日志够用），形如 `2026-12-02 12:30:05.123`。
fn timestamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64 + 8 * 3600;
    let millis = now.subsec_millis();
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    let tod = secs.rem_euclid(86_400);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}.{millis:03}",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

/// 天数 →（年, 月, 日），Howard Hinnant 的 civil_from_days 算法。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// Moonlight 可执行文件定位已上移到 `crate::easy_remote::streaming::resolve_moonlight_path`：
// 唯一来源是「控制端设置」页配置的 data/data.json，旧的候选链全部移除。

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_is_four_digits() {
        for _ in 0..64 {
            let pin = gen_pin();
            assert_eq!(pin.len(), 4, "pin = {pin}");
            assert!(pin.chars().all(|c| c.is_ascii_digit()));
        }
    }
}
