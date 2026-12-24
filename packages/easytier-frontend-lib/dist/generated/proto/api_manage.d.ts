import { ServiceType } from '@protobuf-ts/runtime-rpc';
import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
import { UUID, Ipv6Inet, Url, StunInfo, Ipv4Inet, SecureModeConfig, CompressionAlgoPb } from './common';
import { RouteForeignNetworkSummary, GetIpListResponse } from './peer_rpc';
import { PeerRoutePair, PeerInfo, Route } from './api_instance';
import { DnsConfigRaw } from './core_config';
import { Acl } from './acl';
/**
 * @generated from protobuf message api.manage.NetworkConfig
 */
export interface NetworkConfig {
    /**
     * @generated from protobuf field: optional string instance_id = 1
     */
    instance_id?: string;
    /**
     * @generated from protobuf field: optional bool dhcp = 2
     */
    dhcp?: boolean;
    /**
     * @generated from protobuf field: optional string virtual_ipv4 = 3
     */
    virtual_ipv4?: string;
    /**
     * @generated from protobuf field: optional int32 network_length = 4
     */
    network_length?: number;
    /**
     * @generated from protobuf field: optional string hostname = 5
     */
    hostname?: string;
    /**
     * @generated from protobuf field: optional string network_name = 6
     */
    network_name?: string;
    /**
     * @generated from protobuf field: optional string network_secret = 7
     */
    network_secret?: string;
    /**
     * @generated from protobuf field: optional api.manage.NetworkingMethod networking_method = 8
     */
    networking_method?: NetworkingMethod;
    /**
     * @generated from protobuf field: optional string public_server_url = 9
     */
    public_server_url?: string;
    /**
     * @generated from protobuf field: repeated string peer_urls = 10
     */
    peer_urls: string[];
    /**
     * @generated from protobuf field: repeated string proxy_cidrs = 11
     */
    proxy_cidrs: string[];
    /**
     * @deprecated
     * @generated from protobuf field: optional bool enable_vpn_portal = 12 [deprecated = true]
     */
    enable_vpn_portal?: boolean;
    /**
     * @deprecated
     * @generated from protobuf field: optional int32 vpn_portal_listen_port = 13 [deprecated = true]
     */
    vpn_portal_listen_port?: number;
    /**
     * @deprecated
     * @generated from protobuf field: optional string vpn_portal_client_network_addr = 14 [deprecated = true]
     */
    vpn_portal_client_network_addr?: string;
    /**
     * @deprecated
     * @generated from protobuf field: optional int32 vpn_portal_client_network_len = 15 [deprecated = true]
     */
    vpn_portal_client_network_len?: number;
    /**
     * @generated from protobuf field: optional bool advanced_settings = 16
     */
    advanced_settings?: boolean;
    /**
     * @generated from protobuf field: repeated string listener_urls = 17
     */
    listener_urls: string[];
    /**
     * optional int32 rpc_port = 18;
     *
     * @generated from protobuf field: optional bool latency_first = 19
     */
    latency_first?: boolean;
    /**
     * @generated from protobuf field: optional string dev_name = 20
     */
    dev_name?: string;
    /**
     * @generated from protobuf field: optional bool use_smoltcp = 21
     */
    use_smoltcp?: boolean;
    /**
     * @generated from protobuf field: optional bool disable_ipv6 = 47
     */
    disable_ipv6?: boolean;
    /**
     * @deprecated
     * @generated from protobuf field: optional string tld_dns_zone = 73 [deprecated = true]
     */
    tld_dns_zone?: string;
    /**
     * @generated from protobuf field: optional bool enable_kcp_proxy = 22
     */
    enable_kcp_proxy?: boolean;
    /**
     * @generated from protobuf field: optional bool disable_kcp_input = 23
     */
    disable_kcp_input?: boolean;
    /**
     * @generated from protobuf field: optional bool disable_p2p = 24
     */
    disable_p2p?: boolean;
    /**
     * @generated from protobuf field: optional bool bind_device = 25
     */
    bind_device?: boolean;
    /**
     * @generated from protobuf field: optional bool no_tun = 26
     */
    no_tun?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_exit_node = 27
     */
    enable_exit_node?: boolean;
    /**
     * @generated from protobuf field: optional bool relay_all_peer_rpc = 28
     */
    relay_all_peer_rpc?: boolean;
    /**
     * @generated from protobuf field: optional bool multi_thread = 29
     */
    multi_thread?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_relay_network_whitelist = 30
     */
    enable_relay_network_whitelist?: boolean;
    /**
     * @generated from protobuf field: repeated string relay_network_whitelist = 31
     */
    relay_network_whitelist: string[];
    /**
     * @generated from protobuf field: optional bool enable_manual_routes = 32
     */
    enable_manual_routes?: boolean;
    /**
     * @generated from protobuf field: repeated string routes = 33
     */
    routes: string[];
    /**
     * @generated from protobuf field: repeated string exit_nodes = 34
     */
    exit_nodes: string[];
    /**
     * @generated from protobuf field: optional bool proxy_forward_by_system = 35
     */
    proxy_forward_by_system?: boolean;
    /**
     * @generated from protobuf field: optional bool disable_encryption = 36
     */
    disable_encryption?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_socks5 = 37
     */
    enable_socks5?: boolean;
    /**
     * @generated from protobuf field: optional int32 socks5_port = 38
     */
    socks5_port?: number;
    /**
     * @generated from protobuf field: optional bool disable_udp_hole_punching = 39
     */
    disable_udp_hole_punching?: boolean;
    /**
     * @generated from protobuf field: optional int32 mtu = 40
     */
    mtu?: number;
    /**
     * @generated from protobuf field: repeated string mapped_listeners = 41
     */
    mapped_listeners: string[];
    /**
     * @generated from protobuf field: optional bool enable_magic_dns = 42
     */
    enable_magic_dns?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_private_mode = 43
     */
    enable_private_mode?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_quic_proxy = 45
     */
    enable_quic_proxy?: boolean;
    /**
     * @generated from protobuf field: optional bool disable_quic_input = 46
     */
    disable_quic_input?: boolean;
    /**
     * @deprecated
     * @generated from protobuf field: optional int32 quic_listen_port = 50 [deprecated = true]
     */
    quic_listen_port?: number;
    /**
     * @generated from protobuf field: repeated api.manage.PortForwardConfig port_forwards = 48
     */
    port_forwards: PortForwardConfig[];
    /**
     * @generated from protobuf field: optional bool disable_sym_hole_punching = 49
     */
    disable_sym_hole_punching?: boolean;
    /**
     * @generated from protobuf field: optional bool p2p_only = 51
     */
    p2p_only?: boolean;
    /**
     * @generated from protobuf field: optional common.CompressionAlgoPb data_compress_algo = 52
     */
    data_compress_algo?: CompressionAlgoPb;
    /**
     * @generated from protobuf field: optional string encryption_algorithm = 53
     */
    encryption_algorithm?: string;
    /**
     * @generated from protobuf field: optional bool disable_tcp_hole_punching = 54
     */
    disable_tcp_hole_punching?: boolean;
    /**
     * @generated from protobuf field: common.SecureModeConfig secure_mode = 55
     */
    secure_mode?: SecureModeConfig;
    /**
     * @generated from protobuf field: optional acl.Acl acl = 56
     */
    acl?: Acl;
    /**
     * @generated from protobuf field: optional string credential_file = 57
     */
    credential_file?: string;
    /**
     * @generated from protobuf field: optional bool lazy_p2p = 58
     */
    lazy_p2p?: boolean;
    /**
     * @generated from protobuf field: optional bool need_p2p = 59
     */
    need_p2p?: boolean;
    /**
     * @generated from protobuf field: optional uint64 instance_recv_bps_limit = 60
     */
    instance_recv_bps_limit?: bigint;
    /**
     * @generated from protobuf field: optional bool disable_upnp = 61
     */
    disable_upnp?: boolean;
    /**
     * @generated from protobuf field: optional bool ipv6_public_addr_provider = 62
     */
    ipv6_public_addr_provider?: boolean;
    /**
     * @generated from protobuf field: optional bool ipv6_public_addr_auto = 63
     */
    ipv6_public_addr_auto?: boolean;
    /**
     * @generated from protobuf field: optional string ipv6_public_addr_prefix = 64
     */
    ipv6_public_addr_prefix?: string;
    /**
     * @generated from protobuf field: optional bool disable_relay_data = 65
     */
    disable_relay_data?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_udp_broadcast_relay = 66
     */
    enable_udp_broadcast_relay?: boolean;
    /**
     * @generated from protobuf field: optional uint32 socket_mark = 67
     */
    socket_mark?: number;
    /**
     * @generated from protobuf field: repeated api.manage.NetworkPeerConfig peers = 68
     */
    peers: NetworkPeerConfig[];
    /**
     * @generated from protobuf field: optional api.manage.VpnPortalConfig vpn_portal_config = 69
     */
    vpn_portal_config?: VpnPortalConfig;
    /**
     * @generated from protobuf field: repeated api.manage.ManagedCredentialConfig managed_credentials = 71
     */
    managed_credentials: ManagedCredentialConfig[];
    /**
     * @generated from protobuf field: optional bool prefer_peer_relay = 72
     */
    prefer_peer_relay?: boolean;
    /**
     * Bootstrap subnet used when DHCP has not learned a subnet from peers.
     *
     * @generated from protobuf field: optional string dhcp_ipv4_cidr = 74
     */
    dhcp_ipv4_cidr?: string;
    /**
     * @generated from protobuf field: optional bool dhcpv6 = 75
     */
    dhcpv6?: boolean;
    /**
     * @generated from protobuf field: optional string dhcp_ipv6_cidr = 76
     */
    dhcp_ipv6_cidr?: string;
    /**
     * @generated from protobuf field: core_config.DnsConfigRaw dns = 77
     */
    dns?: DnsConfigRaw;
    /**
     * @generated from protobuf field: optional bool enable_udp_fec = 78
     */
    enable_udp_fec?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_udp_fec_kcp = 79
     */
    enable_udp_fec_kcp?: boolean;
    /**
     * @generated from protobuf field: optional bool enable_udp_fec_quic = 80
     */
    enable_udp_fec_quic?: boolean;
}
/**
 * @generated from protobuf message api.manage.ManagedCredentialConfig
 */
export interface ManagedCredentialConfig {
    /**
     * @generated from protobuf field: string credential_id = 1
     */
    credential_id: string;
    /**
     * @generated from protobuf field: string credential_secret = 2
     */
    credential_secret: string;
    /**
     * @generated from protobuf field: repeated string groups = 3
     */
    groups: string[];
    /**
     * @generated from protobuf field: bool allow_relay = 4
     */
    allow_relay: boolean;
    /**
     * @generated from protobuf field: repeated string allowed_proxy_cidrs = 5
     */
    allowed_proxy_cidrs: string[];
    /**
     * @generated from protobuf field: int64 expiry_unix = 6
     */
    expiry_unix: bigint;
    /**
     * @generated from protobuf field: optional bool reusable = 7
     */
    reusable?: boolean;
}
/**
 * @generated from protobuf message api.manage.ManagedCredentialSet
 */
export interface ManagedCredentialSet {
    /**
     * @generated from protobuf field: repeated api.manage.ManagedCredentialConfig entries = 1
     */
    entries: ManagedCredentialConfig[];
}
/**
 * @generated from protobuf message api.manage.VpnPortalClientConfig
 */
export interface VpnPortalClientConfig {
    /**
     * @generated from protobuf field: string name = 1
     */
    name: string;
    /**
     * @generated from protobuf field: string virtual_ip = 2
     */
    virtual_ip: string;
    /**
     * @generated from protobuf field: repeated string groups = 3
     */
    groups: string[];
}
/**
 * @generated from protobuf message api.manage.VpnPortalConfig
 */
export interface VpnPortalConfig {
    /**
     * @generated from protobuf field: string wireguard_listen = 1
     */
    wireguard_listen: string;
    /**
     * @generated from protobuf field: optional string wireguard_private_key = 2
     */
    wireguard_private_key?: string;
    /**
     * @generated from protobuf field: repeated api.manage.VpnPortalClientConfig clients = 3
     */
    clients: VpnPortalClientConfig[];
    /**
     * Omitted in existing configurations, where the portal is enabled.
     *
     * @generated from protobuf field: optional bool enabled = 4
     */
    enabled?: boolean;
}
/**
 * @generated from protobuf message api.manage.NetworkPeerConfig
 */
export interface NetworkPeerConfig {
    /**
     * @generated from protobuf field: string uri = 1
     */
    uri: string;
    /**
     * @generated from protobuf field: optional string peer_public_key = 2
     */
    peer_public_key?: string;
}
/**
 * @generated from protobuf message api.manage.PortForwardConfig
 */
export interface PortForwardConfig {
    /**
     * @generated from protobuf field: string bind_ip = 1
     */
    bind_ip: string;
    /**
     * @generated from protobuf field: uint32 bind_port = 2
     */
    bind_port: number;
    /**
     * @generated from protobuf field: string dst_ip = 3
     */
    dst_ip: string;
    /**
     * @generated from protobuf field: uint32 dst_port = 4
     */
    dst_port: number;
    /**
     * @generated from protobuf field: string proto = 5
     */
    proto: string;
}
/**
 * @generated from protobuf message api.manage.MyNodeInfo
 */
export interface MyNodeInfo {
    /**
     * @generated from protobuf field: common.Ipv4Inet virtual_ipv4 = 1
     */
    virtual_ipv4?: Ipv4Inet;
    /**
     * @generated from protobuf field: string hostname = 2
     */
    hostname: string;
    /**
     * @generated from protobuf field: string version = 3
     */
    version: string;
    /**
     * @generated from protobuf field: peer_rpc.GetIpListResponse ips = 4
     */
    ips?: GetIpListResponse;
    /**
     * @generated from protobuf field: common.StunInfo stun_info = 5
     */
    stun_info?: StunInfo;
    /**
     * @generated from protobuf field: repeated common.Url listeners = 6
     */
    listeners: Url[];
    /**
     * @deprecated
     * @generated from protobuf field: optional string vpn_portal_cfg = 7 [deprecated = true]
     */
    vpn_portal_cfg?: string;
    /**
     * @generated from protobuf field: uint32 peer_id = 8
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.Ipv6Inet virtual_ipv6 = 9
     */
    virtual_ipv6?: Ipv6Inet;
}
/**
 * @generated from protobuf message api.manage.NetworkInstanceRunningInfo
 */
export interface NetworkInstanceRunningInfo {
    /**
     * @generated from protobuf field: string dev_name = 1
     */
    dev_name: string;
    /**
     * @generated from protobuf field: api.manage.MyNodeInfo my_node_info = 2
     */
    my_node_info?: MyNodeInfo;
    /**
     * @generated from protobuf field: repeated string events = 3
     */
    events: string[];
    /**
     * @generated from protobuf field: repeated api.instance.Route routes = 4
     */
    routes: Route[];
    /**
     * @generated from protobuf field: repeated api.instance.PeerInfo peers = 5
     */
    peers: PeerInfo[];
    /**
     * @generated from protobuf field: repeated api.instance.PeerRoutePair peer_route_pairs = 6
     */
    peer_route_pairs: PeerRoutePair[];
    /**
     * @generated from protobuf field: bool running = 7
     */
    running: boolean;
    /**
     * @generated from protobuf field: optional string error_msg = 8
     */
    error_msg?: string;
    /**
     * @generated from protobuf field: peer_rpc.RouteForeignNetworkSummary foreign_network_summary = 9
     */
    foreign_network_summary?: RouteForeignNetworkSummary;
}
/**
 * @generated from protobuf message api.manage.NetworkInstanceRunningInfoMap
 */
export interface NetworkInstanceRunningInfoMap {
    /**
     * @generated from protobuf field: map<string, api.manage.NetworkInstanceRunningInfo> map = 1
     */
    map: {
        [key: string]: NetworkInstanceRunningInfo;
    };
}
/**
 * @generated from protobuf message api.manage.NetworkMeta
 */
export interface NetworkMeta {
    /**
     * @generated from protobuf field: common.UUID inst_id = 1
     */
    inst_id?: UUID;
    /**
     * @generated from protobuf field: string network_name = 2
     */
    network_name: string;
    /**
     * @generated from protobuf field: uint32 config_permission = 3
     */
    config_permission: number;
    /**
     * @generated from protobuf field: string instance_name = 4
     */
    instance_name: string;
    /**
     * @generated from protobuf field: api.manage.ConfigSource source = 5
     */
    source: ConfigSource;
}
/**
 * @generated from protobuf message api.manage.ValidateConfigRequest
 */
export interface ValidateConfigRequest {
    /**
     * @generated from protobuf field: api.manage.NetworkConfig config = 1
     */
    config?: NetworkConfig;
}
/**
 * @generated from protobuf message api.manage.ValidateConfigResponse
 */
export interface ValidateConfigResponse {
    /**
     * @generated from protobuf field: string toml_config = 1
     */
    toml_config: string;
}
/**
 * @generated from protobuf message api.manage.RunNetworkInstanceRequest
 */
export interface RunNetworkInstanceRequest {
    /**
     * @generated from protobuf field: common.UUID inst_id = 1
     */
    inst_id?: UUID;
    /**
     * @generated from protobuf field: api.manage.NetworkConfig config = 2
     */
    config?: NetworkConfig;
    /**
     * @generated from protobuf field: bool overwrite = 3
     */
    overwrite: boolean;
    /**
     * @generated from protobuf field: api.manage.ConfigSource source = 4
     */
    source: ConfigSource;
}
/**
 * @generated from protobuf message api.manage.RunNetworkInstanceResponse
 */
export interface RunNetworkInstanceResponse {
    /**
     * @generated from protobuf field: common.UUID inst_id = 1
     */
    inst_id?: UUID;
}
/**
 * @generated from protobuf message api.manage.RetainNetworkInstanceRequest
 */
export interface RetainNetworkInstanceRequest {
    /**
     * @generated from protobuf field: repeated common.UUID inst_ids = 1
     */
    inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.RetainNetworkInstanceResponse
 */
export interface RetainNetworkInstanceResponse {
    /**
     * @generated from protobuf field: repeated common.UUID remain_inst_ids = 1
     */
    remain_inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.CollectNetworkInfoRequest
 */
export interface CollectNetworkInfoRequest {
    /**
     * @generated from protobuf field: repeated common.UUID inst_ids = 1
     */
    inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.CollectNetworkInfoResponse
 */
export interface CollectNetworkInfoResponse {
    /**
     * @generated from protobuf field: api.manage.NetworkInstanceRunningInfoMap info = 1
     */
    info?: NetworkInstanceRunningInfoMap;
}
/**
 * @generated from protobuf message api.manage.ListNetworkInstanceRequest
 */
export interface ListNetworkInstanceRequest {
}
/**
 * @generated from protobuf message api.manage.ListNetworkInstanceResponse
 */
export interface ListNetworkInstanceResponse {
    /**
     * @generated from protobuf field: repeated common.UUID inst_ids = 1
     */
    inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.DeleteNetworkInstanceRequest
 */
export interface DeleteNetworkInstanceRequest {
    /**
     * @generated from protobuf field: repeated common.UUID inst_ids = 1
     */
    inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.DeleteNetworkInstanceResponse
 */
export interface DeleteNetworkInstanceResponse {
    /**
     * @generated from protobuf field: repeated common.UUID remain_inst_ids = 1
     */
    remain_inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.GetNetworkInstanceConfigRequest
 */
export interface GetNetworkInstanceConfigRequest {
    /**
     * @generated from protobuf field: common.UUID inst_id = 1
     */
    inst_id?: UUID;
}
/**
 * @generated from protobuf message api.manage.GetNetworkInstanceConfigResponse
 */
export interface GetNetworkInstanceConfigResponse {
    /**
     * @generated from protobuf field: api.manage.NetworkConfig config = 1
     */
    config?: NetworkConfig;
    /**
     * @generated from protobuf field: api.manage.ConfigSource source = 2
     */
    source: ConfigSource;
}
/**
 * @generated from protobuf message api.manage.ListNetworkInstanceMetaRequest
 */
export interface ListNetworkInstanceMetaRequest {
    /**
     * @generated from protobuf field: repeated common.UUID inst_ids = 1
     */
    inst_ids: UUID[];
}
/**
 * @generated from protobuf message api.manage.ListNetworkInstanceMetaResponse
 */
export interface ListNetworkInstanceMetaResponse {
    /**
     * @generated from protobuf field: repeated api.manage.NetworkMeta metas = 1
     */
    metas: NetworkMeta[];
}
/**
 * @generated from protobuf enum api.manage.NetworkingMethod
 */
export declare enum NetworkingMethod {
    /**
     * @generated from protobuf enum value: PublicServer = 0;
     */
    PublicServer = 0,
    /**
     * @generated from protobuf enum value: Manual = 1;
     */
    Manual = 1,
    /**
     * @generated from protobuf enum value: Standalone = 2;
     */
    Standalone = 2
}
/**
 * @generated from protobuf enum api.manage.ConfigSource
 */
export declare enum ConfigSource {
    /**
     * @generated from protobuf enum value: ConfigSourceUnspecified = 0;
     */
    ConfigSourceUnspecified = 0,
    /**
     * @generated from protobuf enum value: ConfigSourceUser = 1;
     */
    ConfigSourceUser = 1,
    /**
     * @generated from protobuf enum value: ConfigSourceWeb = 2;
     */
    ConfigSourceWeb = 2
}
declare class NetworkConfig$Type extends MessageType<NetworkConfig> {
    constructor();
    create(value?: PartialMessage<NetworkConfig>): NetworkConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NetworkConfig): NetworkConfig;
    internalBinaryWrite(message: NetworkConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.NetworkConfig
 */
export declare const NetworkConfig: NetworkConfig$Type;
declare class ManagedCredentialConfig$Type extends MessageType<ManagedCredentialConfig> {
    constructor();
    create(value?: PartialMessage<ManagedCredentialConfig>): ManagedCredentialConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ManagedCredentialConfig): ManagedCredentialConfig;
    internalBinaryWrite(message: ManagedCredentialConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ManagedCredentialConfig
 */
export declare const ManagedCredentialConfig: ManagedCredentialConfig$Type;
declare class ManagedCredentialSet$Type extends MessageType<ManagedCredentialSet> {
    constructor();
    create(value?: PartialMessage<ManagedCredentialSet>): ManagedCredentialSet;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ManagedCredentialSet): ManagedCredentialSet;
    internalBinaryWrite(message: ManagedCredentialSet, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ManagedCredentialSet
 */
export declare const ManagedCredentialSet: ManagedCredentialSet$Type;
declare class VpnPortalClientConfig$Type extends MessageType<VpnPortalClientConfig> {
    constructor();
    create(value?: PartialMessage<VpnPortalClientConfig>): VpnPortalClientConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: VpnPortalClientConfig): VpnPortalClientConfig;
    internalBinaryWrite(message: VpnPortalClientConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.VpnPortalClientConfig
 */
export declare const VpnPortalClientConfig: VpnPortalClientConfig$Type;
declare class VpnPortalConfig$Type extends MessageType<VpnPortalConfig> {
    constructor();
    create(value?: PartialMessage<VpnPortalConfig>): VpnPortalConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: VpnPortalConfig): VpnPortalConfig;
    internalBinaryWrite(message: VpnPortalConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.VpnPortalConfig
 */
export declare const VpnPortalConfig: VpnPortalConfig$Type;
declare class NetworkPeerConfig$Type extends MessageType<NetworkPeerConfig> {
    constructor();
    create(value?: PartialMessage<NetworkPeerConfig>): NetworkPeerConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NetworkPeerConfig): NetworkPeerConfig;
    internalBinaryWrite(message: NetworkPeerConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.NetworkPeerConfig
 */
export declare const NetworkPeerConfig: NetworkPeerConfig$Type;
declare class PortForwardConfig$Type extends MessageType<PortForwardConfig> {
    constructor();
    create(value?: PartialMessage<PortForwardConfig>): PortForwardConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PortForwardConfig): PortForwardConfig;
    internalBinaryWrite(message: PortForwardConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.PortForwardConfig
 */
export declare const PortForwardConfig: PortForwardConfig$Type;
declare class MyNodeInfo$Type extends MessageType<MyNodeInfo> {
    constructor();
    create(value?: PartialMessage<MyNodeInfo>): MyNodeInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: MyNodeInfo): MyNodeInfo;
    internalBinaryWrite(message: MyNodeInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.MyNodeInfo
 */
export declare const MyNodeInfo: MyNodeInfo$Type;
declare class NetworkInstanceRunningInfo$Type extends MessageType<NetworkInstanceRunningInfo> {
    constructor();
    create(value?: PartialMessage<NetworkInstanceRunningInfo>): NetworkInstanceRunningInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NetworkInstanceRunningInfo): NetworkInstanceRunningInfo;
    internalBinaryWrite(message: NetworkInstanceRunningInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.NetworkInstanceRunningInfo
 */
export declare const NetworkInstanceRunningInfo: NetworkInstanceRunningInfo$Type;
declare class NetworkInstanceRunningInfoMap$Type extends MessageType<NetworkInstanceRunningInfoMap> {
    constructor();
    create(value?: PartialMessage<NetworkInstanceRunningInfoMap>): NetworkInstanceRunningInfoMap;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NetworkInstanceRunningInfoMap): NetworkInstanceRunningInfoMap;
    private binaryReadMap1;
    internalBinaryWrite(message: NetworkInstanceRunningInfoMap, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.NetworkInstanceRunningInfoMap
 */
export declare const NetworkInstanceRunningInfoMap: NetworkInstanceRunningInfoMap$Type;
declare class NetworkMeta$Type extends MessageType<NetworkMeta> {
    constructor();
    create(value?: PartialMessage<NetworkMeta>): NetworkMeta;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NetworkMeta): NetworkMeta;
    internalBinaryWrite(message: NetworkMeta, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.NetworkMeta
 */
export declare const NetworkMeta: NetworkMeta$Type;
declare class ValidateConfigRequest$Type extends MessageType<ValidateConfigRequest> {
    constructor();
    create(value?: PartialMessage<ValidateConfigRequest>): ValidateConfigRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ValidateConfigRequest): ValidateConfigRequest;
    internalBinaryWrite(message: ValidateConfigRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ValidateConfigRequest
 */
export declare const ValidateConfigRequest: ValidateConfigRequest$Type;
declare class ValidateConfigResponse$Type extends MessageType<ValidateConfigResponse> {
    constructor();
    create(value?: PartialMessage<ValidateConfigResponse>): ValidateConfigResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ValidateConfigResponse): ValidateConfigResponse;
    internalBinaryWrite(message: ValidateConfigResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ValidateConfigResponse
 */
export declare const ValidateConfigResponse: ValidateConfigResponse$Type;
declare class RunNetworkInstanceRequest$Type extends MessageType<RunNetworkInstanceRequest> {
    constructor();
    create(value?: PartialMessage<RunNetworkInstanceRequest>): RunNetworkInstanceRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RunNetworkInstanceRequest): RunNetworkInstanceRequest;
    internalBinaryWrite(message: RunNetworkInstanceRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.RunNetworkInstanceRequest
 */
export declare const RunNetworkInstanceRequest: RunNetworkInstanceRequest$Type;
declare class RunNetworkInstanceResponse$Type extends MessageType<RunNetworkInstanceResponse> {
    constructor();
    create(value?: PartialMessage<RunNetworkInstanceResponse>): RunNetworkInstanceResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RunNetworkInstanceResponse): RunNetworkInstanceResponse;
    internalBinaryWrite(message: RunNetworkInstanceResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.RunNetworkInstanceResponse
 */
export declare const RunNetworkInstanceResponse: RunNetworkInstanceResponse$Type;
declare class RetainNetworkInstanceRequest$Type extends MessageType<RetainNetworkInstanceRequest> {
    constructor();
    create(value?: PartialMessage<RetainNetworkInstanceRequest>): RetainNetworkInstanceRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RetainNetworkInstanceRequest): RetainNetworkInstanceRequest;
    internalBinaryWrite(message: RetainNetworkInstanceRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.RetainNetworkInstanceRequest
 */
export declare const RetainNetworkInstanceRequest: RetainNetworkInstanceRequest$Type;
declare class RetainNetworkInstanceResponse$Type extends MessageType<RetainNetworkInstanceResponse> {
    constructor();
    create(value?: PartialMessage<RetainNetworkInstanceResponse>): RetainNetworkInstanceResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RetainNetworkInstanceResponse): RetainNetworkInstanceResponse;
    internalBinaryWrite(message: RetainNetworkInstanceResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.RetainNetworkInstanceResponse
 */
export declare const RetainNetworkInstanceResponse: RetainNetworkInstanceResponse$Type;
declare class CollectNetworkInfoRequest$Type extends MessageType<CollectNetworkInfoRequest> {
    constructor();
    create(value?: PartialMessage<CollectNetworkInfoRequest>): CollectNetworkInfoRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: CollectNetworkInfoRequest): CollectNetworkInfoRequest;
    internalBinaryWrite(message: CollectNetworkInfoRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.CollectNetworkInfoRequest
 */
export declare const CollectNetworkInfoRequest: CollectNetworkInfoRequest$Type;
declare class CollectNetworkInfoResponse$Type extends MessageType<CollectNetworkInfoResponse> {
    constructor();
    create(value?: PartialMessage<CollectNetworkInfoResponse>): CollectNetworkInfoResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: CollectNetworkInfoResponse): CollectNetworkInfoResponse;
    internalBinaryWrite(message: CollectNetworkInfoResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.CollectNetworkInfoResponse
 */
export declare const CollectNetworkInfoResponse: CollectNetworkInfoResponse$Type;
declare class ListNetworkInstanceRequest$Type extends MessageType<ListNetworkInstanceRequest> {
    constructor();
    create(value?: PartialMessage<ListNetworkInstanceRequest>): ListNetworkInstanceRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListNetworkInstanceRequest): ListNetworkInstanceRequest;
    internalBinaryWrite(message: ListNetworkInstanceRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ListNetworkInstanceRequest
 */
export declare const ListNetworkInstanceRequest: ListNetworkInstanceRequest$Type;
declare class ListNetworkInstanceResponse$Type extends MessageType<ListNetworkInstanceResponse> {
    constructor();
    create(value?: PartialMessage<ListNetworkInstanceResponse>): ListNetworkInstanceResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListNetworkInstanceResponse): ListNetworkInstanceResponse;
    internalBinaryWrite(message: ListNetworkInstanceResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ListNetworkInstanceResponse
 */
export declare const ListNetworkInstanceResponse: ListNetworkInstanceResponse$Type;
declare class DeleteNetworkInstanceRequest$Type extends MessageType<DeleteNetworkInstanceRequest> {
    constructor();
    create(value?: PartialMessage<DeleteNetworkInstanceRequest>): DeleteNetworkInstanceRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DeleteNetworkInstanceRequest): DeleteNetworkInstanceRequest;
    internalBinaryWrite(message: DeleteNetworkInstanceRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.DeleteNetworkInstanceRequest
 */
export declare const DeleteNetworkInstanceRequest: DeleteNetworkInstanceRequest$Type;
declare class DeleteNetworkInstanceResponse$Type extends MessageType<DeleteNetworkInstanceResponse> {
    constructor();
    create(value?: PartialMessage<DeleteNetworkInstanceResponse>): DeleteNetworkInstanceResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DeleteNetworkInstanceResponse): DeleteNetworkInstanceResponse;
    internalBinaryWrite(message: DeleteNetworkInstanceResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.DeleteNetworkInstanceResponse
 */
export declare const DeleteNetworkInstanceResponse: DeleteNetworkInstanceResponse$Type;
declare class GetNetworkInstanceConfigRequest$Type extends MessageType<GetNetworkInstanceConfigRequest> {
    constructor();
    create(value?: PartialMessage<GetNetworkInstanceConfigRequest>): GetNetworkInstanceConfigRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetNetworkInstanceConfigRequest): GetNetworkInstanceConfigRequest;
    internalBinaryWrite(message: GetNetworkInstanceConfigRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.GetNetworkInstanceConfigRequest
 */
export declare const GetNetworkInstanceConfigRequest: GetNetworkInstanceConfigRequest$Type;
declare class GetNetworkInstanceConfigResponse$Type extends MessageType<GetNetworkInstanceConfigResponse> {
    constructor();
    create(value?: PartialMessage<GetNetworkInstanceConfigResponse>): GetNetworkInstanceConfigResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetNetworkInstanceConfigResponse): GetNetworkInstanceConfigResponse;
    internalBinaryWrite(message: GetNetworkInstanceConfigResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.GetNetworkInstanceConfigResponse
 */
export declare const GetNetworkInstanceConfigResponse: GetNetworkInstanceConfigResponse$Type;
declare class ListNetworkInstanceMetaRequest$Type extends MessageType<ListNetworkInstanceMetaRequest> {
    constructor();
    create(value?: PartialMessage<ListNetworkInstanceMetaRequest>): ListNetworkInstanceMetaRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListNetworkInstanceMetaRequest): ListNetworkInstanceMetaRequest;
    internalBinaryWrite(message: ListNetworkInstanceMetaRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ListNetworkInstanceMetaRequest
 */
export declare const ListNetworkInstanceMetaRequest: ListNetworkInstanceMetaRequest$Type;
declare class ListNetworkInstanceMetaResponse$Type extends MessageType<ListNetworkInstanceMetaResponse> {
    constructor();
    create(value?: PartialMessage<ListNetworkInstanceMetaResponse>): ListNetworkInstanceMetaResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListNetworkInstanceMetaResponse): ListNetworkInstanceMetaResponse;
    internalBinaryWrite(message: ListNetworkInstanceMetaResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.manage.ListNetworkInstanceMetaResponse
 */
export declare const ListNetworkInstanceMetaResponse: ListNetworkInstanceMetaResponse$Type;
/**
 * @generated ServiceType for protobuf service api.manage.WebClientService
 */
export declare const WebClientService: ServiceType;
export {};
