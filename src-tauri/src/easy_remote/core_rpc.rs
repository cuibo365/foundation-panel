//! 直接连 `easytier-core.exe` 的极简 RPC 客户端。
//!
//! 组网本体在 core 里（由 `easy-remote-svc` 托管），本进程只做控制面：
//! 连 `127.0.0.1:16888`（core 的 `--rpc-portal`），发请求、等响应。
//! 没有独立 IPC，也没有本地实例，所以这里只实现「一个请求对一个响应」这一条路径 ——
//! core 那种双向 RPC（还兼任服务端）的机制一律不要。
//!
//! # 线上格式
//!
//! 与 `easytier-core` 的 [`TcpTunnel`] 完全一致，一串帧连着写：
//!
//! ```text
//! [u32 LE 帧长]            // 后面 peer 头 + payload 的总长度
//! [16 字节 peer 头]        // 见下
//! [payload]                // prost 编码的 RpcPacket
//! ```
//!
//! peer 头是 `#[repr(C, packed)]`，字段顺序与字节序固定（全部小端）：
//!
//! ```text
//! from_peer_id: u32 | to_peer_id: u32 | packet_type: u8 | flags: u8
//! forward_counter: u8 | reserved: u8 | len: u32   // len = payload 长度
//! ```
//!
//! `packet_type` 取自 `easytier_core::packet::PacketType`：`RpcReq = 8`、`RpcResp = 9`。
//!
//! # 为什么不用 easytier-core 的 `BidirectRpcManager`
//!
//! 那套东西带 tunnel / packet / peer manager 一整条链路（近三千行 + 加密与 tokio-util
//! 依赖），而客户端只需要跑 RPC。这里把「帧头 + 事务匹配」重写到 300 行以内，
//! 生成好的 client stub（`WebClientServiceClientFactory` 等）照旧复用 —— 我们只要实现
//! `rpc_types::handler::Handler` 这一个 trait，stub 就把请求编好、响应解好交给我们。
//!
//! # peer id
//!
//! 管理面 TCP 上没有组网路由，`from_peer` / `to_peer` 只是回显用的标签：
//! 服务端不按 `to_peer` 过滤（`rpc/server.rs::handle_rpc` 只取 descriptor），
//! 响应会把两者对调回来。所以固定 1/1 即可。

use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context as _, anyhow};
use bytes::Bytes;
use dashmap::DashMap;
use easytier_proto::api::config::{ConfigRpc, ConfigRpcClientFactory};
use easytier_proto::api::instance::{
    PeerManageRpc, PeerManageRpcClientFactory, VpnPortalRpc, VpnPortalRpcClientFactory,
};
use easytier_proto::api::logger::{LoggerRpc, LoggerRpcClientFactory};
use easytier_proto::api::manage::{WebClientService, WebClientServiceClientFactory};
use easytier_proto::common::{
    CompressionAlgoPb, RpcCompressionInfo, RpcDescriptor, RpcPacket, RpcRequest, RpcResponse,
};
use easytier_proto::rpc_types::__rt::RpcClientFactory;
use easytier_proto::rpc_types::controller::{BaseController, Controller as _};
use easytier_proto::rpc_types::descriptor::{MethodDescriptor as _, ServiceDescriptor as _};
use easytier_proto::rpc_types::error::Error as RpcError;
use easytier_proto::rpc_types::handler::Handler;
use prost::Message as _;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{Mutex, oneshot};

/// `PeerManagerHeader` 的固定长度：`u32 + u32 + u8*4 + u32`。
const PEER_HEADER_LEN: usize = 16;
/// `TCPTunnelHeader`：只有一个 u32 帧长。
const FRAME_HEADER_LEN: usize = 4;
/// `PacketType::RpcReq`
const PACKET_TYPE_RPC_REQ: u8 = 8;
/// `PacketType::RpcResp`
const PACKET_TYPE_RPC_RESP: u8 = 9;
/// 见模块注释：管理面不按 peer id 路由，固定值即可。
const LOCAL_PEER_ID: u32 = 1;
const REMOTE_PEER_ID: u32 = 1;
/// 单帧上限。core 那边单次 RPC 不会到这个量级，超过就是流错位了，直接断开重连。
const MAX_FRAME_LEN: usize = 16 * 1024 * 1024;
/// 连接 core 的超时。core 是本机进程，连不上通常是没启动或端口被占。
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
/// 单条响应最多允许的分片数。core 侧 `PacketMerger` 用的也是 32K。
const MAX_PIECE_COUNT: u32 = 32 * 1024;
/// 单条响应拼装过程中的字节上限。core 的 RPC 响应正常只有几十 KB，
/// 超过这个量级说明状态异常，丢掉比把内存撑爆好。
const MAX_PIECE_BYTES: usize = 8 * 1024 * 1024;
/// 半截响应最多保留这么久。剩余分片迟迟不到（丢了 / 调用方已超时）就清掉，
/// 免得这些槽位一直占着内存。
const PIECE_ASSEMBLE_TTL: Duration = Duration::from_secs(5);

/// core 的 RPC 端口。`easy-remote-svc` 用 `--rpc-portal 127.0.0.1:16888` 启动 core，
/// 两端必须一致；改动时同步 `easy-remote-svc/src/easytier.rs`。
///
/// 取 16888 是为了避开本机 easytier（easytier-gui / easytier-cli 默认 15888，
/// 且 easytier 会在 15888~15900 区间自动挑端口，15889 可能被它抢走）。
pub const CORE_RPC_PORT: u16 = 16888;

pub fn core_rpc_addr() -> std::net::SocketAddr {
    // 允许用环境变量覆盖，方便在别的端口上调试自己的 core。
    if let Ok(v) = std::env::var("EASY_REMOTE_CORE_RPC_PORT") {
        if let Ok(port) = v.trim().parse::<u16>() {
            return std::net::SocketAddr::from(([127, 0, 0, 1], port));
        }
    }
    std::net::SocketAddr::from(([127, 0, 0, 1], CORE_RPC_PORT))
}

struct Inflight {
    tx: oneshot::Sender<Vec<u8>>,
}

/// 一条到 core 的长连接。请求按 `transaction_id` 配对，读写各占一半 socket。
pub struct CoreRpc {
    writer: Mutex<OwnedWriteHalf>,
    pending: DashMap<i64, Inflight>,
    next_transaction_id: AtomicI64,
    alive: AtomicBool,
    addr: std::net::SocketAddr,
    /// 建连时刻：断连日志里打「存活多久」，用来区分「刚连上就断」（core 正在重启 /
    /// 端口被别的东西占着）和「跑了几小时才断」（core 崩溃或被看护拉起）。
    connected_at: std::time::Instant,
}

impl CoreRpc {
    /// 建连并起一个读协程。读协程退出（EOF / 帧错）会把 `alive` 置 false，
    /// 下一次 [`shared`] 就会重连，命令行不必自己判断连接状态。
    pub async fn connect(addr: std::net::SocketAddr) -> anyhow::Result<Arc<Self>> {
        let stream = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(addr))
            .await
            .map_err(|_| anyhow!("连接 easytier-core RPC 超时（{addr}），请确认服务已启动"))?
            .with_context(|| format!("连接 easytier-core RPC 失败（{addr}）"))?;
        // RPC 请求很小，攒包只会白等 40ms。
        let _ = stream.set_nodelay(true);

        let (reader, writer) = stream.into_split();
        let rpc = Arc::new(Self {
            writer: Mutex::new(writer),
            pending: DashMap::new(),
            next_transaction_id: AtomicI64::new(1),
            alive: AtomicBool::new(true),
            addr,
            connected_at: std::time::Instant::now(),
        });
        tokio::spawn(read_loop(reader, rpc.clone()));
        Ok(rpc)
    }

    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    pub fn addr(&self) -> std::net::SocketAddr {
        self.addr
    }

    fn handle(self: &Arc<Self>) -> Arc<Self> {
        self.clone()
    }

    /// 发一个请求并等响应，返回的是 `RpcResponse.response`（已解好的业务字节）。
    async fn call_raw(
        &self,
        descriptor: RpcDescriptor,
        request: Vec<u8>,
        timeout: Duration,
    ) -> Result<Bytes, RpcError> {
        let transaction_id = self.next_transaction_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.pending.insert(transaction_id, Inflight { tx });

        let body = RpcRequest {
            request,
            timeout_ms: timeout.as_millis().min(i32::MAX as u128) as i32,
            ..Default::default()
        };
        let packet = RpcPacket {
            from_peer: LOCAL_PEER_ID,
            to_peer: REMOTE_PEER_ID,
            transaction_id,
            descriptor: Some(descriptor),
            body: body.encode_to_vec(),
            is_request: true,
            // 单帧：core 的 PacketMerger 对 total_pieces == 0 也认，但写成 1/0 更贴近
            // 它自己 build_rpc_packet 的产物。
            total_pieces: 1,
            piece_idx: 0,
            trace_id: 0,
            // 声明「不压缩、也不接受压缩」。这样 core 的响应体一定是明文，
            // 客户端就不用为了解压去引入 zstd/lzo。
            compression_info: Some(RpcCompressionInfo {
                algo: CompressionAlgoPb::None as i32,
                accepted_algo: CompressionAlgoPb::None as i32,
            }),
        };

        if let Err(err) = self
            .write_frame(PACKET_TYPE_RPC_REQ, &packet.encode_to_vec())
            .await
        {
            self.pending.remove(&transaction_id);
            return Err(RpcError::TunnelError(err.to_string()));
        }

        let raw = match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(body)) => body,
            // 读协程挂了：整个连接作废，下次重连。
            Ok(Err(_)) => {
                self.alive.store(false, Ordering::Relaxed);
                return Err(RpcError::Shutdown);
            }
            Err(elapsed) => {
                self.pending.remove(&transaction_id);
                return Err(RpcError::Timeout(elapsed));
            }
        };

        let response = RpcResponse::decode(raw.as_slice()).map_err(|_| RpcError::DecodeError)?;
        if let Some(err) = response.error {
            // core 把业务错误塞在 error_kind 这个 oneof 里（error.proto），
            // 具体消息在各变体的 error_message 字段上，Debug 打出来够定位了。
            return Err(RpcError::ExecutionError(anyhow!(
                "core 返回错误: {:?}",
                err.error_kind
            )));
        }
        Ok(Bytes::from(response.response))
    }

    async fn write_frame(&self, packet_type: u8, payload: &[u8]) -> anyhow::Result<()> {
        let body_len = PEER_HEADER_LEN + payload.len();
        if body_len > MAX_FRAME_LEN {
            return Err(anyhow!("RPC 帧过大：{body_len} 字节"));
        }
        let mut buf = Vec::with_capacity(FRAME_HEADER_LEN + body_len);
        buf.extend_from_slice(&(body_len as u32).to_le_bytes());
        buf.extend_from_slice(&LOCAL_PEER_ID.to_le_bytes());
        buf.extend_from_slice(&REMOTE_PEER_ID.to_le_bytes());
        buf.push(packet_type);
        buf.push(0); // flags：不加密、不压缩
        buf.push(0); // forward_counter
        buf.push(0); // reserved
        buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        buf.extend_from_slice(payload);

        let mut writer = self.writer.lock().await;
        writer
            .write_all(&buf)
            .await
            .context("写 core RPC 失败")?;
        writer.flush().await.context("flush core RPC 失败")?;
        Ok(())
    }

    // ----- 各服务的客户端 stub -----
    //
    // 每个 stub 都只是把 `Handler::call` 收到的东西编码成 RpcPacket 发出去，
    // 复用 proto crate 里 rpc-macro 生成的代码，不手写请求/响应结构。

    pub fn web_client(
        self: &Arc<Self>,
    ) -> Box<dyn WebClientService<Controller = BaseController> + Send + Sync + 'static> {
        WebClientServiceClientFactory::<BaseController>::new(HandlerImpl::<
            WebClientServiceClientFactory<BaseController>,
        >::new(self.handle()))
    }

    pub fn logger(
        self: &Arc<Self>,
    ) -> Box<dyn LoggerRpc<Controller = BaseController> + Send + Sync + 'static> {
        LoggerRpcClientFactory::<BaseController>::new(HandlerImpl::<
            LoggerRpcClientFactory<BaseController>,
        >::new(self.handle()))
    }

    pub fn peer_manage(
        self: &Arc<Self>,
    ) -> Box<dyn PeerManageRpc<Controller = BaseController> + Send + Sync + 'static> {
        PeerManageRpcClientFactory::<BaseController>::new(HandlerImpl::<
            PeerManageRpcClientFactory<BaseController>,
        >::new(self.handle()))
    }

    pub fn vpn_portal(
        self: &Arc<Self>,
    ) -> Box<dyn VpnPortalRpc<Controller = BaseController> + Send + Sync + 'static> {
        VpnPortalRpcClientFactory::<BaseController>::new(HandlerImpl::<
            VpnPortalRpcClientFactory<BaseController>,
        >::new(self.handle()))
    }

    pub fn config(
        self: &Arc<Self>,
    ) -> Box<dyn ConfigRpc<Controller = BaseController> + Send + Sync + 'static> {
        ConfigRpcClientFactory::<BaseController>::new(HandlerImpl::<
            ConfigRpcClientFactory<BaseController>,
        >::new(self.handle()))
    }
}

/// 一条正在拼装的分片响应。
struct Assembling {
    /// 这条响应一共几片（来自首片）。
    total: u32,
    /// 按 `piece_idx` 落位；没到的位置是 `None`。
    parts: Vec<Option<Vec<u8>>>,
    /// `parts` 里已落位的数量（重复片不计）。
    filled: u32,
    /// 已收到的字节数，用于卡上限和预分配。
    bytes: usize,
    updated: Instant,
}

/// 读协程：拆帧 → 解 RpcPacket → 按 transaction_id 唤醒等响应的调用方。
///
/// core 的响应体超过单帧预算（`RPC_PACKET_UDP_PAYLOAD_BUDGET`，约 1.3KB）时会被
/// `build_rpc_packet` 切成多个 `RpcPacket`：只有首片带 `descriptor` 和
/// `compression_info`，后续片是纯 body 片段。这里必须按 `transaction_id` 攒齐再交出去，
/// 否则调用方只会拿到第一片，`RpcResponse::decode` 必然报 DecodeError。
async fn read_loop(mut reader: OwnedReadHalf, rpc: Arc<CoreRpc>) {
    // 读协程只有一个，所以用普通 HashMap；跨协程的 pending 才需要 DashMap。
    let mut assembling: HashMap<i64, Assembling> = HashMap::new();

    let reason = loop {
        let mut frame_len = [0u8; FRAME_HEADER_LEN];
        if let Err(err) = reader.read_exact(&mut frame_len).await {
            break format!("读帧头失败：{err}");
        }
        let frame_len = u32::from_le_bytes(frame_len) as usize;
        if frame_len < PEER_HEADER_LEN || frame_len > MAX_FRAME_LEN {
            // 帧长非法说明字节流已经错位，继续读只会越读越乱。
            break format!("帧长非法（{frame_len}），字节流已错位");
        }
        let mut frame = vec![0u8; frame_len];
        if let Err(err) = reader.read_exact(&mut frame).await {
            break format!("读帧体失败：{err}");
        }

        // 跳过 peer 头：本端不校验 from/to，靠 transaction_id 配对。
        let payload = &frame[PEER_HEADER_LEN..];
        let packet = match RpcPacket::decode(payload) {
            Ok(packet) => packet,
            Err(err) => break format!("解 RpcPacket 失败：{err}"),
        };
        if packet.is_request {
            // core 反向发起的请求（例如让 GUI 帮忙做点什么）。新架构里客户端不再
            // 提供服务端能力，直接丢弃：不响应，core 那边会自己超时。
            continue;
        }

        let tid = packet.transaction_id;
        let total = packet.total_pieces;
        let idx = packet.piece_idx;

        // 单帧响应：core 对不超过预算的响应给 total_pieces = 1、piece_idx = 0。
        if total <= 1 {
            if packet
                .compression_info
                .as_ref()
                .is_some_and(|info| info.algo != CompressionAlgoPb::None as i32)
            {
                // 我们声明了不接受压缩，正常不会走到这里。真到了就是协议不一致，
                // 让调用方超时比把压缩字节当业务数据解好。
                continue;
            }
            if let Some((_, inflight)) = rpc.pending.remove(&tid) {
                let _ = inflight.tx.send(packet.body);
            }
            continue;
        }

        // 调用方已经超时/放弃：这条响应没人收，顺手把半截残留也清掉。
        if !rpc.pending.contains_key(&tid) {
            assembling.remove(&tid);
            continue;
        }

        if total > MAX_PIECE_COUNT || idx >= total {
            break format!("分片参数非法（piece_idx={idx}, total_pieces={total}）");
        }

        if idx == 0 {
            if packet
                .compression_info
                .as_ref()
                .is_some_and(|info| info.algo != CompressionAlgoPb::None as i32)
            {
                continue;
            }
            // 首片重开槽位：上一次可能有落单的残片。
            let bytes = packet.body.len();
            let mut parts = vec![None; total as usize];
            parts[0] = Some(packet.body);
            assembling.insert(
                tid,
                Assembling {
                    total,
                    parts,
                    filled: 1,
                    bytes,
                    updated: Instant::now(),
                },
            );
            continue;
        }

        let complete = {
            let Some(buf) = assembling.get_mut(&tid) else {
                // 首片还没到（或已过期），这种分片拼不起来，丢掉。
                continue;
            };
            if buf.total != total {
                eprintln!(
                    "[core-rpc] 分片 total_pieces 不一致（tid={tid}，{} != {total}），丢弃该响应",
                    buf.total
                );
                assembling.remove(&tid);
                continue;
            }
            if buf.parts[idx as usize].is_some() {
                // 重复片，幂等忽略。
                continue;
            }
            if buf.bytes + packet.body.len() > MAX_PIECE_BYTES {
                eprintln!("[core-rpc] 响应拼装超过 {MAX_PIECE_BYTES} 字节仍未完成（tid={tid}），丢弃");
                assembling.remove(&tid);
                continue;
            }
            buf.bytes += packet.body.len();
            buf.parts[idx as usize] = Some(packet.body);
            buf.filled += 1;
            buf.updated = Instant::now();
            buf.filled == buf.total
        };

        if complete {
            if let Some(buf) = assembling.remove(&tid) {
                let mut body = Vec::with_capacity(buf.bytes);
                for part in buf.parts {
                    if let Some(part) = part {
                        body.extend_from_slice(&part);
                    }
                }
                if let Some((_, inflight)) = rpc.pending.remove(&tid) {
                    let _ = inflight.tx.send(body);
                }
            }
        } else {
            // 顺带回收超时残片，避免调用方超时后这些槽位一直占着内存。
            assembling.retain(|_, buf| buf.updated.elapsed() < PIECE_ASSEMBLE_TTL);
        }
    };

    // 打出足够定位的信息：存活时长（刚连上就断 = core 正在重启或端口被别人占）、
    // 在飞请求数（>0 说明这些调用会当场失败，前端看到的就是那一批报错）。
    // 常见成因：core 进程重启（svc 看护拉起 / 手工重跑 start-core.bat）、core 崩溃、
    // 或 16888 上换了一个新进程。断连本身不是错误，下次 [`shared`] 会自动重连。
    eprintln!(
        "[core-rpc] 与 core 的连接断开（{}）：{reason}；连接存活 {} 秒，在飞请求 {} 个",
        rpc.addr(),
        rpc.connected_at.elapsed().as_secs(),
        rpc.pending.len()
    );
    rpc.alive.store(false, Ordering::Relaxed);
    // 连接断了，所有在飞的请求立刻失败，不要让前端干等到超时。
    rpc.pending.clear();
}

/// 把 [`Handler::call`] 的入参编码成 RpcPacket 交给 [`CoreRpc::call_raw`]。
struct HandlerImpl<F: RpcClientFactory> {
    rpc: Arc<CoreRpc>,
    domain: String,
    _factory: PhantomData<F>,
}

impl<F: RpcClientFactory> Clone for HandlerImpl<F> {
    fn clone(&self) -> Self {
        Self {
            rpc: self.rpc.clone(),
            domain: self.domain.clone(),
            _factory: PhantomData,
        }
    }
}

impl<F: RpcClientFactory> HandlerImpl<F> {
    fn new(rpc: Arc<CoreRpc>) -> Self {
        Self {
            rpc,
            // 空 domain = 服务注册时的默认域（core 注册这些服务时用的就是 ""）。
            domain: String::new(),
            _factory: PhantomData,
        }
    }
}

#[async_trait::async_trait]
impl<F> Handler for HandlerImpl<F>
where
    F: RpcClientFactory<Controller = BaseController>,
{
    type Descriptor = F::Descriptor;
    type Controller = BaseController;

    async fn call(
        &self,
        ctrl: Self::Controller,
        method: <Self::Descriptor as easytier_proto::rpc_types::descriptor::ServiceDescriptor>::Method,
        input: Bytes,
    ) -> Result<Bytes, RpcError> {
        let service = <Self::Descriptor as Default>::default();
        let descriptor = RpcDescriptor {
            domain_name: self.domain.clone(),
            // proto_name 是「api.manage.WebClientService」这种带包名的全名，
            // 服务端 `ServiceRegistry` 是按它 + service_name 找服务的，缺一不可。
            proto_name: service.proto_name().to_string(),
            service_name: service.name().to_string(),
            method_index: method.index() as u32,
        };
        let timeout = Duration::from_millis(ctrl.timeout_ms().max(1) as u64);
        self.rpc.call_raw(descriptor, input.to_vec(), timeout).await
    }
}

// ----- 全局连接 -----

static SHARED: once_cell::sync::Lazy<Mutex<Option<Arc<CoreRpc>>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(None));

/// 取一个可用的连接；断了就重连。
///
/// 前端会在多个命令里并发调用，这里用一把异步锁串行化「判断 + 重建」，
/// 避免并发时建出多条连接（core 侧每条连接都会占一个读协程）。
pub async fn shared() -> anyhow::Result<Arc<CoreRpc>> {
    let mut guard = SHARED.lock().await;
    // 之前有连接、且已经死了 → 这次是重连。打一行日志，让「断开」和「重连成功」
    // 在控制台里成对出现：中间的调用失败才有解释（撞在 core 重启的窗口里）。
    let reconnecting = guard.as_ref().is_some_and(|rpc| !rpc.is_alive());
    if let Some(rpc) = guard.as_ref() {
        if rpc.is_alive() {
            return Ok(rpc.clone());
        }
    }
    let addr = core_rpc_addr();
    let rpc = match CoreRpc::connect(addr).await {
        Ok(rpc) => rpc,
        Err(err) => {
            // 失败也要留痕：前端只会看到一个「连接 core 失败」的 toast，
            // 没有这行就分不清是「core 没起来」还是「起来但端口不对」。
            if reconnecting {
                eprintln!("[core-rpc] 重连 core 失败（{addr}）：{err}");
            }
            return Err(err);
        }
    };
    if reconnecting {
        eprintln!("[core-rpc] 已重连 core（{addr}）");
    }
    *guard = Some(rpc.clone());
    Ok(rpc)
}

/// 主动丢弃缓存的连接（退出登录、服务重启后调用）。
pub async fn drop_shared() {
    let mut guard = SHARED.lock().await;
    *guard = None;
}
