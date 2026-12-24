import { ServiceType } from '@protobuf-ts/runtime-rpc';
import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
import { PortForwardConfigPb, SocketAddr, Url, Ipv6Inet, PeerFeatureFlag, StunInfo, Ipv4Inet, TunnelInfo, UUID } from './common';
import { AclStats } from './acl';
import { RouteForeignNetworkSummary, GetIpListResponse, PeerIdentityType, SecureAuthLevel } from './peer_rpc';
/**
 * @generated from protobuf message api.instance.InstanceIdentifier
 */
export interface InstanceIdentifier {
    /**
     * @generated from protobuf oneof: selector
     */
    selector: {
        oneofKind: "id";
        /**
         * @generated from protobuf field: common.UUID id = 1
         */
        id: UUID;
    } | {
        oneofKind: "instance_selector";
        /**
         * @generated from protobuf field: api.instance.InstanceIdentifier.InstanceSelector instance_selector = 2
         */
        instance_selector: InstanceIdentifier_InstanceSelector;
    } | {
        oneofKind: undefined;
    };
}
/**
 * @generated from protobuf message api.instance.InstanceIdentifier.InstanceSelector
 */
export interface InstanceIdentifier_InstanceSelector {
    /**
     * @generated from protobuf field: optional string name = 1
     */
    name?: string;
}
/**
 * @generated from protobuf message api.instance.Status
 */
export interface Status {
    /**
     * @generated from protobuf field: int32 code = 1
     */
    code: number;
    /**
     * @generated from protobuf field: string message = 2
     */
    message: string;
}
/**
 * @generated from protobuf message api.instance.PeerConnStats
 */
export interface PeerConnStats {
    /**
     * @generated from protobuf field: uint64 rx_bytes = 1
     */
    rx_bytes: bigint;
    /**
     * @generated from protobuf field: uint64 tx_bytes = 2
     */
    tx_bytes: bigint;
    /**
     * @generated from protobuf field: uint64 rx_packets = 3
     */
    rx_packets: bigint;
    /**
     * @generated from protobuf field: uint64 tx_packets = 4
     */
    tx_packets: bigint;
    /**
     * @generated from protobuf field: uint64 latency_us = 5
     */
    latency_us: bigint;
}
/**
 * @generated from protobuf message api.instance.PeerConnInfo
 */
export interface PeerConnInfo {
    /**
     * @generated from protobuf field: string conn_id = 1
     */
    conn_id: string;
    /**
     * @generated from protobuf field: uint32 my_peer_id = 2
     */
    my_peer_id: number;
    /**
     * @generated from protobuf field: uint32 peer_id = 3
     */
    peer_id: number;
    /**
     * @generated from protobuf field: repeated string features = 4
     */
    features: string[];
    /**
     * @generated from protobuf field: common.TunnelInfo tunnel = 5
     */
    tunnel?: TunnelInfo;
    /**
     * @generated from protobuf field: api.instance.PeerConnStats stats = 6
     */
    stats?: PeerConnStats;
    /**
     * @generated from protobuf field: float loss_rate = 7
     */
    loss_rate: number;
    /**
     * @generated from protobuf field: bool is_client = 8
     */
    is_client: boolean;
    /**
     * @generated from protobuf field: string network_name = 9
     */
    network_name: string;
    /**
     * @generated from protobuf field: bool is_closed = 10
     */
    is_closed: boolean;
    /**
     * @generated from protobuf field: bytes noise_local_static_pubkey = 11
     */
    noise_local_static_pubkey: Uint8Array;
    /**
     * @generated from protobuf field: bytes noise_remote_static_pubkey = 12
     */
    noise_remote_static_pubkey: Uint8Array;
    /**
     * @generated from protobuf field: peer_rpc.SecureAuthLevel secure_auth_level = 13
     */
    secure_auth_level: SecureAuthLevel;
    /**
     * @generated from protobuf field: peer_rpc.PeerIdentityType peer_identity_type = 14
     */
    peer_identity_type: PeerIdentityType;
    /**
     * @generated from protobuf field: api.instance.PeerConnFecStats fec = 15
     */
    fec?: PeerConnFecStats;
}
/**
 * @generated from protobuf message api.instance.PeerInfo
 */
export interface PeerInfo {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: repeated api.instance.PeerConnInfo conns = 2
     */
    conns: PeerConnInfo[];
    /**
     * @generated from protobuf field: common.UUID default_conn_id = 3
     */
    default_conn_id?: UUID;
    /**
     * @generated from protobuf field: repeated common.UUID directly_connected_conns = 4
     */
    directly_connected_conns: UUID[];
}
/**
 * @generated from protobuf message api.instance.ListPeerRequest
 */
export interface ListPeerRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListPeerResponse
 */
export interface ListPeerResponse {
    /**
     * @generated from protobuf field: repeated api.instance.PeerInfo peer_infos = 1
     */
    peer_infos: PeerInfo[];
    /**
     * @generated from protobuf field: api.instance.NodeInfo my_info = 2
     */
    my_info?: NodeInfo;
}
/**
 * @generated from protobuf message api.instance.Route
 */
export interface Route {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.Ipv4Inet ipv4_addr = 2
     */
    ipv4_addr?: Ipv4Inet;
    /**
     * @generated from protobuf field: uint32 next_hop_peer_id = 3
     */
    next_hop_peer_id: number;
    /**
     * @generated from protobuf field: int32 cost = 4
     */
    cost: number;
    /**
     * @generated from protobuf field: int32 path_latency = 11
     */
    path_latency: number;
    /**
     * @generated from protobuf field: repeated string proxy_cidrs = 5
     */
    proxy_cidrs: string[];
    /**
     * @generated from protobuf field: string hostname = 6
     */
    hostname: string;
    /**
     * @generated from protobuf field: common.StunInfo stun_info = 7
     */
    stun_info?: StunInfo;
    /**
     * @generated from protobuf field: string inst_id = 8
     */
    inst_id: string;
    /**
     * @generated from protobuf field: string version = 9
     */
    version: string;
    /**
     * @generated from protobuf field: common.PeerFeatureFlag feature_flag = 10
     */
    feature_flag?: PeerFeatureFlag;
    /**
     * @generated from protobuf field: optional uint32 next_hop_peer_id_latency_first = 12
     */
    next_hop_peer_id_latency_first?: number;
    /**
     * @generated from protobuf field: optional int32 cost_latency_first = 13
     */
    cost_latency_first?: number;
    /**
     * @generated from protobuf field: optional int32 path_latency_latency_first = 14
     */
    path_latency_latency_first?: number;
    /**
     * @generated from protobuf field: common.Ipv6Inet ipv6_addr = 15
     */
    ipv6_addr?: Ipv6Inet;
    /**
     * @generated from protobuf field: common.Ipv6Inet public_ipv6_addr = 16
     */
    public_ipv6_addr?: Ipv6Inet;
    /**
     * @generated from protobuf field: common.Ipv6Inet ipv6_public_addr_prefix = 17
     */
    ipv6_public_addr_prefix?: Ipv6Inet;
}
/**
 * @generated from protobuf message api.instance.PeerRoutePair
 */
export interface PeerRoutePair {
    /**
     * @generated from protobuf field: api.instance.Route route = 1
     */
    route?: Route;
    /**
     * @generated from protobuf field: api.instance.PeerInfo peer = 2
     */
    peer?: PeerInfo;
}
/**
 * @generated from protobuf message api.instance.NodeInfo
 */
export interface NodeInfo {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: string ipv4_addr = 2
     */
    ipv4_addr: string;
    /**
     * @generated from protobuf field: repeated string proxy_cidrs = 3
     */
    proxy_cidrs: string[];
    /**
     * @generated from protobuf field: string hostname = 4
     */
    hostname: string;
    /**
     * @generated from protobuf field: common.StunInfo stun_info = 5
     */
    stun_info?: StunInfo;
    /**
     * @generated from protobuf field: string inst_id = 6
     */
    inst_id: string;
    /**
     * @generated from protobuf field: repeated string listeners = 7
     */
    listeners: string[];
    /**
     * @generated from protobuf field: string config = 8
     */
    config: string;
    /**
     * @generated from protobuf field: string version = 9
     */
    version: string;
    /**
     * @generated from protobuf field: common.PeerFeatureFlag feature_flag = 10
     */
    feature_flag?: PeerFeatureFlag;
    /**
     * @generated from protobuf field: peer_rpc.GetIpListResponse ip_list = 11
     */
    ip_list?: GetIpListResponse;
    /**
     * @generated from protobuf field: common.Ipv6Inet public_ipv6_addr = 12
     */
    public_ipv6_addr?: Ipv6Inet;
    /**
     * @generated from protobuf field: common.Ipv6Inet ipv6_public_addr_prefix = 13
     */
    ipv6_public_addr_prefix?: Ipv6Inet;
}
/**
 * @generated from protobuf message api.instance.ShowNodeInfoRequest
 */
export interface ShowNodeInfoRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ShowNodeInfoResponse
 */
export interface ShowNodeInfoResponse {
    /**
     * @generated from protobuf field: api.instance.NodeInfo node_info = 1
     */
    node_info?: NodeInfo;
}
/**
 * @generated from protobuf message api.instance.PublicIpv6LeaseInfo
 */
export interface PublicIpv6LeaseInfo {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: string inst_id = 2
     */
    inst_id: string;
    /**
     * @generated from protobuf field: common.Ipv6Inet leased_addr = 3
     */
    leased_addr?: Ipv6Inet;
    /**
     * @generated from protobuf field: int64 valid_until_unix_seconds = 4
     */
    valid_until_unix_seconds: bigint;
    /**
     * @generated from protobuf field: bool reused = 5
     */
    reused: boolean;
}
/**
 * @generated from protobuf message api.instance.ListPublicIpv6InfoRequest
 */
export interface ListPublicIpv6InfoRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListPublicIpv6InfoResponse
 */
export interface ListPublicIpv6InfoResponse {
    /**
     * @generated from protobuf field: common.Ipv6Inet provider_prefix = 1
     */
    provider_prefix?: Ipv6Inet;
    /**
     * @generated from protobuf field: repeated api.instance.PublicIpv6LeaseInfo provider_leases = 2
     */
    provider_leases: PublicIpv6LeaseInfo[];
}
/**
 * @generated from protobuf message api.instance.ListRouteRequest
 */
export interface ListRouteRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListRouteResponse
 */
export interface ListRouteResponse {
    /**
     * @generated from protobuf field: repeated api.instance.Route routes = 1
     */
    routes: Route[];
}
/**
 * @generated from protobuf message api.instance.DumpRouteRequest
 */
export interface DumpRouteRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.DumpRouteResponse
 */
export interface DumpRouteResponse {
    /**
     * @generated from protobuf field: string result = 1
     */
    result: string;
}
/**
 * @generated from protobuf message api.instance.ListForeignNetworkRequest
 */
export interface ListForeignNetworkRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
    /**
     * @generated from protobuf field: bool include_trusted_keys = 2
     */
    include_trusted_keys: boolean;
}
/**
 * @generated from protobuf message api.instance.TrustedKeyInfoPb
 */
export interface TrustedKeyInfoPb {
    /**
     * @generated from protobuf field: bytes pubkey = 1
     */
    pubkey: Uint8Array;
    /**
     * @generated from protobuf field: api.instance.TrustedKeySourcePb source = 2
     */
    source: TrustedKeySourcePb;
    /**
     * @generated from protobuf field: optional int64 expiry_unix = 3
     */
    expiry_unix?: bigint;
}
/**
 * @generated from protobuf message api.instance.ForeignNetworkEntryPb
 */
export interface ForeignNetworkEntryPb {
    /**
     * @generated from protobuf field: repeated api.instance.PeerInfo peers = 1
     */
    peers: PeerInfo[];
    /**
     * @generated from protobuf field: bytes network_secret_digest = 2
     */
    network_secret_digest: Uint8Array;
    /**
     * @generated from protobuf field: uint32 my_peer_id_for_this_network = 3
     */
    my_peer_id_for_this_network: number;
    /**
     * @generated from protobuf field: repeated api.instance.TrustedKeyInfoPb trusted_keys = 4
     */
    trusted_keys: TrustedKeyInfoPb[];
}
/**
 * @generated from protobuf message api.instance.ListForeignNetworkResponse
 */
export interface ListForeignNetworkResponse {
    /**
     * foreign network in local
     *
     * @generated from protobuf field: map<string, api.instance.ForeignNetworkEntryPb> foreign_networks = 1
     */
    foreign_networks: {
        [key: string]: ForeignNetworkEntryPb;
    };
}
/**
 * @generated from protobuf message api.instance.ListGlobalForeignNetworkRequest
 */
export interface ListGlobalForeignNetworkRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListGlobalForeignNetworkResponse
 */
export interface ListGlobalForeignNetworkResponse {
    /**
     * @generated from protobuf field: map<uint32, api.instance.ListGlobalForeignNetworkResponse.ForeignNetworks> foreign_networks = 1
     */
    foreign_networks: {
        [key: number]: ListGlobalForeignNetworkResponse_ForeignNetworks;
    };
}
/**
 * foreign network in the entire network
 *
 * @generated from protobuf message api.instance.ListGlobalForeignNetworkResponse.OneForeignNetwork
 */
export interface ListGlobalForeignNetworkResponse_OneForeignNetwork {
    /**
     * @generated from protobuf field: string network_name = 1
     */
    network_name: string;
    /**
     * @generated from protobuf field: repeated uint32 peer_ids = 2
     */
    peer_ids: number[];
    /**
     * @generated from protobuf field: string last_updated = 3
     */
    last_updated: string;
    /**
     * @generated from protobuf field: uint32 version = 4
     */
    version: number;
}
/**
 * @generated from protobuf message api.instance.ListGlobalForeignNetworkResponse.ForeignNetworks
 */
export interface ListGlobalForeignNetworkResponse_ForeignNetworks {
    /**
     * @generated from protobuf field: repeated api.instance.ListGlobalForeignNetworkResponse.OneForeignNetwork foreign_networks = 1
     */
    foreign_networks: ListGlobalForeignNetworkResponse_OneForeignNetwork[];
}
/**
 * @generated from protobuf message api.instance.GetForeignNetworkSummaryRequest
 */
export interface GetForeignNetworkSummaryRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.GetForeignNetworkSummaryResponse
 */
export interface GetForeignNetworkSummaryResponse {
    /**
     * @generated from protobuf field: peer_rpc.RouteForeignNetworkSummary summary = 1
     */
    summary?: RouteForeignNetworkSummary;
}
/**
 * @generated from protobuf message api.instance.Connector
 */
export interface Connector {
    /**
     * @generated from protobuf field: common.Url url = 1
     */
    url?: Url;
    /**
     * @generated from protobuf field: api.instance.ConnectorStatus status = 2
     */
    status: ConnectorStatus;
}
/**
 * @generated from protobuf message api.instance.ListConnectorRequest
 */
export interface ListConnectorRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListConnectorResponse
 */
export interface ListConnectorResponse {
    /**
     * @generated from protobuf field: repeated api.instance.Connector connectors = 1
     */
    connectors: Connector[];
}
/**
 * @generated from protobuf message api.instance.MappedListener
 */
export interface MappedListener {
    /**
     * @generated from protobuf field: common.Url url = 1
     */
    url?: Url;
}
/**
 * @generated from protobuf message api.instance.ListMappedListenerRequest
 */
export interface ListMappedListenerRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListMappedListenerResponse
 */
export interface ListMappedListenerResponse {
    /**
     * @generated from protobuf field: repeated api.instance.MappedListener mappedlisteners = 1
     */
    mappedlisteners: MappedListener[];
}
/**
 * @generated from protobuf message api.instance.VpnPortalClientInfo
 */
export interface VpnPortalClientInfo {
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
    /**
     * @generated from protobuf field: api.instance.VpnPortalClientState state = 4
     */
    state: VpnPortalClientState;
    /**
     * @generated from protobuf field: optional uint32 peer_id = 5
     */
    peer_id?: number;
    /**
     * @generated from protobuf field: optional string endpoint = 6
     */
    endpoint?: string;
    /**
     * @generated from protobuf field: optional string tunnel_ip = 7
     */
    tunnel_ip?: string;
    /**
     * @generated from protobuf field: string client_config = 8
     */
    client_config: string;
    /**
     * @generated from protobuf field: optional string error = 9
     */
    error?: string;
}
/**
 * @generated from protobuf message api.instance.VpnPortalInfo
 */
export interface VpnPortalInfo {
    /**
     * @generated from protobuf field: string vpn_type = 1
     */
    vpn_type: string;
    /**
     * @deprecated
     * @generated from protobuf field: string client_config = 2 [deprecated = true]
     */
    client_config: string;
    /**
     * @deprecated
     * @generated from protobuf field: repeated string connected_clients = 3 [deprecated = true]
     */
    connected_clients: string[];
    /**
     * @generated from protobuf field: repeated api.instance.VpnPortalClientInfo clients = 4
     */
    clients: VpnPortalClientInfo[];
    /**
     * @generated from protobuf field: optional string listener = 5
     */
    listener?: string;
}
/**
 * @generated from protobuf message api.instance.GetVpnPortalInfoRequest
 */
export interface GetVpnPortalInfoRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.GetVpnPortalInfoResponse
 */
export interface GetVpnPortalInfoResponse {
    /**
     * @generated from protobuf field: api.instance.VpnPortalInfo vpn_portal_info = 1
     */
    vpn_portal_info?: VpnPortalInfo;
}
/**
 * @generated from protobuf message api.instance.TcpProxyEntry
 */
export interface TcpProxyEntry {
    /**
     * @generated from protobuf field: common.SocketAddr src = 1
     */
    src?: SocketAddr;
    /**
     * @generated from protobuf field: common.SocketAddr dst = 2
     */
    dst?: SocketAddr;
    /**
     * @generated from protobuf field: uint64 start_time = 3
     */
    start_time: bigint;
    /**
     * @generated from protobuf field: api.instance.TcpProxyEntryState state = 4
     */
    state: TcpProxyEntryState;
    /**
     * @generated from protobuf field: api.instance.TcpProxyEntryTransportType transport_type = 5
     */
    transport_type: TcpProxyEntryTransportType;
}
/**
 * @generated from protobuf message api.instance.ListTcpProxyEntryRequest
 */
export interface ListTcpProxyEntryRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListTcpProxyEntryResponse
 */
export interface ListTcpProxyEntryResponse {
    /**
     * @generated from protobuf field: repeated api.instance.TcpProxyEntry entries = 1
     */
    entries: TcpProxyEntry[];
}
/**
 * @generated from protobuf message api.instance.GetAclStatsRequest
 */
export interface GetAclStatsRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.GetAclStatsResponse
 */
export interface GetAclStatsResponse {
    /**
     * @generated from protobuf field: acl.AclStats acl_stats = 1
     */
    acl_stats?: AclStats;
}
/**
 * @generated from protobuf message api.instance.GetWhitelistRequest
 */
export interface GetWhitelistRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.GetWhitelistResponse
 */
export interface GetWhitelistResponse {
    /**
     * @generated from protobuf field: repeated string tcp_ports = 1
     */
    tcp_ports: string[];
    /**
     * @generated from protobuf field: repeated string udp_ports = 2
     */
    udp_ports: string[];
}
/**
 * @generated from protobuf message api.instance.ListPortForwardRequest
 */
export interface ListPortForwardRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.ListPortForwardResponse
 */
export interface ListPortForwardResponse {
    /**
     * @generated from protobuf field: repeated common.PortForwardConfigPb cfgs = 1
     */
    cfgs: PortForwardConfigPb[];
}
/**
 * @generated from protobuf message api.instance.MetricSnapshot
 */
export interface MetricSnapshot {
    /**
     * @generated from protobuf field: string name = 1
     */
    name: string;
    /**
     * @generated from protobuf field: uint64 value = 2
     */
    value: bigint;
    /**
     * @generated from protobuf field: map<string, string> labels = 3
     */
    labels: {
        [key: string]: string;
    };
}
/**
 * @generated from protobuf message api.instance.GetStatsRequest
 */
export interface GetStatsRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.GetStatsResponse
 */
export interface GetStatsResponse {
    /**
     * @generated from protobuf field: repeated api.instance.MetricSnapshot metrics = 1
     */
    metrics: MetricSnapshot[];
}
/**
 * @generated from protobuf message api.instance.GetPrometheusStatsRequest
 */
export interface GetPrometheusStatsRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.GetPrometheusStatsResponse
 */
export interface GetPrometheusStatsResponse {
    /**
     * @generated from protobuf field: string prometheus_text = 1
     */
    prometheus_text: string;
}
/**
 * @generated from protobuf message api.instance.GenerateCredentialRequest
 */
export interface GenerateCredentialRequest {
    /**
     * @generated from protobuf field: repeated string groups = 1
     */
    groups: string[];
    /**
     * @generated from protobuf field: bool allow_relay = 2
     */
    allow_relay: boolean;
    /**
     * @generated from protobuf field: repeated string allowed_proxy_cidrs = 3
     */
    allowed_proxy_cidrs: string[];
    /**
     * @generated from protobuf field: int64 ttl_seconds = 4
     */
    ttl_seconds: bigint;
    /**
     * @generated from protobuf field: optional string credential_id = 5
     */
    credential_id?: string;
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 6
     */
    instance?: InstanceIdentifier;
    /**
     * @generated from protobuf field: optional bool reusable = 7
     */
    reusable?: boolean;
}
/**
 * @generated from protobuf message api.instance.GenerateCredentialResponse
 */
export interface GenerateCredentialResponse {
    /**
     * @generated from protobuf field: string credential_id = 1
     */
    credential_id: string;
    /**
     * @generated from protobuf field: string credential_secret = 2
     */
    credential_secret: string;
    /**
     * @generated from protobuf field: int64 expiry_unix = 3
     */
    expiry_unix: bigint;
}
/**
 * @generated from protobuf message api.instance.UpsertCredentialRequest
 */
export interface UpsertCredentialRequest {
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
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 8
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.UpsertCredentialResponse
 */
export interface UpsertCredentialResponse {
    /**
     * @generated from protobuf field: bool changed = 1
     */
    changed: boolean;
}
/**
 * @generated from protobuf message api.instance.RevokeCredentialRequest
 */
export interface RevokeCredentialRequest {
    /**
     * @generated from protobuf field: string credential_id = 1
     */
    credential_id: string;
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 2
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.RevokeCredentialResponse
 */
export interface RevokeCredentialResponse {
    /**
     * @generated from protobuf field: bool success = 1
     */
    success: boolean;
}
/**
 * @generated from protobuf message api.instance.ListCredentialsRequest
 */
export interface ListCredentialsRequest {
    /**
     * @generated from protobuf field: api.instance.InstanceIdentifier instance = 1
     */
    instance?: InstanceIdentifier;
}
/**
 * @generated from protobuf message api.instance.CredentialInfo
 */
export interface CredentialInfo {
    /**
     * @generated from protobuf field: string credential_id = 1
     */
    credential_id: string;
    /**
     * @generated from protobuf field: repeated string groups = 2
     */
    groups: string[];
    /**
     * @generated from protobuf field: bool allow_relay = 3
     */
    allow_relay: boolean;
    /**
     * @generated from protobuf field: int64 expiry_unix = 4
     */
    expiry_unix: bigint;
    /**
     * @generated from protobuf field: repeated string allowed_proxy_cidrs = 5
     */
    allowed_proxy_cidrs: string[];
    /**
     * @generated from protobuf field: optional bool reusable = 6
     */
    reusable?: boolean;
    /**
     * @generated from protobuf field: string public_key_fingerprint = 7
     */
    public_key_fingerprint: string;
}
/**
 * @generated from protobuf message api.instance.ListCredentialsResponse
 */
export interface ListCredentialsResponse {
    /**
     * @generated from protobuf field: repeated api.instance.CredentialInfo credentials = 1
     */
    credentials: CredentialInfo[];
}
/**
 * @generated from protobuf message api.instance.PeerConnFecStats
 */
export interface PeerConnFecStats {
    /**
     * @generated from protobuf field: bool active = 1
     */
    active: boolean;
    /**
     * @generated from protobuf field: uint64 tx_sources = 2
     */
    tx_sources: bigint;
    /**
     * @generated from protobuf field: uint64 tx_repairs = 3
     */
    tx_repairs: bigint;
    /**
     * @generated from protobuf field: uint64 tx_source_bytes = 4
     */
    tx_source_bytes: bigint;
    /**
     * @generated from protobuf field: uint64 tx_repair_bytes = 5
     */
    tx_repair_bytes: bigint;
    /**
     * @generated from protobuf field: uint64 rx_sources = 6
     */
    rx_sources: bigint;
    /**
     * @generated from protobuf field: uint64 rx_repairs = 7
     */
    rx_repairs: bigint;
    /**
     * @generated from protobuf field: uint64 recovered = 8
     */
    recovered: bigint;
    /**
     * @generated from protobuf field: uint64 duplicates = 9
     */
    duplicates: bigint;
    /**
     * @generated from protobuf field: uint64 invalid_packets = 10
     */
    invalid_packets: bigint;
}
/**
 * @generated from protobuf enum api.instance.TrustedKeySourcePb
 */
export declare enum TrustedKeySourcePb {
    /**
     * @generated from protobuf enum value: TRUSTED_KEY_SOURCE_PB_UNSPECIFIED = 0;
     */
    UNSPECIFIED = 0,
    /**
     * @generated from protobuf enum value: TRUSTED_KEY_SOURCE_PB_OSPF_NODE = 1;
     */
    OSPF_NODE = 1,
    /**
     * @generated from protobuf enum value: TRUSTED_KEY_SOURCE_PB_OSPF_CREDENTIAL = 2;
     */
    OSPF_CREDENTIAL = 2
}
/**
 * @generated from protobuf enum api.instance.ConnectorStatus
 */
export declare enum ConnectorStatus {
    /**
     * @generated from protobuf enum value: CONNECTED = 0;
     */
    CONNECTED = 0,
    /**
     * @generated from protobuf enum value: DISCONNECTED = 1;
     */
    DISCONNECTED = 1,
    /**
     * @generated from protobuf enum value: CONNECTING = 2;
     */
    CONNECTING = 2
}
/**
 * @generated from protobuf enum api.instance.VpnPortalClientState
 */
export declare enum VpnPortalClientState {
    /**
     * @generated from protobuf enum value: VPN_PORTAL_CLIENT_STATE_UNSPECIFIED = 0;
     */
    UNSPECIFIED = 0,
    /**
     * @generated from protobuf enum value: VPN_PORTAL_CLIENT_STATE_OFFLINE = 1;
     */
    OFFLINE = 1,
    /**
     * @generated from protobuf enum value: VPN_PORTAL_CLIENT_STATE_CONNECTING = 2;
     */
    CONNECTING = 2,
    /**
     * @generated from protobuf enum value: VPN_PORTAL_CLIENT_STATE_ONLINE = 3;
     */
    ONLINE = 3,
    /**
     * @generated from protobuf enum value: VPN_PORTAL_CLIENT_STATE_ERROR = 4;
     */
    ERROR = 4
}
/**
 * @generated from protobuf enum api.instance.TcpProxyEntryTransportType
 */
export declare enum TcpProxyEntryTransportType {
    /**
     * @generated from protobuf enum value: TCP = 0;
     */
    TCP = 0,
    /**
     * @generated from protobuf enum value: KCP = 1;
     */
    KCP = 1,
    /**
     * @generated from protobuf enum value: QUIC = 2;
     */
    QUIC = 2
}
/**
 * @generated from protobuf enum api.instance.TcpProxyEntryState
 */
export declare enum TcpProxyEntryState {
    /**
     * @generated from protobuf enum value: Unknown = 0;
     */
    Unknown = 0,
    /**
     * receive syn packet but not start connecting to dst
     *
     * @generated from protobuf enum value: SynReceived = 1;
     */
    SynReceived = 1,
    /**
     * connecting to dst
     *
     * @generated from protobuf enum value: ConnectingDst = 2;
     */
    ConnectingDst = 2,
    /**
     * connected to dst
     *
     * @generated from protobuf enum value: Connected = 3;
     */
    Connected = 3,
    /**
     * connection closed
     *
     * @generated from protobuf enum value: Closed = 4;
     */
    Closed = 4,
    /**
     * closing src
     *
     * @generated from protobuf enum value: ClosingSrc = 5;
     */
    ClosingSrc = 5,
    /**
     * closing dst
     *
     * @generated from protobuf enum value: ClosingDst = 6;
     */
    ClosingDst = 6
}
declare class InstanceIdentifier$Type extends MessageType<InstanceIdentifier> {
    constructor();
    create(value?: PartialMessage<InstanceIdentifier>): InstanceIdentifier;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: InstanceIdentifier): InstanceIdentifier;
    internalBinaryWrite(message: InstanceIdentifier, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.InstanceIdentifier
 */
export declare const InstanceIdentifier: InstanceIdentifier$Type;
declare class InstanceIdentifier_InstanceSelector$Type extends MessageType<InstanceIdentifier_InstanceSelector> {
    constructor();
    create(value?: PartialMessage<InstanceIdentifier_InstanceSelector>): InstanceIdentifier_InstanceSelector;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: InstanceIdentifier_InstanceSelector): InstanceIdentifier_InstanceSelector;
    internalBinaryWrite(message: InstanceIdentifier_InstanceSelector, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.InstanceIdentifier.InstanceSelector
 */
export declare const InstanceIdentifier_InstanceSelector: InstanceIdentifier_InstanceSelector$Type;
declare class Status$Type extends MessageType<Status> {
    constructor();
    create(value?: PartialMessage<Status>): Status;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Status): Status;
    internalBinaryWrite(message: Status, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.Status
 */
export declare const Status: Status$Type;
declare class PeerConnStats$Type extends MessageType<PeerConnStats> {
    constructor();
    create(value?: PartialMessage<PeerConnStats>): PeerConnStats;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerConnStats): PeerConnStats;
    internalBinaryWrite(message: PeerConnStats, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.PeerConnStats
 */
export declare const PeerConnStats: PeerConnStats$Type;
declare class PeerConnInfo$Type extends MessageType<PeerConnInfo> {
    constructor();
    create(value?: PartialMessage<PeerConnInfo>): PeerConnInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerConnInfo): PeerConnInfo;
    internalBinaryWrite(message: PeerConnInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.PeerConnInfo
 */
export declare const PeerConnInfo: PeerConnInfo$Type;
declare class PeerInfo$Type extends MessageType<PeerInfo> {
    constructor();
    create(value?: PartialMessage<PeerInfo>): PeerInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerInfo): PeerInfo;
    internalBinaryWrite(message: PeerInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.PeerInfo
 */
export declare const PeerInfo: PeerInfo$Type;
declare class ListPeerRequest$Type extends MessageType<ListPeerRequest> {
    constructor();
    create(value?: PartialMessage<ListPeerRequest>): ListPeerRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListPeerRequest): ListPeerRequest;
    internalBinaryWrite(message: ListPeerRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListPeerRequest
 */
export declare const ListPeerRequest: ListPeerRequest$Type;
declare class ListPeerResponse$Type extends MessageType<ListPeerResponse> {
    constructor();
    create(value?: PartialMessage<ListPeerResponse>): ListPeerResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListPeerResponse): ListPeerResponse;
    internalBinaryWrite(message: ListPeerResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListPeerResponse
 */
export declare const ListPeerResponse: ListPeerResponse$Type;
declare class Route$Type extends MessageType<Route> {
    constructor();
    create(value?: PartialMessage<Route>): Route;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Route): Route;
    internalBinaryWrite(message: Route, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.Route
 */
export declare const Route: Route$Type;
declare class PeerRoutePair$Type extends MessageType<PeerRoutePair> {
    constructor();
    create(value?: PartialMessage<PeerRoutePair>): PeerRoutePair;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerRoutePair): PeerRoutePair;
    internalBinaryWrite(message: PeerRoutePair, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.PeerRoutePair
 */
export declare const PeerRoutePair: PeerRoutePair$Type;
declare class NodeInfo$Type extends MessageType<NodeInfo> {
    constructor();
    create(value?: PartialMessage<NodeInfo>): NodeInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NodeInfo): NodeInfo;
    internalBinaryWrite(message: NodeInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.NodeInfo
 */
export declare const NodeInfo: NodeInfo$Type;
declare class ShowNodeInfoRequest$Type extends MessageType<ShowNodeInfoRequest> {
    constructor();
    create(value?: PartialMessage<ShowNodeInfoRequest>): ShowNodeInfoRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ShowNodeInfoRequest): ShowNodeInfoRequest;
    internalBinaryWrite(message: ShowNodeInfoRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ShowNodeInfoRequest
 */
export declare const ShowNodeInfoRequest: ShowNodeInfoRequest$Type;
declare class ShowNodeInfoResponse$Type extends MessageType<ShowNodeInfoResponse> {
    constructor();
    create(value?: PartialMessage<ShowNodeInfoResponse>): ShowNodeInfoResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ShowNodeInfoResponse): ShowNodeInfoResponse;
    internalBinaryWrite(message: ShowNodeInfoResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ShowNodeInfoResponse
 */
export declare const ShowNodeInfoResponse: ShowNodeInfoResponse$Type;
declare class PublicIpv6LeaseInfo$Type extends MessageType<PublicIpv6LeaseInfo> {
    constructor();
    create(value?: PartialMessage<PublicIpv6LeaseInfo>): PublicIpv6LeaseInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PublicIpv6LeaseInfo): PublicIpv6LeaseInfo;
    internalBinaryWrite(message: PublicIpv6LeaseInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.PublicIpv6LeaseInfo
 */
export declare const PublicIpv6LeaseInfo: PublicIpv6LeaseInfo$Type;
declare class ListPublicIpv6InfoRequest$Type extends MessageType<ListPublicIpv6InfoRequest> {
    constructor();
    create(value?: PartialMessage<ListPublicIpv6InfoRequest>): ListPublicIpv6InfoRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListPublicIpv6InfoRequest): ListPublicIpv6InfoRequest;
    internalBinaryWrite(message: ListPublicIpv6InfoRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListPublicIpv6InfoRequest
 */
export declare const ListPublicIpv6InfoRequest: ListPublicIpv6InfoRequest$Type;
declare class ListPublicIpv6InfoResponse$Type extends MessageType<ListPublicIpv6InfoResponse> {
    constructor();
    create(value?: PartialMessage<ListPublicIpv6InfoResponse>): ListPublicIpv6InfoResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListPublicIpv6InfoResponse): ListPublicIpv6InfoResponse;
    internalBinaryWrite(message: ListPublicIpv6InfoResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListPublicIpv6InfoResponse
 */
export declare const ListPublicIpv6InfoResponse: ListPublicIpv6InfoResponse$Type;
declare class ListRouteRequest$Type extends MessageType<ListRouteRequest> {
    constructor();
    create(value?: PartialMessage<ListRouteRequest>): ListRouteRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListRouteRequest): ListRouteRequest;
    internalBinaryWrite(message: ListRouteRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListRouteRequest
 */
export declare const ListRouteRequest: ListRouteRequest$Type;
declare class ListRouteResponse$Type extends MessageType<ListRouteResponse> {
    constructor();
    create(value?: PartialMessage<ListRouteResponse>): ListRouteResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListRouteResponse): ListRouteResponse;
    internalBinaryWrite(message: ListRouteResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListRouteResponse
 */
export declare const ListRouteResponse: ListRouteResponse$Type;
declare class DumpRouteRequest$Type extends MessageType<DumpRouteRequest> {
    constructor();
    create(value?: PartialMessage<DumpRouteRequest>): DumpRouteRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DumpRouteRequest): DumpRouteRequest;
    internalBinaryWrite(message: DumpRouteRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.DumpRouteRequest
 */
export declare const DumpRouteRequest: DumpRouteRequest$Type;
declare class DumpRouteResponse$Type extends MessageType<DumpRouteResponse> {
    constructor();
    create(value?: PartialMessage<DumpRouteResponse>): DumpRouteResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DumpRouteResponse): DumpRouteResponse;
    internalBinaryWrite(message: DumpRouteResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.DumpRouteResponse
 */
export declare const DumpRouteResponse: DumpRouteResponse$Type;
declare class ListForeignNetworkRequest$Type extends MessageType<ListForeignNetworkRequest> {
    constructor();
    create(value?: PartialMessage<ListForeignNetworkRequest>): ListForeignNetworkRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListForeignNetworkRequest): ListForeignNetworkRequest;
    internalBinaryWrite(message: ListForeignNetworkRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListForeignNetworkRequest
 */
export declare const ListForeignNetworkRequest: ListForeignNetworkRequest$Type;
declare class TrustedKeyInfoPb$Type extends MessageType<TrustedKeyInfoPb> {
    constructor();
    create(value?: PartialMessage<TrustedKeyInfoPb>): TrustedKeyInfoPb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TrustedKeyInfoPb): TrustedKeyInfoPb;
    internalBinaryWrite(message: TrustedKeyInfoPb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.TrustedKeyInfoPb
 */
export declare const TrustedKeyInfoPb: TrustedKeyInfoPb$Type;
declare class ForeignNetworkEntryPb$Type extends MessageType<ForeignNetworkEntryPb> {
    constructor();
    create(value?: PartialMessage<ForeignNetworkEntryPb>): ForeignNetworkEntryPb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ForeignNetworkEntryPb): ForeignNetworkEntryPb;
    internalBinaryWrite(message: ForeignNetworkEntryPb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ForeignNetworkEntryPb
 */
export declare const ForeignNetworkEntryPb: ForeignNetworkEntryPb$Type;
declare class ListForeignNetworkResponse$Type extends MessageType<ListForeignNetworkResponse> {
    constructor();
    create(value?: PartialMessage<ListForeignNetworkResponse>): ListForeignNetworkResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListForeignNetworkResponse): ListForeignNetworkResponse;
    private binaryReadMap1;
    internalBinaryWrite(message: ListForeignNetworkResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListForeignNetworkResponse
 */
export declare const ListForeignNetworkResponse: ListForeignNetworkResponse$Type;
declare class ListGlobalForeignNetworkRequest$Type extends MessageType<ListGlobalForeignNetworkRequest> {
    constructor();
    create(value?: PartialMessage<ListGlobalForeignNetworkRequest>): ListGlobalForeignNetworkRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListGlobalForeignNetworkRequest): ListGlobalForeignNetworkRequest;
    internalBinaryWrite(message: ListGlobalForeignNetworkRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListGlobalForeignNetworkRequest
 */
export declare const ListGlobalForeignNetworkRequest: ListGlobalForeignNetworkRequest$Type;
declare class ListGlobalForeignNetworkResponse$Type extends MessageType<ListGlobalForeignNetworkResponse> {
    constructor();
    create(value?: PartialMessage<ListGlobalForeignNetworkResponse>): ListGlobalForeignNetworkResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListGlobalForeignNetworkResponse): ListGlobalForeignNetworkResponse;
    private binaryReadMap1;
    internalBinaryWrite(message: ListGlobalForeignNetworkResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListGlobalForeignNetworkResponse
 */
export declare const ListGlobalForeignNetworkResponse: ListGlobalForeignNetworkResponse$Type;
declare class ListGlobalForeignNetworkResponse_OneForeignNetwork$Type extends MessageType<ListGlobalForeignNetworkResponse_OneForeignNetwork> {
    constructor();
    create(value?: PartialMessage<ListGlobalForeignNetworkResponse_OneForeignNetwork>): ListGlobalForeignNetworkResponse_OneForeignNetwork;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListGlobalForeignNetworkResponse_OneForeignNetwork): ListGlobalForeignNetworkResponse_OneForeignNetwork;
    internalBinaryWrite(message: ListGlobalForeignNetworkResponse_OneForeignNetwork, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListGlobalForeignNetworkResponse.OneForeignNetwork
 */
export declare const ListGlobalForeignNetworkResponse_OneForeignNetwork: ListGlobalForeignNetworkResponse_OneForeignNetwork$Type;
declare class ListGlobalForeignNetworkResponse_ForeignNetworks$Type extends MessageType<ListGlobalForeignNetworkResponse_ForeignNetworks> {
    constructor();
    create(value?: PartialMessage<ListGlobalForeignNetworkResponse_ForeignNetworks>): ListGlobalForeignNetworkResponse_ForeignNetworks;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListGlobalForeignNetworkResponse_ForeignNetworks): ListGlobalForeignNetworkResponse_ForeignNetworks;
    internalBinaryWrite(message: ListGlobalForeignNetworkResponse_ForeignNetworks, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListGlobalForeignNetworkResponse.ForeignNetworks
 */
export declare const ListGlobalForeignNetworkResponse_ForeignNetworks: ListGlobalForeignNetworkResponse_ForeignNetworks$Type;
declare class GetForeignNetworkSummaryRequest$Type extends MessageType<GetForeignNetworkSummaryRequest> {
    constructor();
    create(value?: PartialMessage<GetForeignNetworkSummaryRequest>): GetForeignNetworkSummaryRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetForeignNetworkSummaryRequest): GetForeignNetworkSummaryRequest;
    internalBinaryWrite(message: GetForeignNetworkSummaryRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetForeignNetworkSummaryRequest
 */
export declare const GetForeignNetworkSummaryRequest: GetForeignNetworkSummaryRequest$Type;
declare class GetForeignNetworkSummaryResponse$Type extends MessageType<GetForeignNetworkSummaryResponse> {
    constructor();
    create(value?: PartialMessage<GetForeignNetworkSummaryResponse>): GetForeignNetworkSummaryResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetForeignNetworkSummaryResponse): GetForeignNetworkSummaryResponse;
    internalBinaryWrite(message: GetForeignNetworkSummaryResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetForeignNetworkSummaryResponse
 */
export declare const GetForeignNetworkSummaryResponse: GetForeignNetworkSummaryResponse$Type;
declare class Connector$Type extends MessageType<Connector> {
    constructor();
    create(value?: PartialMessage<Connector>): Connector;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Connector): Connector;
    internalBinaryWrite(message: Connector, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.Connector
 */
export declare const Connector: Connector$Type;
declare class ListConnectorRequest$Type extends MessageType<ListConnectorRequest> {
    constructor();
    create(value?: PartialMessage<ListConnectorRequest>): ListConnectorRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListConnectorRequest): ListConnectorRequest;
    internalBinaryWrite(message: ListConnectorRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListConnectorRequest
 */
export declare const ListConnectorRequest: ListConnectorRequest$Type;
declare class ListConnectorResponse$Type extends MessageType<ListConnectorResponse> {
    constructor();
    create(value?: PartialMessage<ListConnectorResponse>): ListConnectorResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListConnectorResponse): ListConnectorResponse;
    internalBinaryWrite(message: ListConnectorResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListConnectorResponse
 */
export declare const ListConnectorResponse: ListConnectorResponse$Type;
declare class MappedListener$Type extends MessageType<MappedListener> {
    constructor();
    create(value?: PartialMessage<MappedListener>): MappedListener;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: MappedListener): MappedListener;
    internalBinaryWrite(message: MappedListener, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.MappedListener
 */
export declare const MappedListener: MappedListener$Type;
declare class ListMappedListenerRequest$Type extends MessageType<ListMappedListenerRequest> {
    constructor();
    create(value?: PartialMessage<ListMappedListenerRequest>): ListMappedListenerRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListMappedListenerRequest): ListMappedListenerRequest;
    internalBinaryWrite(message: ListMappedListenerRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListMappedListenerRequest
 */
export declare const ListMappedListenerRequest: ListMappedListenerRequest$Type;
declare class ListMappedListenerResponse$Type extends MessageType<ListMappedListenerResponse> {
    constructor();
    create(value?: PartialMessage<ListMappedListenerResponse>): ListMappedListenerResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListMappedListenerResponse): ListMappedListenerResponse;
    internalBinaryWrite(message: ListMappedListenerResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListMappedListenerResponse
 */
export declare const ListMappedListenerResponse: ListMappedListenerResponse$Type;
declare class VpnPortalClientInfo$Type extends MessageType<VpnPortalClientInfo> {
    constructor();
    create(value?: PartialMessage<VpnPortalClientInfo>): VpnPortalClientInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: VpnPortalClientInfo): VpnPortalClientInfo;
    internalBinaryWrite(message: VpnPortalClientInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.VpnPortalClientInfo
 */
export declare const VpnPortalClientInfo: VpnPortalClientInfo$Type;
declare class VpnPortalInfo$Type extends MessageType<VpnPortalInfo> {
    constructor();
    create(value?: PartialMessage<VpnPortalInfo>): VpnPortalInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: VpnPortalInfo): VpnPortalInfo;
    internalBinaryWrite(message: VpnPortalInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.VpnPortalInfo
 */
export declare const VpnPortalInfo: VpnPortalInfo$Type;
declare class GetVpnPortalInfoRequest$Type extends MessageType<GetVpnPortalInfoRequest> {
    constructor();
    create(value?: PartialMessage<GetVpnPortalInfoRequest>): GetVpnPortalInfoRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetVpnPortalInfoRequest): GetVpnPortalInfoRequest;
    internalBinaryWrite(message: GetVpnPortalInfoRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetVpnPortalInfoRequest
 */
export declare const GetVpnPortalInfoRequest: GetVpnPortalInfoRequest$Type;
declare class GetVpnPortalInfoResponse$Type extends MessageType<GetVpnPortalInfoResponse> {
    constructor();
    create(value?: PartialMessage<GetVpnPortalInfoResponse>): GetVpnPortalInfoResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetVpnPortalInfoResponse): GetVpnPortalInfoResponse;
    internalBinaryWrite(message: GetVpnPortalInfoResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetVpnPortalInfoResponse
 */
export declare const GetVpnPortalInfoResponse: GetVpnPortalInfoResponse$Type;
declare class TcpProxyEntry$Type extends MessageType<TcpProxyEntry> {
    constructor();
    create(value?: PartialMessage<TcpProxyEntry>): TcpProxyEntry;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TcpProxyEntry): TcpProxyEntry;
    internalBinaryWrite(message: TcpProxyEntry, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.TcpProxyEntry
 */
export declare const TcpProxyEntry: TcpProxyEntry$Type;
declare class ListTcpProxyEntryRequest$Type extends MessageType<ListTcpProxyEntryRequest> {
    constructor();
    create(value?: PartialMessage<ListTcpProxyEntryRequest>): ListTcpProxyEntryRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListTcpProxyEntryRequest): ListTcpProxyEntryRequest;
    internalBinaryWrite(message: ListTcpProxyEntryRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListTcpProxyEntryRequest
 */
export declare const ListTcpProxyEntryRequest: ListTcpProxyEntryRequest$Type;
declare class ListTcpProxyEntryResponse$Type extends MessageType<ListTcpProxyEntryResponse> {
    constructor();
    create(value?: PartialMessage<ListTcpProxyEntryResponse>): ListTcpProxyEntryResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListTcpProxyEntryResponse): ListTcpProxyEntryResponse;
    internalBinaryWrite(message: ListTcpProxyEntryResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListTcpProxyEntryResponse
 */
export declare const ListTcpProxyEntryResponse: ListTcpProxyEntryResponse$Type;
declare class GetAclStatsRequest$Type extends MessageType<GetAclStatsRequest> {
    constructor();
    create(value?: PartialMessage<GetAclStatsRequest>): GetAclStatsRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetAclStatsRequest): GetAclStatsRequest;
    internalBinaryWrite(message: GetAclStatsRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetAclStatsRequest
 */
export declare const GetAclStatsRequest: GetAclStatsRequest$Type;
declare class GetAclStatsResponse$Type extends MessageType<GetAclStatsResponse> {
    constructor();
    create(value?: PartialMessage<GetAclStatsResponse>): GetAclStatsResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetAclStatsResponse): GetAclStatsResponse;
    internalBinaryWrite(message: GetAclStatsResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetAclStatsResponse
 */
export declare const GetAclStatsResponse: GetAclStatsResponse$Type;
declare class GetWhitelistRequest$Type extends MessageType<GetWhitelistRequest> {
    constructor();
    create(value?: PartialMessage<GetWhitelistRequest>): GetWhitelistRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetWhitelistRequest): GetWhitelistRequest;
    internalBinaryWrite(message: GetWhitelistRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetWhitelistRequest
 */
export declare const GetWhitelistRequest: GetWhitelistRequest$Type;
declare class GetWhitelistResponse$Type extends MessageType<GetWhitelistResponse> {
    constructor();
    create(value?: PartialMessage<GetWhitelistResponse>): GetWhitelistResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetWhitelistResponse): GetWhitelistResponse;
    internalBinaryWrite(message: GetWhitelistResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetWhitelistResponse
 */
export declare const GetWhitelistResponse: GetWhitelistResponse$Type;
declare class ListPortForwardRequest$Type extends MessageType<ListPortForwardRequest> {
    constructor();
    create(value?: PartialMessage<ListPortForwardRequest>): ListPortForwardRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListPortForwardRequest): ListPortForwardRequest;
    internalBinaryWrite(message: ListPortForwardRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListPortForwardRequest
 */
export declare const ListPortForwardRequest: ListPortForwardRequest$Type;
declare class ListPortForwardResponse$Type extends MessageType<ListPortForwardResponse> {
    constructor();
    create(value?: PartialMessage<ListPortForwardResponse>): ListPortForwardResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListPortForwardResponse): ListPortForwardResponse;
    internalBinaryWrite(message: ListPortForwardResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListPortForwardResponse
 */
export declare const ListPortForwardResponse: ListPortForwardResponse$Type;
declare class MetricSnapshot$Type extends MessageType<MetricSnapshot> {
    constructor();
    create(value?: PartialMessage<MetricSnapshot>): MetricSnapshot;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: MetricSnapshot): MetricSnapshot;
    private binaryReadMap3;
    internalBinaryWrite(message: MetricSnapshot, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.MetricSnapshot
 */
export declare const MetricSnapshot: MetricSnapshot$Type;
declare class GetStatsRequest$Type extends MessageType<GetStatsRequest> {
    constructor();
    create(value?: PartialMessage<GetStatsRequest>): GetStatsRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetStatsRequest): GetStatsRequest;
    internalBinaryWrite(message: GetStatsRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetStatsRequest
 */
export declare const GetStatsRequest: GetStatsRequest$Type;
declare class GetStatsResponse$Type extends MessageType<GetStatsResponse> {
    constructor();
    create(value?: PartialMessage<GetStatsResponse>): GetStatsResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetStatsResponse): GetStatsResponse;
    internalBinaryWrite(message: GetStatsResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetStatsResponse
 */
export declare const GetStatsResponse: GetStatsResponse$Type;
declare class GetPrometheusStatsRequest$Type extends MessageType<GetPrometheusStatsRequest> {
    constructor();
    create(value?: PartialMessage<GetPrometheusStatsRequest>): GetPrometheusStatsRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetPrometheusStatsRequest): GetPrometheusStatsRequest;
    internalBinaryWrite(message: GetPrometheusStatsRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetPrometheusStatsRequest
 */
export declare const GetPrometheusStatsRequest: GetPrometheusStatsRequest$Type;
declare class GetPrometheusStatsResponse$Type extends MessageType<GetPrometheusStatsResponse> {
    constructor();
    create(value?: PartialMessage<GetPrometheusStatsResponse>): GetPrometheusStatsResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetPrometheusStatsResponse): GetPrometheusStatsResponse;
    internalBinaryWrite(message: GetPrometheusStatsResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GetPrometheusStatsResponse
 */
export declare const GetPrometheusStatsResponse: GetPrometheusStatsResponse$Type;
declare class GenerateCredentialRequest$Type extends MessageType<GenerateCredentialRequest> {
    constructor();
    create(value?: PartialMessage<GenerateCredentialRequest>): GenerateCredentialRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GenerateCredentialRequest): GenerateCredentialRequest;
    internalBinaryWrite(message: GenerateCredentialRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GenerateCredentialRequest
 */
export declare const GenerateCredentialRequest: GenerateCredentialRequest$Type;
declare class GenerateCredentialResponse$Type extends MessageType<GenerateCredentialResponse> {
    constructor();
    create(value?: PartialMessage<GenerateCredentialResponse>): GenerateCredentialResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GenerateCredentialResponse): GenerateCredentialResponse;
    internalBinaryWrite(message: GenerateCredentialResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.GenerateCredentialResponse
 */
export declare const GenerateCredentialResponse: GenerateCredentialResponse$Type;
declare class UpsertCredentialRequest$Type extends MessageType<UpsertCredentialRequest> {
    constructor();
    create(value?: PartialMessage<UpsertCredentialRequest>): UpsertCredentialRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: UpsertCredentialRequest): UpsertCredentialRequest;
    internalBinaryWrite(message: UpsertCredentialRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.UpsertCredentialRequest
 */
export declare const UpsertCredentialRequest: UpsertCredentialRequest$Type;
declare class UpsertCredentialResponse$Type extends MessageType<UpsertCredentialResponse> {
    constructor();
    create(value?: PartialMessage<UpsertCredentialResponse>): UpsertCredentialResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: UpsertCredentialResponse): UpsertCredentialResponse;
    internalBinaryWrite(message: UpsertCredentialResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.UpsertCredentialResponse
 */
export declare const UpsertCredentialResponse: UpsertCredentialResponse$Type;
declare class RevokeCredentialRequest$Type extends MessageType<RevokeCredentialRequest> {
    constructor();
    create(value?: PartialMessage<RevokeCredentialRequest>): RevokeCredentialRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RevokeCredentialRequest): RevokeCredentialRequest;
    internalBinaryWrite(message: RevokeCredentialRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.RevokeCredentialRequest
 */
export declare const RevokeCredentialRequest: RevokeCredentialRequest$Type;
declare class RevokeCredentialResponse$Type extends MessageType<RevokeCredentialResponse> {
    constructor();
    create(value?: PartialMessage<RevokeCredentialResponse>): RevokeCredentialResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RevokeCredentialResponse): RevokeCredentialResponse;
    internalBinaryWrite(message: RevokeCredentialResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.RevokeCredentialResponse
 */
export declare const RevokeCredentialResponse: RevokeCredentialResponse$Type;
declare class ListCredentialsRequest$Type extends MessageType<ListCredentialsRequest> {
    constructor();
    create(value?: PartialMessage<ListCredentialsRequest>): ListCredentialsRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListCredentialsRequest): ListCredentialsRequest;
    internalBinaryWrite(message: ListCredentialsRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListCredentialsRequest
 */
export declare const ListCredentialsRequest: ListCredentialsRequest$Type;
declare class CredentialInfo$Type extends MessageType<CredentialInfo> {
    constructor();
    create(value?: PartialMessage<CredentialInfo>): CredentialInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: CredentialInfo): CredentialInfo;
    internalBinaryWrite(message: CredentialInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.CredentialInfo
 */
export declare const CredentialInfo: CredentialInfo$Type;
declare class ListCredentialsResponse$Type extends MessageType<ListCredentialsResponse> {
    constructor();
    create(value?: PartialMessage<ListCredentialsResponse>): ListCredentialsResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ListCredentialsResponse): ListCredentialsResponse;
    internalBinaryWrite(message: ListCredentialsResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.ListCredentialsResponse
 */
export declare const ListCredentialsResponse: ListCredentialsResponse$Type;
declare class PeerConnFecStats$Type extends MessageType<PeerConnFecStats> {
    constructor();
    create(value?: PartialMessage<PeerConnFecStats>): PeerConnFecStats;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerConnFecStats): PeerConnFecStats;
    internalBinaryWrite(message: PeerConnFecStats, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message api.instance.PeerConnFecStats
 */
export declare const PeerConnFecStats: PeerConnFecStats$Type;
/**
 * @generated ServiceType for protobuf service api.instance.PeerManageRpc
 */
export declare const PeerManageRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.ConnectorManageRpc
 */
export declare const ConnectorManageRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.MappedListenerManageRpc
 */
export declare const MappedListenerManageRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.VpnPortalRpc
 */
export declare const VpnPortalRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.TcpProxyRpc
 */
export declare const TcpProxyRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.AclManageRpc
 */
export declare const AclManageRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.PortForwardManageRpc
 */
export declare const PortForwardManageRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.StatsRpc
 */
export declare const StatsRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service api.instance.CredentialManageRpc
 */
export declare const CredentialManageRpc: ServiceType;
export {};
