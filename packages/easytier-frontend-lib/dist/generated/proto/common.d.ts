import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
import { Error } from './error';
/**
 * @generated from protobuf message common.Flags
 */
export interface Flags {
    /**
     * @generated from protobuf field: string default_protocol = 1
     */
    default_protocol: string;
    /**
     * @generated from protobuf field: string dev_name = 2
     */
    dev_name: string;
    /**
     * @generated from protobuf field: bool enable_encryption = 3
     */
    enable_encryption: boolean;
    /**
     * @generated from protobuf field: bool enable_ipv6 = 4
     */
    enable_ipv6: boolean;
    /**
     * @generated from protobuf field: uint32 mtu = 5
     */
    mtu: number;
    /**
     * @generated from protobuf field: bool latency_first = 6
     */
    latency_first: boolean;
    /**
     * @generated from protobuf field: bool enable_exit_node = 7
     */
    enable_exit_node: boolean;
    /**
     * @generated from protobuf field: bool no_tun = 8
     */
    no_tun: boolean;
    /**
     * @generated from protobuf field: bool use_smoltcp = 9
     */
    use_smoltcp: boolean;
    /**
     * @generated from protobuf field: string relay_network_whitelist = 10
     */
    relay_network_whitelist: string;
    /**
     * @generated from protobuf field: bool disable_p2p = 11
     */
    disable_p2p: boolean;
    /**
     * @generated from protobuf field: bool relay_all_peer_rpc = 12
     */
    relay_all_peer_rpc: boolean;
    /**
     * @generated from protobuf field: bool disable_udp_hole_punching = 13
     */
    disable_udp_hole_punching: boolean;
    /**
     * string ipv6_listener = 14; [deprecated = true]; use -l udp://[::]:12345
     * instead
     *
     * @generated from protobuf field: bool multi_thread = 15
     */
    multi_thread: boolean;
    /**
     * @generated from protobuf field: common.CompressionAlgoPb data_compress_algo = 16
     */
    data_compress_algo: CompressionAlgoPb;
    /**
     * @generated from protobuf field: bool bind_device = 17
     */
    bind_device: boolean;
    /**
     * should we convert all tcp streams into kcp streams
     *
     * @generated from protobuf field: bool enable_kcp_proxy = 18
     */
    enable_kcp_proxy: boolean;
    /**
     * does this peer allow kcp input
     *
     * @generated from protobuf field: bool disable_kcp_input = 19
     */
    disable_kcp_input: boolean;
    /**
     * disable relay local network kcp packets
     *
     * @generated from protobuf field: bool disable_relay_kcp = 20
     */
    disable_relay_kcp: boolean;
    /**
     * @generated from protobuf field: bool proxy_forward_by_system = 21
     */
    proxy_forward_by_system: boolean;
    /**
     * enable magic dns or not
     *
     * @generated from protobuf field: bool accept_dns = 22
     */
    accept_dns: boolean;
    /**
     * enable private mode
     *
     * @generated from protobuf field: bool private_mode = 23
     */
    private_mode: boolean;
    /**
     * should we convert all tcp streams into quic streams
     *
     * @generated from protobuf field: bool enable_quic_proxy = 24
     */
    enable_quic_proxy: boolean;
    /**
     * does this peer allow quic input
     *
     * @generated from protobuf field: bool disable_quic_input = 25
     */
    disable_quic_input: boolean;
    /**
     * disable relay local network quic packets
     *
     * @generated from protobuf field: bool disable_relay_quic = 35
     */
    disable_relay_quic: boolean;
    /**
     * quic listen port
     *
     * @deprecated
     * @generated from protobuf field: uint32 quic_listen_port = 33 [deprecated = true]
     */
    quic_listen_port: number;
    /**
     * a global relay limit, only work for foreign network
     *
     * @generated from protobuf field: uint64 foreign_relay_bps_limit = 26
     */
    foreign_relay_bps_limit: bigint;
    /**
     * @generated from protobuf field: uint32 multi_thread_count = 27
     */
    multi_thread_count: number;
    /**
     * enable relay foreign network kcp packets
     *
     * @generated from protobuf field: bool enable_relay_foreign_network_kcp = 28
     */
    enable_relay_foreign_network_kcp: boolean;
    /**
     * enable relay foreign network quic packets
     *
     * @generated from protobuf field: bool enable_relay_foreign_network_quic = 36
     */
    enable_relay_foreign_network_quic: boolean;
    /**
     * encryption algorithm to use, empty string means default (aes-gcm)
     *
     * @generated from protobuf field: string encryption_algorithm = 29
     */
    encryption_algorithm: string;
    /**
     * disable symmetric nat hole punching, treat symmetric as cone when enabled
     *
     * @generated from protobuf field: bool disable_sym_hole_punching = 30
     */
    disable_sym_hole_punching: boolean;
    /**
     * tld dns zone for magic dns
     *
     * @deprecated
     * @generated from protobuf field: string tld_dns_zone = 31 [deprecated = true]
     */
    tld_dns_zone: string;
    /**
     * @generated from protobuf field: bool p2p_only = 32
     */
    p2p_only: boolean;
    /**
     * @generated from protobuf field: bool disable_tcp_hole_punching = 34
     */
    disable_tcp_hole_punching: boolean;
    /**
     * @generated from protobuf field: bool lazy_p2p = 37
     */
    lazy_p2p: boolean;
    /**
     * @generated from protobuf field: bool need_p2p = 38
     */
    need_p2p: boolean;
    /**
     * @generated from protobuf field: uint64 instance_recv_bps_limit = 39
     */
    instance_recv_bps_limit: bigint;
    /**
     * @generated from protobuf field: bool disable_upnp = 40
     */
    disable_upnp: boolean;
    /**
     * @generated from protobuf field: bool disable_relay_data = 41
     */
    disable_relay_data: boolean;
    /**
     * @generated from protobuf field: bool enable_udp_broadcast_relay = 42
     */
    enable_udp_broadcast_relay: boolean;
    /**
     * Linux-only: SO_MARK (fwmark) value applied to every outbound underlay
     * socket (TCP/UDP/QUIC/WS/WG connectors and listeners). Unset = leave
     * SO_MARK untouched (kernel default 0). Any set value (including 0) is
     * applied via setsockopt. Requires CAP_NET_ADMIN; silently ignored on
     * non-Linux platforms.
     *
     * @generated from protobuf field: optional uint32 socket_mark = 43
     */
    socket_mark?: number;
    /**
     * Prefer direct credential peers that already relay to a destination over
     * advertising another direct edge to the same destination.
     *
     * @generated from protobuf field: bool prefer_peer_relay = 44
     */
    prefer_peer_relay: boolean;
    /**
     * @generated from protobuf field: bool enable_udp_fec = 45
     */
    enable_udp_fec: boolean;
    /**
     * @generated from protobuf field: bool enable_udp_fec_kcp = 46
     */
    enable_udp_fec_kcp: boolean;
    /**
     * @generated from protobuf field: bool enable_udp_fec_quic = 47
     */
    enable_udp_fec_quic: boolean;
}
/**
 * @generated from protobuf message common.RpcDescriptor
 */
export interface RpcDescriptor {
    /**
     * allow same service registered multiple times in different domain
     *
     * @generated from protobuf field: string domain_name = 1
     */
    domain_name: string;
    /**
     * @generated from protobuf field: string proto_name = 2
     */
    proto_name: string;
    /**
     * @generated from protobuf field: string service_name = 3
     */
    service_name: string;
    /**
     * @generated from protobuf field: uint32 method_index = 4
     */
    method_index: number;
}
/**
 * @generated from protobuf message common.RpcRequest
 */
export interface RpcRequest {
    /**
     * @deprecated
     * @generated from protobuf field: common.RpcDescriptor descriptor = 1 [deprecated = true]
     */
    descriptor?: RpcDescriptor;
    /**
     * @generated from protobuf field: bytes request = 2
     */
    request: Uint8Array;
    /**
     * @generated from protobuf field: int32 timeout_ms = 3
     */
    timeout_ms: number;
}
/**
 * One transport-neutral RPC invocation submitted through a direct ABI.
 *
 * full_method_name uses the protobuf reflection form:
 * "<package>.<service>.<method>" or "<service>.<method>" for an empty package.
 *
 * @generated from protobuf message common.DirectRpcRequest
 */
export interface DirectRpcRequest {
    /**
     * @generated from protobuf field: string full_method_name = 1
     */
    full_method_name: string;
    /**
     * @generated from protobuf field: bytes request = 2
     */
    request: Uint8Array;
    /**
     * @generated from protobuf field: optional uint64 timeout_ms = 3
     */
    timeout_ms?: bigint;
}
/**
 * One process-level management call delegated by the WASI WebClient to its host.
 *
 * @generated from protobuf message common.HostManagementRequest
 */
export interface HostManagementRequest {
    /**
     * @generated from protobuf field: common.DirectRpcRequest rpc = 1
     */
    rpc?: DirectRpcRequest;
    /**
     * @generated from protobuf field: optional string prepared_config = 2
     */
    prepared_config?: string;
    /**
     * Runtime identity paired with prepared_config without rewriting rpc.request.
     *
     * @generated from protobuf field: common.UUID prepared_instance_id = 3
     */
    prepared_instance_id?: UUID;
}
/**
 * @generated from protobuf message common.RpcResponse
 */
export interface RpcResponse {
    /**
     * @generated from protobuf field: bytes response = 1
     */
    response: Uint8Array;
    /**
     * @generated from protobuf field: error.Error error = 2
     */
    error?: Error;
    /**
     * @generated from protobuf field: uint64 runtime_us = 3
     */
    runtime_us: bigint;
}
/**
 * @generated from protobuf message common.RpcCompressionInfo
 */
export interface RpcCompressionInfo {
    /**
     * use this to compress the content
     *
     * @generated from protobuf field: common.CompressionAlgoPb algo = 1
     */
    algo: CompressionAlgoPb;
    /**
     * tell the peer which compression algo is used to compress the next
     * response/request
     *
     * @generated from protobuf field: common.CompressionAlgoPb accepted_algo = 2
     */
    accepted_algo: CompressionAlgoPb;
}
/**
 * @generated from protobuf message common.RpcPacket
 */
export interface RpcPacket {
    /**
     * @generated from protobuf field: uint32 from_peer = 1
     */
    from_peer: number;
    /**
     * @generated from protobuf field: uint32 to_peer = 2
     */
    to_peer: number;
    /**
     * @generated from protobuf field: int64 transaction_id = 3
     */
    transaction_id: bigint;
    /**
     * @generated from protobuf field: common.RpcDescriptor descriptor = 4
     */
    descriptor?: RpcDescriptor;
    /**
     * @generated from protobuf field: bytes body = 5
     */
    body: Uint8Array;
    /**
     * @generated from protobuf field: bool is_request = 6
     */
    is_request: boolean;
    /**
     * @generated from protobuf field: uint32 total_pieces = 7
     */
    total_pieces: number;
    /**
     * @generated from protobuf field: uint32 piece_idx = 8
     */
    piece_idx: number;
    /**
     * @generated from protobuf field: int32 trace_id = 9
     */
    trace_id: number;
    /**
     * @generated from protobuf field: common.RpcCompressionInfo compression_info = 10
     */
    compression_info?: RpcCompressionInfo;
}
/**
 * @generated from protobuf message common.Void
 */
export interface Void {
}
/**
 * @generated from protobuf message common.UUID
 */
export interface UUID {
    /**
     * @generated from protobuf field: uint32 part1 = 1
     */
    part1: number;
    /**
     * @generated from protobuf field: uint32 part2 = 2
     */
    part2: number;
    /**
     * @generated from protobuf field: uint32 part3 = 3
     */
    part3: number;
    /**
     * @generated from protobuf field: uint32 part4 = 4
     */
    part4: number;
}
/**
 * @generated from protobuf message common.Ipv4Addr
 */
export interface Ipv4Addr {
    /**
     * @generated from protobuf field: uint32 addr = 1
     */
    addr: number;
}
/**
 * @generated from protobuf message common.Ipv6Addr
 */
export interface Ipv6Addr {
    /**
     * @generated from protobuf field: uint32 part1 = 1
     */
    part1: number;
    /**
     * @generated from protobuf field: uint32 part2 = 2
     */
    part2: number;
    /**
     * @generated from protobuf field: uint32 part3 = 3
     */
    part3: number;
    /**
     * @generated from protobuf field: uint32 part4 = 4
     */
    part4: number;
}
/**
 * @generated from protobuf message common.IpAddr
 */
export interface IpAddr {
    /**
     * @generated from protobuf oneof: ip
     */
    ip: {
        oneofKind: "ipv4";
        /**
         * @generated from protobuf field: common.Ipv4Addr ipv4 = 1
         */
        ipv4: Ipv4Addr;
    } | {
        oneofKind: "ipv6";
        /**
         * @generated from protobuf field: common.Ipv6Addr ipv6 = 2
         */
        ipv6: Ipv6Addr;
    } | {
        oneofKind: undefined;
    };
}
/**
 * @generated from protobuf message common.Ipv4Inet
 */
export interface Ipv4Inet {
    /**
     * @generated from protobuf field: common.Ipv4Addr address = 1
     */
    address?: Ipv4Addr;
    /**
     * @generated from protobuf field: uint32 network_length = 2
     */
    network_length: number;
}
/**
 * @generated from protobuf message common.Ipv6Inet
 */
export interface Ipv6Inet {
    /**
     * @generated from protobuf field: common.Ipv6Addr address = 1
     */
    address?: Ipv6Addr;
    /**
     * @generated from protobuf field: uint32 network_length = 2
     */
    network_length: number;
}
/**
 * @generated from protobuf message common.IpInet
 */
export interface IpInet {
    /**
     * @generated from protobuf oneof: ip
     */
    ip: {
        oneofKind: "ipv4";
        /**
         * @generated from protobuf field: common.Ipv4Inet ipv4 = 1
         */
        ipv4: Ipv4Inet;
    } | {
        oneofKind: "ipv6";
        /**
         * @generated from protobuf field: common.Ipv6Inet ipv6 = 2
         */
        ipv6: Ipv6Inet;
    } | {
        oneofKind: undefined;
    };
}
/**
 * @generated from protobuf message common.Url
 */
export interface Url {
    /**
     * @generated from protobuf field: string url = 1
     */
    url: string;
}
/**
 * @generated from protobuf message common.SocketAddr
 */
export interface SocketAddr {
    /**
     * @generated from protobuf oneof: ip
     */
    ip: {
        oneofKind: "ipv4";
        /**
         * @generated from protobuf field: common.Ipv4Addr ipv4 = 1
         */
        ipv4: Ipv4Addr;
    } | {
        oneofKind: "ipv6";
        /**
         * @generated from protobuf field: common.Ipv6Addr ipv6 = 2
         */
        ipv6: Ipv6Addr;
    } | {
        oneofKind: undefined;
    };
    /**
     * @generated from protobuf field: uint32 port = 3
     */
    port: number;
}
/**
 * @generated from protobuf message common.TunnelInfo
 */
export interface TunnelInfo {
    /**
     * @generated from protobuf field: string tunnel_type = 1
     */
    tunnel_type: string;
    /**
     * @generated from protobuf field: common.Url local_addr = 2
     */
    local_addr?: Url;
    /**
     * @generated from protobuf field: common.Url remote_addr = 3
     */
    remote_addr?: Url;
    /**
     * @generated from protobuf field: common.Url resolved_remote_addr = 4
     */
    resolved_remote_addr?: Url;
}
/**
 * @generated from protobuf message common.StunInfo
 */
export interface StunInfo {
    /**
     * @generated from protobuf field: common.NatType udp_nat_type = 1
     */
    udp_nat_type: NatType;
    /**
     * @generated from protobuf field: common.NatType tcp_nat_type = 2
     */
    tcp_nat_type: NatType;
    /**
     * @generated from protobuf field: int64 last_update_time = 3
     */
    last_update_time: bigint;
    /**
     * @generated from protobuf field: repeated string public_ip = 4
     */
    public_ip: string[];
    /**
     * @generated from protobuf field: uint32 min_port = 5
     */
    min_port: number;
    /**
     * @generated from protobuf field: uint32 max_port = 6
     */
    max_port: number;
}
/**
 * @generated from protobuf message common.PeerFeatureFlag
 */
export interface PeerFeatureFlag {
    /**
     * @generated from protobuf field: bool is_public_server = 1
     */
    is_public_server: boolean;
    /**
     * @generated from protobuf field: bool avoid_relay_data = 2
     */
    avoid_relay_data: boolean;
    /**
     * @generated from protobuf field: bool kcp_input = 3
     */
    kcp_input: boolean;
    /**
     * @generated from protobuf field: bool no_relay_kcp = 4
     */
    no_relay_kcp: boolean;
    /**
     * @generated from protobuf field: bool support_conn_list_sync = 5
     */
    support_conn_list_sync: boolean;
    /**
     * @generated from protobuf field: bool quic_input = 6
     */
    quic_input: boolean;
    /**
     * @generated from protobuf field: bool no_relay_quic = 7
     */
    no_relay_quic: boolean;
    /**
     * @generated from protobuf field: bool is_credential_peer = 8
     */
    is_credential_peer: boolean;
    /**
     * @generated from protobuf field: bool need_p2p = 9
     */
    need_p2p: boolean;
    /**
     * @generated from protobuf field: bool disable_p2p = 10
     */
    disable_p2p: boolean;
    /**
     * @generated from protobuf field: bool ipv6_public_addr_provider = 11
     */
    ipv6_public_addr_provider: boolean;
}
/**
 * @generated from protobuf message common.PortForwardConfigPb
 */
export interface PortForwardConfigPb {
    /**
     * @generated from protobuf field: common.SocketAddr bind_addr = 1
     */
    bind_addr?: SocketAddr;
    /**
     * @generated from protobuf field: common.SocketAddr dst_addr = 2
     */
    dst_addr?: SocketAddr;
    /**
     * @generated from protobuf field: common.SocketType socket_type = 3
     */
    socket_type: SocketType;
}
/**
 * @generated from protobuf message common.ProxyDstInfo
 */
export interface ProxyDstInfo {
    /**
     * @generated from protobuf field: common.SocketAddr dst_addr = 1
     */
    dst_addr?: SocketAddr;
}
/**
 * @generated from protobuf message common.SecureModeConfig
 */
export interface SecureModeConfig {
    /**
     * @generated from protobuf field: bool enabled = 1
     */
    enabled: boolean;
    /**
     * base64(X25519 private key), used by shared node to present a stable identity
     *
     * @generated from protobuf field: optional string local_private_key = 2
     */
    local_private_key?: string;
    /**
     * base64(X25519 public key), required if local_private_key is set
     *
     * @generated from protobuf field: optional string local_public_key = 3
     */
    local_public_key?: string;
}
/**
 * Collection wrappers preserve omitted versus explicitly empty input.
 * The items field number and wire type are part of the configuration contract.
 *
 * @generated from protobuf message common.RepeatedString
 */
export interface RepeatedString {
    /**
     * @generated from protobuf field: repeated string items = 1
     */
    items: string[];
}
/**
 * @generated from protobuf enum common.CompressionAlgoPb
 */
export declare enum CompressionAlgoPb {
    /**
     * @generated from protobuf enum value: Invalid = 0;
     */
    Invalid = 0,
    /**
     * @generated from protobuf enum value: None = 1;
     */
    None = 1,
    /**
     * @generated from protobuf enum value: Zstd = 2;
     */
    Zstd = 2,
    /**
     * @generated from protobuf enum value: Lzo = 3;
     */
    Lzo = 3
}
/**
 * @generated from protobuf enum common.NatType
 */
export declare enum NatType {
    /**
     * has NAT; but own a single public IP, port is not changed
     *
     * @generated from protobuf enum value: Unknown = 0;
     */
    Unknown = 0,
    /**
     * @generated from protobuf enum value: OpenInternet = 1;
     */
    OpenInternet = 1,
    /**
     * @generated from protobuf enum value: NoPAT = 2;
     */
    NoPAT = 2,
    /**
     * @generated from protobuf enum value: FullCone = 3;
     */
    FullCone = 3,
    /**
     * @generated from protobuf enum value: Restricted = 4;
     */
    Restricted = 4,
    /**
     * @generated from protobuf enum value: PortRestricted = 5;
     */
    PortRestricted = 5,
    /**
     * @generated from protobuf enum value: Symmetric = 6;
     */
    Symmetric = 6,
    /**
     * @generated from protobuf enum value: SymUdpFirewall = 7;
     */
    SymUdpFirewall = 7,
    /**
     * @generated from protobuf enum value: SymmetricEasyInc = 8;
     */
    SymmetricEasyInc = 8,
    /**
     * @generated from protobuf enum value: SymmetricEasyDec = 9;
     */
    SymmetricEasyDec = 9
}
/**
 * @generated from protobuf enum common.SocketType
 */
export declare enum SocketType {
    /**
     * @generated from protobuf enum value: TCP = 0;
     */
    TCP = 0,
    /**
     * @generated from protobuf enum value: UDP = 1;
     */
    UDP = 1
}
declare class Flags$Type extends MessageType<Flags> {
    constructor();
    create(value?: PartialMessage<Flags>): Flags;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Flags): Flags;
    internalBinaryWrite(message: Flags, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Flags
 */
export declare const Flags: Flags$Type;
declare class RpcDescriptor$Type extends MessageType<RpcDescriptor> {
    constructor();
    create(value?: PartialMessage<RpcDescriptor>): RpcDescriptor;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RpcDescriptor): RpcDescriptor;
    internalBinaryWrite(message: RpcDescriptor, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.RpcDescriptor
 */
export declare const RpcDescriptor: RpcDescriptor$Type;
declare class RpcRequest$Type extends MessageType<RpcRequest> {
    constructor();
    create(value?: PartialMessage<RpcRequest>): RpcRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RpcRequest): RpcRequest;
    internalBinaryWrite(message: RpcRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.RpcRequest
 */
export declare const RpcRequest: RpcRequest$Type;
declare class DirectRpcRequest$Type extends MessageType<DirectRpcRequest> {
    constructor();
    create(value?: PartialMessage<DirectRpcRequest>): DirectRpcRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DirectRpcRequest): DirectRpcRequest;
    internalBinaryWrite(message: DirectRpcRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.DirectRpcRequest
 */
export declare const DirectRpcRequest: DirectRpcRequest$Type;
declare class HostManagementRequest$Type extends MessageType<HostManagementRequest> {
    constructor();
    create(value?: PartialMessage<HostManagementRequest>): HostManagementRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: HostManagementRequest): HostManagementRequest;
    internalBinaryWrite(message: HostManagementRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.HostManagementRequest
 */
export declare const HostManagementRequest: HostManagementRequest$Type;
declare class RpcResponse$Type extends MessageType<RpcResponse> {
    constructor();
    create(value?: PartialMessage<RpcResponse>): RpcResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RpcResponse): RpcResponse;
    internalBinaryWrite(message: RpcResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.RpcResponse
 */
export declare const RpcResponse: RpcResponse$Type;
declare class RpcCompressionInfo$Type extends MessageType<RpcCompressionInfo> {
    constructor();
    create(value?: PartialMessage<RpcCompressionInfo>): RpcCompressionInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RpcCompressionInfo): RpcCompressionInfo;
    internalBinaryWrite(message: RpcCompressionInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.RpcCompressionInfo
 */
export declare const RpcCompressionInfo: RpcCompressionInfo$Type;
declare class RpcPacket$Type extends MessageType<RpcPacket> {
    constructor();
    create(value?: PartialMessage<RpcPacket>): RpcPacket;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RpcPacket): RpcPacket;
    internalBinaryWrite(message: RpcPacket, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.RpcPacket
 */
export declare const RpcPacket: RpcPacket$Type;
declare class Void$Type extends MessageType<Void> {
    constructor();
    create(value?: PartialMessage<Void>): Void;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Void): Void;
    internalBinaryWrite(message: Void, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Void
 */
export declare const Void: Void$Type;
declare class UUID$Type extends MessageType<UUID> {
    constructor();
    create(value?: PartialMessage<UUID>): UUID;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: UUID): UUID;
    internalBinaryWrite(message: UUID, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.UUID
 */
export declare const UUID: UUID$Type;
declare class Ipv4Addr$Type extends MessageType<Ipv4Addr> {
    constructor();
    create(value?: PartialMessage<Ipv4Addr>): Ipv4Addr;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Ipv4Addr): Ipv4Addr;
    internalBinaryWrite(message: Ipv4Addr, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Ipv4Addr
 */
export declare const Ipv4Addr: Ipv4Addr$Type;
declare class Ipv6Addr$Type extends MessageType<Ipv6Addr> {
    constructor();
    create(value?: PartialMessage<Ipv6Addr>): Ipv6Addr;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Ipv6Addr): Ipv6Addr;
    internalBinaryWrite(message: Ipv6Addr, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Ipv6Addr
 */
export declare const Ipv6Addr: Ipv6Addr$Type;
declare class IpAddr$Type extends MessageType<IpAddr> {
    constructor();
    create(value?: PartialMessage<IpAddr>): IpAddr;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: IpAddr): IpAddr;
    internalBinaryWrite(message: IpAddr, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.IpAddr
 */
export declare const IpAddr: IpAddr$Type;
declare class Ipv4Inet$Type extends MessageType<Ipv4Inet> {
    constructor();
    create(value?: PartialMessage<Ipv4Inet>): Ipv4Inet;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Ipv4Inet): Ipv4Inet;
    internalBinaryWrite(message: Ipv4Inet, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Ipv4Inet
 */
export declare const Ipv4Inet: Ipv4Inet$Type;
declare class Ipv6Inet$Type extends MessageType<Ipv6Inet> {
    constructor();
    create(value?: PartialMessage<Ipv6Inet>): Ipv6Inet;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Ipv6Inet): Ipv6Inet;
    internalBinaryWrite(message: Ipv6Inet, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Ipv6Inet
 */
export declare const Ipv6Inet: Ipv6Inet$Type;
declare class IpInet$Type extends MessageType<IpInet> {
    constructor();
    create(value?: PartialMessage<IpInet>): IpInet;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: IpInet): IpInet;
    internalBinaryWrite(message: IpInet, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.IpInet
 */
export declare const IpInet: IpInet$Type;
declare class Url$Type extends MessageType<Url> {
    constructor();
    create(value?: PartialMessage<Url>): Url;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Url): Url;
    internalBinaryWrite(message: Url, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.Url
 */
export declare const Url: Url$Type;
declare class SocketAddr$Type extends MessageType<SocketAddr> {
    constructor();
    create(value?: PartialMessage<SocketAddr>): SocketAddr;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SocketAddr): SocketAddr;
    internalBinaryWrite(message: SocketAddr, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.SocketAddr
 */
export declare const SocketAddr: SocketAddr$Type;
declare class TunnelInfo$Type extends MessageType<TunnelInfo> {
    constructor();
    create(value?: PartialMessage<TunnelInfo>): TunnelInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TunnelInfo): TunnelInfo;
    internalBinaryWrite(message: TunnelInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.TunnelInfo
 */
export declare const TunnelInfo: TunnelInfo$Type;
declare class StunInfo$Type extends MessageType<StunInfo> {
    constructor();
    create(value?: PartialMessage<StunInfo>): StunInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: StunInfo): StunInfo;
    internalBinaryWrite(message: StunInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.StunInfo
 */
export declare const StunInfo: StunInfo$Type;
declare class PeerFeatureFlag$Type extends MessageType<PeerFeatureFlag> {
    constructor();
    create(value?: PartialMessage<PeerFeatureFlag>): PeerFeatureFlag;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerFeatureFlag): PeerFeatureFlag;
    internalBinaryWrite(message: PeerFeatureFlag, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.PeerFeatureFlag
 */
export declare const PeerFeatureFlag: PeerFeatureFlag$Type;
declare class PortForwardConfigPb$Type extends MessageType<PortForwardConfigPb> {
    constructor();
    create(value?: PartialMessage<PortForwardConfigPb>): PortForwardConfigPb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PortForwardConfigPb): PortForwardConfigPb;
    internalBinaryWrite(message: PortForwardConfigPb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.PortForwardConfigPb
 */
export declare const PortForwardConfigPb: PortForwardConfigPb$Type;
declare class ProxyDstInfo$Type extends MessageType<ProxyDstInfo> {
    constructor();
    create(value?: PartialMessage<ProxyDstInfo>): ProxyDstInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ProxyDstInfo): ProxyDstInfo;
    internalBinaryWrite(message: ProxyDstInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.ProxyDstInfo
 */
export declare const ProxyDstInfo: ProxyDstInfo$Type;
declare class SecureModeConfig$Type extends MessageType<SecureModeConfig> {
    constructor();
    create(value?: PartialMessage<SecureModeConfig>): SecureModeConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SecureModeConfig): SecureModeConfig;
    internalBinaryWrite(message: SecureModeConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.SecureModeConfig
 */
export declare const SecureModeConfig: SecureModeConfig$Type;
declare class RepeatedString$Type extends MessageType<RepeatedString> {
    constructor();
    create(value?: PartialMessage<RepeatedString>): RepeatedString;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RepeatedString): RepeatedString;
    internalBinaryWrite(message: RepeatedString, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message common.RepeatedString
 */
export declare const RepeatedString: RepeatedString$Type;
export {};
