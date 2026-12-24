import { ServiceType } from '@protobuf-ts/runtime-rpc';
import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
import { SocketAddr, Url, Ipv6Addr, Ipv6Inet, PeerFeatureFlag, NatType, Ipv4Addr, UUID } from './common';
import { Timestamp } from './google/protobuf/timestamp';
/**
 * @generated from protobuf message peer_rpc.TrustedCredentialPubkey
 */
export interface TrustedCredentialPubkey {
    /**
     * @generated from protobuf field: bytes pubkey = 1
     */
    pubkey: Uint8Array;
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
}
/**
 * @generated from protobuf message peer_rpc.TrustedCredentialPubkeyProof
 */
export interface TrustedCredentialPubkeyProof {
    /**
     * @generated from protobuf field: peer_rpc.TrustedCredentialPubkey credential = 1
     */
    credential?: TrustedCredentialPubkey;
    /**
     * @generated from protobuf field: bytes credential_hmac = 2
     */
    credential_hmac: Uint8Array;
}
/**
 * @generated from protobuf message peer_rpc.RoutePeerInfo
 */
export interface RoutePeerInfo {
    /**
     * means next hop in route table.
     *
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.UUID inst_id = 2
     */
    inst_id?: UUID;
    /**
     * @generated from protobuf field: uint32 cost = 3
     */
    cost: number;
    /**
     * @generated from protobuf field: optional common.Ipv4Addr ipv4_addr = 4
     */
    ipv4_addr?: Ipv4Addr;
    /**
     * @generated from protobuf field: repeated string proxy_cidrs = 5
     */
    proxy_cidrs: string[];
    /**
     * @generated from protobuf field: optional string hostname = 6
     */
    hostname?: string;
    /**
     * @generated from protobuf field: common.NatType udp_nat_type = 7
     */
    udp_nat_type: NatType;
    /**
     * @generated from protobuf field: google.protobuf.Timestamp last_update = 8
     */
    last_update?: Timestamp;
    /**
     * @generated from protobuf field: uint32 version = 9
     */
    version: number;
    /**
     * @generated from protobuf field: string easytier_version = 10
     */
    easytier_version: string;
    /**
     * @generated from protobuf field: common.PeerFeatureFlag feature_flag = 11
     */
    feature_flag?: PeerFeatureFlag;
    /**
     * @generated from protobuf field: uint64 peer_route_id = 12
     */
    peer_route_id: bigint;
    /**
     * @generated from protobuf field: uint32 network_length = 13
     */
    network_length: number;
    /**
     * @deprecated
     * @generated from protobuf field: optional uint32 quic_port = 14 [deprecated = true]
     */
    quic_port?: number;
    /**
     * @generated from protobuf field: optional common.Ipv6Inet ipv6_addr = 15
     */
    ipv6_addr?: Ipv6Inet;
    /**
     * @generated from protobuf field: repeated peer_rpc.PeerGroupInfo groups = 16
     */
    groups: PeerGroupInfo[];
    /**
     * @generated from protobuf field: common.NatType tcp_nat_type = 17
     */
    tcp_nat_type: NatType;
    /**
     * @generated from protobuf field: bytes noise_static_pubkey = 18
     */
    noise_static_pubkey: Uint8Array;
    /**
     * Trusted credential public keys published by admin nodes (holding network_secret)
     *
     * @generated from protobuf field: repeated peer_rpc.TrustedCredentialPubkeyProof trusted_credential_pubkeys = 19
     */
    trusted_credential_pubkeys: TrustedCredentialPubkeyProof[];
    /**
     * @generated from protobuf field: optional common.Ipv6Inet ipv6_public_addr_prefix = 22
     */
    ipv6_public_addr_prefix?: Ipv6Inet;
    /**
     * @generated from protobuf field: optional common.Ipv6Inet ipv6_public_addr_lease = 24
     */
    ipv6_public_addr_lease?: Ipv6Inet;
}
/**
 * @generated from protobuf message peer_rpc.PeerIdVersion
 */
export interface PeerIdVersion {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: uint32 version = 2
     */
    version: number;
}
/**
 * @generated from protobuf message peer_rpc.RouteConnBitmap
 */
export interface RouteConnBitmap {
    /**
     * @generated from protobuf field: repeated peer_rpc.PeerIdVersion peer_ids = 1
     */
    peer_ids: PeerIdVersion[];
    /**
     * @generated from protobuf field: bytes bitmap = 2
     */
    bitmap: Uint8Array;
}
/**
 * @generated from protobuf message peer_rpc.RouteConnPeerList
 */
export interface RouteConnPeerList {
    /**
     * @generated from protobuf field: repeated peer_rpc.RouteConnPeerList.PeerConnInfo peer_conn_infos = 1
     */
    peer_conn_infos: RouteConnPeerList_PeerConnInfo[];
}
/**
 * @generated from protobuf message peer_rpc.RouteConnPeerList.PeerConnInfo
 */
export interface RouteConnPeerList_PeerConnInfo {
    /**
     * @generated from protobuf field: peer_rpc.PeerIdVersion peer_id = 1
     */
    peer_id?: PeerIdVersion;
    /**
     * @generated from protobuf field: repeated uint32 connected_peer_ids = 2
     */
    connected_peer_ids: number[];
}
/**
 * @generated from protobuf message peer_rpc.RoutePeerInfos
 */
export interface RoutePeerInfos {
    /**
     * @generated from protobuf field: repeated peer_rpc.RoutePeerInfo items = 1
     */
    items: RoutePeerInfo[];
}
/**
 * @generated from protobuf message peer_rpc.ForeignNetworkRouteInfoKey
 */
export interface ForeignNetworkRouteInfoKey {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: string network_name = 2
     */
    network_name: string;
}
/**
 * @generated from protobuf message peer_rpc.ForeignNetworkRouteInfoEntry
 */
export interface ForeignNetworkRouteInfoEntry {
    /**
     * @generated from protobuf field: repeated uint32 foreign_peer_ids = 1
     */
    foreign_peer_ids: number[];
    /**
     * @generated from protobuf field: google.protobuf.Timestamp last_update = 2
     */
    last_update?: Timestamp;
    /**
     * @generated from protobuf field: uint32 version = 3
     */
    version: number;
    /**
     * @generated from protobuf field: bytes network_secret_digest = 4
     */
    network_secret_digest: Uint8Array;
    /**
     * @generated from protobuf field: uint32 my_peer_id_for_this_network = 5
     */
    my_peer_id_for_this_network: number;
}
/**
 * @generated from protobuf message peer_rpc.RouteForeignNetworkInfos
 */
export interface RouteForeignNetworkInfos {
    /**
     * @generated from protobuf field: repeated peer_rpc.RouteForeignNetworkInfos.Info infos = 1
     */
    infos: RouteForeignNetworkInfos_Info[];
}
/**
 * @generated from protobuf message peer_rpc.RouteForeignNetworkInfos.Info
 */
export interface RouteForeignNetworkInfos_Info {
    /**
     * @generated from protobuf field: peer_rpc.ForeignNetworkRouteInfoKey key = 1
     */
    key?: ForeignNetworkRouteInfoKey;
    /**
     * @generated from protobuf field: peer_rpc.ForeignNetworkRouteInfoEntry value = 2
     */
    value?: ForeignNetworkRouteInfoEntry;
}
/**
 * @generated from protobuf message peer_rpc.RouteForeignNetworkSummary
 */
export interface RouteForeignNetworkSummary {
    /**
     * @generated from protobuf field: map<uint32, peer_rpc.RouteForeignNetworkSummary.Info> info_map = 1
     */
    info_map: {
        [key: number]: RouteForeignNetworkSummary_Info;
    };
}
/**
 * @generated from protobuf message peer_rpc.RouteForeignNetworkSummary.Info
 */
export interface RouteForeignNetworkSummary_Info {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: uint32 network_count = 2
     */
    network_count: number;
    /**
     * @generated from protobuf field: uint32 peer_count = 3
     */
    peer_count: number;
}
/**
 * @generated from protobuf message peer_rpc.PeerGroupInfo
 */
export interface PeerGroupInfo {
    /**
     * @generated from protobuf field: string group_name = 1
     */
    group_name: string;
    /**
     * @generated from protobuf field: bytes group_proof = 2
     */
    group_proof: Uint8Array;
}
/**
 * @generated from protobuf message peer_rpc.SyncRouteInfoRequest
 */
export interface SyncRouteInfoRequest {
    /**
     * @generated from protobuf field: uint32 my_peer_id = 1
     */
    my_peer_id: number;
    /**
     * @generated from protobuf field: uint64 my_session_id = 2
     */
    my_session_id: bigint;
    /**
     * @generated from protobuf field: bool is_initiator = 3
     */
    is_initiator: boolean;
    /**
     * @generated from protobuf field: peer_rpc.RoutePeerInfos peer_infos = 4
     */
    peer_infos?: RoutePeerInfos;
    /**
     * @generated from protobuf oneof: conn_info
     */
    conn_info: {
        oneofKind: "conn_bitmap";
        /**
         * @generated from protobuf field: peer_rpc.RouteConnBitmap conn_bitmap = 5
         */
        conn_bitmap: RouteConnBitmap;
    } | {
        oneofKind: "conn_peer_list";
        /**
         * @generated from protobuf field: peer_rpc.RouteConnPeerList conn_peer_list = 7
         */
        conn_peer_list: RouteConnPeerList;
    } | {
        oneofKind: undefined;
    };
    /**
     * @generated from protobuf field: peer_rpc.RouteForeignNetworkInfos foreign_network_infos = 6
     */
    foreign_network_infos?: RouteForeignNetworkInfos;
}
/**
 * @generated from protobuf message peer_rpc.SyncRouteInfoResponse
 */
export interface SyncRouteInfoResponse {
    /**
     * @generated from protobuf field: bool is_initiator = 1
     */
    is_initiator: boolean;
    /**
     * @generated from protobuf field: uint64 session_id = 2
     */
    session_id: bigint;
    /**
     * @generated from protobuf field: optional peer_rpc.SyncRouteInfoError error = 3
     */
    error?: SyncRouteInfoError;
    /**
     * Missing data for peers referenced by accepted topology. Empty in steady state.
     *
     * @generated from protobuf field: repeated uint32 missing_peer_ids = 4
     */
    missing_peer_ids: number[];
    /**
     * @generated from protobuf field: repeated uint32 missing_conn_peer_ids = 5
     */
    missing_conn_peer_ids: number[];
}
/**
 * @generated from protobuf message peer_rpc.AcquireIpv6PublicAddrLeaseRequest
 */
export interface AcquireIpv6PublicAddrLeaseRequest {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.UUID inst_id = 2
     */
    inst_id?: UUID;
}
/**
 * @generated from protobuf message peer_rpc.RenewIpv6PublicAddrLeaseRequest
 */
export interface RenewIpv6PublicAddrLeaseRequest {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.UUID inst_id = 2
     */
    inst_id?: UUID;
    /**
     * @generated from protobuf field: common.Ipv6Inet leased_addr = 3
     */
    leased_addr?: Ipv6Inet;
}
/**
 * @generated from protobuf message peer_rpc.ReleaseIpv6PublicAddrLeaseRequest
 */
export interface ReleaseIpv6PublicAddrLeaseRequest {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.UUID inst_id = 2
     */
    inst_id?: UUID;
}
/**
 * @generated from protobuf message peer_rpc.GetIpv6PublicAddrLeaseRequest
 */
export interface GetIpv6PublicAddrLeaseRequest {
    /**
     * @generated from protobuf field: uint32 peer_id = 1
     */
    peer_id: number;
    /**
     * @generated from protobuf field: common.UUID inst_id = 2
     */
    inst_id?: UUID;
}
/**
 * @generated from protobuf message peer_rpc.Ipv6PublicAddrLeaseReply
 */
export interface Ipv6PublicAddrLeaseReply {
    /**
     * @generated from protobuf field: uint32 provider_peer_id = 1
     */
    provider_peer_id: number;
    /**
     * @generated from protobuf field: common.UUID provider_inst_id = 2
     */
    provider_inst_id?: UUID;
    /**
     * @generated from protobuf field: common.Ipv6Inet provider_prefix = 3
     */
    provider_prefix?: Ipv6Inet;
    /**
     * @generated from protobuf field: common.Ipv6Inet leased_addr = 4
     */
    leased_addr?: Ipv6Inet;
    /**
     * @generated from protobuf field: google.protobuf.Timestamp valid_until = 5
     */
    valid_until?: Timestamp;
    /**
     * @generated from protobuf field: bool reused = 6
     */
    reused: boolean;
    /**
     * @generated from protobuf field: optional string error_msg = 7
     */
    error_msg?: string;
}
/**
 * @generated from protobuf message peer_rpc.GetIpListRequest
 */
export interface GetIpListRequest {
}
/**
 * @generated from protobuf message peer_rpc.GetIpListResponse
 */
export interface GetIpListResponse {
    /**
     * @generated from protobuf field: common.Ipv4Addr public_ipv4 = 1
     */
    public_ipv4?: Ipv4Addr;
    /**
     * @generated from protobuf field: repeated common.Ipv4Addr interface_ipv4s = 2
     */
    interface_ipv4s: Ipv4Addr[];
    /**
     * @generated from protobuf field: common.Ipv6Addr public_ipv6 = 3
     */
    public_ipv6?: Ipv6Addr;
    /**
     * @generated from protobuf field: repeated common.Ipv6Addr interface_ipv6s = 4
     */
    interface_ipv6s: Ipv6Addr[];
    /**
     * @generated from protobuf field: repeated common.Url listeners = 5
     */
    listeners: Url[];
}
/**
 * @generated from protobuf message peer_rpc.SendUdpHolePunchPacketRequest
 */
export interface SendUdpHolePunchPacketRequest {
    /**
     * @generated from protobuf field: common.SocketAddr connector_addr = 1
     */
    connector_addr?: SocketAddr;
    /**
     * @generated from protobuf field: uint32 listener_port = 2
     */
    listener_port: number;
    /**
     * @generated from protobuf field: common.Ipv6Addr preferred_src_ipv6 = 3
     */
    preferred_src_ipv6?: Ipv6Addr;
    /**
     * @generated from protobuf field: repeated common.SocketAddr connector_addrs = 4
     */
    connector_addrs: SocketAddr[];
}
/**
 * @generated from protobuf message peer_rpc.SelectPunchListenerRequest
 */
export interface SelectPunchListenerRequest {
    /**
     * @generated from protobuf field: bool force_new = 1
     */
    force_new: boolean;
    /**
     * @generated from protobuf field: bool prefer_port_mapping = 2
     */
    prefer_port_mapping: boolean;
    /**
     * Register source observation before returning the listener address.
     *
     * @generated from protobuf field: optional uint32 transaction_id = 3
     */
    transaction_id?: number;
}
/**
 * @generated from protobuf message peer_rpc.SelectPunchListenerResponse
 */
export interface SelectPunchListenerResponse {
    /**
     * @generated from protobuf field: common.SocketAddr listener_mapped_addr = 1
     */
    listener_mapped_addr?: SocketAddr;
    /**
     * Echoed only after source observation is registered; absent on older peers.
     *
     * @generated from protobuf field: optional uint32 transaction_id = 2
     */
    transaction_id?: number;
}
/**
 * @generated from protobuf message peer_rpc.SendPunchPacketConeRequest
 */
export interface SendPunchPacketConeRequest {
    /**
     * @generated from protobuf field: common.SocketAddr listener_mapped_addr = 1
     */
    listener_mapped_addr?: SocketAddr;
    /**
     * @generated from protobuf field: common.SocketAddr dest_addr = 2
     */
    dest_addr?: SocketAddr;
    /**
     * @generated from protobuf field: uint32 transaction_id = 3
     */
    transaction_id: number;
    /**
     * send this many packets in a batch
     *
     * @generated from protobuf field: uint32 packet_count_per_batch = 4
     */
    packet_count_per_batch: number;
    /**
     * send total this batch count, total packet count = packet_batch_size * packet_batch_count
     *
     * @generated from protobuf field: uint32 packet_batch_count = 5
     */
    packet_batch_count: number;
    /**
     * interval between each batch
     *
     * @generated from protobuf field: uint32 packet_interval_ms = 6
     */
    packet_interval_ms: number;
}
/**
 * @generated from protobuf message peer_rpc.SendPunchPacketHardSymRequest
 */
export interface SendPunchPacketHardSymRequest {
    /**
     * @generated from protobuf field: common.SocketAddr listener_mapped_addr = 1
     */
    listener_mapped_addr?: SocketAddr;
    /**
     * @generated from protobuf field: repeated common.Ipv4Addr public_ips = 2
     */
    public_ips: Ipv4Addr[];
    /**
     * @generated from protobuf field: uint32 transaction_id = 3
     */
    transaction_id: number;
    /**
     * @generated from protobuf field: uint32 port_index = 4
     */
    port_index: number;
    /**
     * @generated from protobuf field: uint32 round = 5
     */
    round: number;
}
/**
 * @generated from protobuf message peer_rpc.SendPunchPacketHardSymResponse
 */
export interface SendPunchPacketHardSymResponse {
    /**
     * @generated from protobuf field: uint32 next_port_index = 1
     */
    next_port_index: number;
}
/**
 * @generated from protobuf message peer_rpc.SendPunchPacketEasySymRequest
 */
export interface SendPunchPacketEasySymRequest {
    /**
     * @generated from protobuf field: common.SocketAddr listener_mapped_addr = 1
     */
    listener_mapped_addr?: SocketAddr;
    /**
     * @generated from protobuf field: repeated common.Ipv4Addr public_ips = 2
     */
    public_ips: Ipv4Addr[];
    /**
     * @generated from protobuf field: uint32 transaction_id = 3
     */
    transaction_id: number;
    /**
     * @generated from protobuf field: uint32 base_port_num = 4
     */
    base_port_num: number;
    /**
     * @generated from protobuf field: uint32 max_port_num = 5
     */
    max_port_num: number;
    /**
     * @generated from protobuf field: bool is_incremental = 6
     */
    is_incremental: boolean;
}
/**
 * @generated from protobuf message peer_rpc.SendPunchPacketBothEasySymRequest
 */
export interface SendPunchPacketBothEasySymRequest {
    /**
     * @generated from protobuf field: uint32 udp_socket_count = 1
     */
    udp_socket_count: number;
    /**
     * @generated from protobuf field: common.Ipv4Addr public_ip = 2
     */
    public_ip?: Ipv4Addr;
    /**
     * @generated from protobuf field: uint32 transaction_id = 3
     */
    transaction_id: number;
    /**
     * @generated from protobuf field: uint32 dst_port_num = 4
     */
    dst_port_num: number;
    /**
     * @generated from protobuf field: uint32 wait_time_ms = 5
     */
    wait_time_ms: number;
}
/**
 * @generated from protobuf message peer_rpc.SendPunchPacketBothEasySymResponse
 */
export interface SendPunchPacketBothEasySymResponse {
    /**
     * is doing punch with other peer
     *
     * @generated from protobuf field: bool is_busy = 1
     */
    is_busy: boolean;
    /**
     * @generated from protobuf field: common.SocketAddr base_mapped_addr = 2
     */
    base_mapped_addr?: SocketAddr;
}
/**
 * @generated from protobuf message peer_rpc.TcpHolePunchRequest
 */
export interface TcpHolePunchRequest {
    /**
     * @generated from protobuf field: common.SocketAddr connector_mapped_addr = 1
     */
    connector_mapped_addr?: SocketAddr;
}
/**
 * @generated from protobuf message peer_rpc.TcpHolePunchResponse
 */
export interface TcpHolePunchResponse {
    /**
     * @generated from protobuf field: common.SocketAddr listener_mapped_addr = 1
     */
    listener_mapped_addr?: SocketAddr;
}
/**
 * @generated from protobuf message peer_rpc.DirectConnectedPeerInfo
 */
export interface DirectConnectedPeerInfo {
    /**
     * @generated from protobuf field: int32 latency_ms = 1
     */
    latency_ms: number;
}
/**
 * @generated from protobuf message peer_rpc.PeerInfoForGlobalMap
 */
export interface PeerInfoForGlobalMap {
    /**
     * @generated from protobuf field: map<uint32, peer_rpc.DirectConnectedPeerInfo> direct_peers = 1
     */
    direct_peers: {
        [key: number]: DirectConnectedPeerInfo;
    };
}
/**
 * @generated from protobuf message peer_rpc.ReportPeersRequest
 */
export interface ReportPeersRequest {
    /**
     * @generated from protobuf field: uint32 my_peer_id = 1
     */
    my_peer_id: number;
    /**
     * @generated from protobuf field: peer_rpc.PeerInfoForGlobalMap peer_infos = 2
     */
    peer_infos?: PeerInfoForGlobalMap;
}
/**
 * @generated from protobuf message peer_rpc.ReportPeersResponse
 */
export interface ReportPeersResponse {
}
/**
 * @generated from protobuf message peer_rpc.GlobalPeerMap
 */
export interface GlobalPeerMap {
    /**
     * @generated from protobuf field: map<uint32, peer_rpc.PeerInfoForGlobalMap> map = 1
     */
    map: {
        [key: number]: PeerInfoForGlobalMap;
    };
}
/**
 * @generated from protobuf message peer_rpc.GetGlobalPeerMapRequest
 */
export interface GetGlobalPeerMapRequest {
    /**
     * @generated from protobuf field: uint64 digest = 1
     */
    digest: bigint;
}
/**
 * @generated from protobuf message peer_rpc.GetGlobalPeerMapResponse
 */
export interface GetGlobalPeerMapResponse {
    /**
     * @generated from protobuf field: map<uint32, peer_rpc.PeerInfoForGlobalMap> global_peer_map = 1
     */
    global_peer_map: {
        [key: number]: PeerInfoForGlobalMap;
    };
    /**
     * @generated from protobuf field: optional uint64 digest = 2
     */
    digest?: bigint;
}
/**
 * @generated from protobuf message peer_rpc.HandshakeRequest
 */
export interface HandshakeRequest {
    /**
     * @generated from protobuf field: uint32 magic = 1
     */
    magic: number;
    /**
     * @generated from protobuf field: uint32 my_peer_id = 2
     */
    my_peer_id: number;
    /**
     * @generated from protobuf field: uint32 version = 3
     */
    version: number;
    /**
     * @generated from protobuf field: repeated string features = 4
     */
    features: string[];
    /**
     * @generated from protobuf field: string network_name = 5
     */
    network_name: string;
    /**
     * @generated from protobuf field: bytes network_secret_digest = 6
     */
    network_secret_digest: Uint8Array;
}
/**
 * @generated from protobuf message peer_rpc.KcpConnData
 */
export interface KcpConnData {
    /**
     * @generated from protobuf field: common.SocketAddr src = 1
     */
    src?: SocketAddr;
    /**
     * @generated from protobuf field: common.SocketAddr dst = 4
     */
    dst?: SocketAddr;
}
/**
 * @generated from protobuf message peer_rpc.PeerConnNoiseMsg1Pb
 */
export interface PeerConnNoiseMsg1Pb {
    /**
     * @generated from protobuf field: uint32 version = 1
     */
    version: number;
    /**
     * @generated from protobuf field: string a_network_name = 2
     */
    a_network_name: string;
    /**
     * @generated from protobuf field: optional uint32 a_session_generation = 3
     */
    a_session_generation?: number;
    /**
     * @generated from protobuf field: common.UUID a_conn_id = 4
     */
    a_conn_id?: UUID;
    /**
     * @generated from protobuf field: string client_encryption_algorithm = 5
     */
    client_encryption_algorithm: string;
    /**
     * @generated from protobuf field: repeated string features = 6
     */
    features: string[];
}
/**
 * @generated from protobuf message peer_rpc.PeerConnNoiseMsg2Pb
 */
export interface PeerConnNoiseMsg2Pb {
    /**
     * @generated from protobuf field: string b_network_name = 1
     */
    b_network_name: string;
    /**
     * @generated from protobuf field: uint32 role_hint = 2
     */
    role_hint: number;
    /**
     * @generated from protobuf field: peer_rpc.PeerConnSessionActionPb action = 3
     */
    action: PeerConnSessionActionPb;
    /**
     * @generated from protobuf field: uint32 b_session_generation = 4
     */
    b_session_generation: number;
    /**
     * @generated from protobuf field: optional bytes root_key_32 = 5
     */
    root_key_32?: Uint8Array;
    /**
     * @generated from protobuf field: uint32 initial_epoch = 6
     */
    initial_epoch: number;
    /**
     * @generated from protobuf field: common.UUID b_conn_id = 7
     */
    b_conn_id?: UUID;
    /**
     * @generated from protobuf field: common.UUID a_conn_id_echo = 8
     */
    a_conn_id_echo?: UUID;
    /**
     * @generated from protobuf field: optional bytes secret_proof_32 = 9
     */
    secret_proof_32?: Uint8Array;
    /**
     * @generated from protobuf field: string server_encryption_algorithm = 10
     */
    server_encryption_algorithm: string;
    /**
     * @generated from protobuf field: repeated string features = 11
     */
    features: string[];
}
/**
 * @generated from protobuf message peer_rpc.RelayNoiseMsg1Pb
 */
export interface RelayNoiseMsg1Pb {
    /**
     * @generated from protobuf field: uint32 version = 1
     */
    version: number;
    /**
     * @generated from protobuf field: optional uint32 a_session_generation = 3
     */
    a_session_generation?: number;
    /**
     * @generated from protobuf field: common.UUID a_conn_id = 4
     */
    a_conn_id?: UUID;
    /**
     * @generated from protobuf field: string client_encryption_algorithm = 5
     */
    client_encryption_algorithm: string;
}
/**
 * @generated from protobuf message peer_rpc.RelayNoiseMsg2Pb
 */
export interface RelayNoiseMsg2Pb {
    /**
     * @generated from protobuf field: peer_rpc.PeerConnSessionActionPb action = 3
     */
    action: PeerConnSessionActionPb;
    /**
     * @generated from protobuf field: uint32 b_session_generation = 4
     */
    b_session_generation: number;
    /**
     * @generated from protobuf field: optional bytes root_key_32 = 5
     */
    root_key_32?: Uint8Array;
    /**
     * @generated from protobuf field: uint32 initial_epoch = 6
     */
    initial_epoch: number;
    /**
     * @generated from protobuf field: common.UUID b_conn_id = 7
     */
    b_conn_id?: UUID;
    /**
     * @generated from protobuf field: common.UUID a_conn_id_echo = 8
     */
    a_conn_id_echo?: UUID;
    /**
     * @generated from protobuf field: string server_encryption_algorithm = 10
     */
    server_encryption_algorithm: string;
}
/**
 * @generated from protobuf message peer_rpc.PeerConnNoiseMsg3Pb
 */
export interface PeerConnNoiseMsg3Pb {
    /**
     * @generated from protobuf field: common.UUID a_conn_id_echo = 1
     */
    a_conn_id_echo?: UUID;
    /**
     * @generated from protobuf field: common.UUID b_conn_id_echo = 2
     */
    b_conn_id_echo?: UUID;
    /**
     * @generated from protobuf field: optional bytes secret_proof_32 = 3
     */
    secret_proof_32?: Uint8Array;
    /**
     * @generated from protobuf field: bytes secret_digest = 4
     */
    secret_digest: Uint8Array;
}
/**
 * @generated from protobuf enum peer_rpc.SyncRouteInfoError
 */
export declare enum SyncRouteInfoError {
    /**
     * @generated from protobuf enum value: DuplicatePeerId = 0;
     */
    DuplicatePeerId = 0,
    /**
     * @generated from protobuf enum value: Stopped = 1;
     */
    Stopped = 1
}
/**
 * @generated from protobuf enum peer_rpc.SecureAuthLevel
 */
export declare enum SecureAuthLevel {
    /**
     * @generated from protobuf enum value: None = 0;
     */
    None = 0,
    /**
     * @generated from protobuf enum value: EncryptedUnauthenticated = 1;
     */
    EncryptedUnauthenticated = 1,
    /**
     * @generated from protobuf enum value: PeerVerified = 2;
     */
    PeerVerified = 2,
    /**
     * @generated from protobuf enum value: NetworkSecretConfirmed = 3;
     */
    NetworkSecretConfirmed = 3
}
/**
 * @generated from protobuf enum peer_rpc.PeerIdentityType
 */
export declare enum PeerIdentityType {
    /**
     * @generated from protobuf enum value: Admin = 0;
     */
    Admin = 0,
    /**
     * @generated from protobuf enum value: Credential = 1;
     */
    Credential = 1,
    /**
     * @generated from protobuf enum value: SharedNode = 2;
     */
    SharedNode = 2
}
/**
 * @generated from protobuf enum peer_rpc.PeerConnSessionActionPb
 */
export declare enum PeerConnSessionActionPb {
    /**
     * @generated from protobuf enum value: Join = 0;
     */
    Join = 0,
    /**
     * @generated from protobuf enum value: Sync = 1;
     */
    Sync = 1,
    /**
     * @generated from protobuf enum value: Create = 2;
     */
    Create = 2
}
declare class TrustedCredentialPubkey$Type extends MessageType<TrustedCredentialPubkey> {
    constructor();
    create(value?: PartialMessage<TrustedCredentialPubkey>): TrustedCredentialPubkey;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TrustedCredentialPubkey): TrustedCredentialPubkey;
    internalBinaryWrite(message: TrustedCredentialPubkey, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.TrustedCredentialPubkey
 */
export declare const TrustedCredentialPubkey: TrustedCredentialPubkey$Type;
declare class TrustedCredentialPubkeyProof$Type extends MessageType<TrustedCredentialPubkeyProof> {
    constructor();
    create(value?: PartialMessage<TrustedCredentialPubkeyProof>): TrustedCredentialPubkeyProof;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TrustedCredentialPubkeyProof): TrustedCredentialPubkeyProof;
    internalBinaryWrite(message: TrustedCredentialPubkeyProof, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.TrustedCredentialPubkeyProof
 */
export declare const TrustedCredentialPubkeyProof: TrustedCredentialPubkeyProof$Type;
declare class RoutePeerInfo$Type extends MessageType<RoutePeerInfo> {
    constructor();
    create(value?: PartialMessage<RoutePeerInfo>): RoutePeerInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RoutePeerInfo): RoutePeerInfo;
    internalBinaryWrite(message: RoutePeerInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RoutePeerInfo
 */
export declare const RoutePeerInfo: RoutePeerInfo$Type;
declare class PeerIdVersion$Type extends MessageType<PeerIdVersion> {
    constructor();
    create(value?: PartialMessage<PeerIdVersion>): PeerIdVersion;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerIdVersion): PeerIdVersion;
    internalBinaryWrite(message: PeerIdVersion, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.PeerIdVersion
 */
export declare const PeerIdVersion: PeerIdVersion$Type;
declare class RouteConnBitmap$Type extends MessageType<RouteConnBitmap> {
    constructor();
    create(value?: PartialMessage<RouteConnBitmap>): RouteConnBitmap;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteConnBitmap): RouteConnBitmap;
    internalBinaryWrite(message: RouteConnBitmap, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteConnBitmap
 */
export declare const RouteConnBitmap: RouteConnBitmap$Type;
declare class RouteConnPeerList$Type extends MessageType<RouteConnPeerList> {
    constructor();
    create(value?: PartialMessage<RouteConnPeerList>): RouteConnPeerList;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteConnPeerList): RouteConnPeerList;
    internalBinaryWrite(message: RouteConnPeerList, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteConnPeerList
 */
export declare const RouteConnPeerList: RouteConnPeerList$Type;
declare class RouteConnPeerList_PeerConnInfo$Type extends MessageType<RouteConnPeerList_PeerConnInfo> {
    constructor();
    create(value?: PartialMessage<RouteConnPeerList_PeerConnInfo>): RouteConnPeerList_PeerConnInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteConnPeerList_PeerConnInfo): RouteConnPeerList_PeerConnInfo;
    internalBinaryWrite(message: RouteConnPeerList_PeerConnInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteConnPeerList.PeerConnInfo
 */
export declare const RouteConnPeerList_PeerConnInfo: RouteConnPeerList_PeerConnInfo$Type;
declare class RoutePeerInfos$Type extends MessageType<RoutePeerInfos> {
    constructor();
    create(value?: PartialMessage<RoutePeerInfos>): RoutePeerInfos;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RoutePeerInfos): RoutePeerInfos;
    internalBinaryWrite(message: RoutePeerInfos, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RoutePeerInfos
 */
export declare const RoutePeerInfos: RoutePeerInfos$Type;
declare class ForeignNetworkRouteInfoKey$Type extends MessageType<ForeignNetworkRouteInfoKey> {
    constructor();
    create(value?: PartialMessage<ForeignNetworkRouteInfoKey>): ForeignNetworkRouteInfoKey;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ForeignNetworkRouteInfoKey): ForeignNetworkRouteInfoKey;
    internalBinaryWrite(message: ForeignNetworkRouteInfoKey, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.ForeignNetworkRouteInfoKey
 */
export declare const ForeignNetworkRouteInfoKey: ForeignNetworkRouteInfoKey$Type;
declare class ForeignNetworkRouteInfoEntry$Type extends MessageType<ForeignNetworkRouteInfoEntry> {
    constructor();
    create(value?: PartialMessage<ForeignNetworkRouteInfoEntry>): ForeignNetworkRouteInfoEntry;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ForeignNetworkRouteInfoEntry): ForeignNetworkRouteInfoEntry;
    internalBinaryWrite(message: ForeignNetworkRouteInfoEntry, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.ForeignNetworkRouteInfoEntry
 */
export declare const ForeignNetworkRouteInfoEntry: ForeignNetworkRouteInfoEntry$Type;
declare class RouteForeignNetworkInfos$Type extends MessageType<RouteForeignNetworkInfos> {
    constructor();
    create(value?: PartialMessage<RouteForeignNetworkInfos>): RouteForeignNetworkInfos;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteForeignNetworkInfos): RouteForeignNetworkInfos;
    internalBinaryWrite(message: RouteForeignNetworkInfos, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteForeignNetworkInfos
 */
export declare const RouteForeignNetworkInfos: RouteForeignNetworkInfos$Type;
declare class RouteForeignNetworkInfos_Info$Type extends MessageType<RouteForeignNetworkInfos_Info> {
    constructor();
    create(value?: PartialMessage<RouteForeignNetworkInfos_Info>): RouteForeignNetworkInfos_Info;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteForeignNetworkInfos_Info): RouteForeignNetworkInfos_Info;
    internalBinaryWrite(message: RouteForeignNetworkInfos_Info, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteForeignNetworkInfos.Info
 */
export declare const RouteForeignNetworkInfos_Info: RouteForeignNetworkInfos_Info$Type;
declare class RouteForeignNetworkSummary$Type extends MessageType<RouteForeignNetworkSummary> {
    constructor();
    create(value?: PartialMessage<RouteForeignNetworkSummary>): RouteForeignNetworkSummary;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteForeignNetworkSummary): RouteForeignNetworkSummary;
    private binaryReadMap1;
    internalBinaryWrite(message: RouteForeignNetworkSummary, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteForeignNetworkSummary
 */
export declare const RouteForeignNetworkSummary: RouteForeignNetworkSummary$Type;
declare class RouteForeignNetworkSummary_Info$Type extends MessageType<RouteForeignNetworkSummary_Info> {
    constructor();
    create(value?: PartialMessage<RouteForeignNetworkSummary_Info>): RouteForeignNetworkSummary_Info;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteForeignNetworkSummary_Info): RouteForeignNetworkSummary_Info;
    internalBinaryWrite(message: RouteForeignNetworkSummary_Info, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RouteForeignNetworkSummary.Info
 */
export declare const RouteForeignNetworkSummary_Info: RouteForeignNetworkSummary_Info$Type;
declare class PeerGroupInfo$Type extends MessageType<PeerGroupInfo> {
    constructor();
    create(value?: PartialMessage<PeerGroupInfo>): PeerGroupInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerGroupInfo): PeerGroupInfo;
    internalBinaryWrite(message: PeerGroupInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.PeerGroupInfo
 */
export declare const PeerGroupInfo: PeerGroupInfo$Type;
declare class SyncRouteInfoRequest$Type extends MessageType<SyncRouteInfoRequest> {
    constructor();
    create(value?: PartialMessage<SyncRouteInfoRequest>): SyncRouteInfoRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SyncRouteInfoRequest): SyncRouteInfoRequest;
    internalBinaryWrite(message: SyncRouteInfoRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SyncRouteInfoRequest
 */
export declare const SyncRouteInfoRequest: SyncRouteInfoRequest$Type;
declare class SyncRouteInfoResponse$Type extends MessageType<SyncRouteInfoResponse> {
    constructor();
    create(value?: PartialMessage<SyncRouteInfoResponse>): SyncRouteInfoResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SyncRouteInfoResponse): SyncRouteInfoResponse;
    internalBinaryWrite(message: SyncRouteInfoResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SyncRouteInfoResponse
 */
export declare const SyncRouteInfoResponse: SyncRouteInfoResponse$Type;
declare class AcquireIpv6PublicAddrLeaseRequest$Type extends MessageType<AcquireIpv6PublicAddrLeaseRequest> {
    constructor();
    create(value?: PartialMessage<AcquireIpv6PublicAddrLeaseRequest>): AcquireIpv6PublicAddrLeaseRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: AcquireIpv6PublicAddrLeaseRequest): AcquireIpv6PublicAddrLeaseRequest;
    internalBinaryWrite(message: AcquireIpv6PublicAddrLeaseRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.AcquireIpv6PublicAddrLeaseRequest
 */
export declare const AcquireIpv6PublicAddrLeaseRequest: AcquireIpv6PublicAddrLeaseRequest$Type;
declare class RenewIpv6PublicAddrLeaseRequest$Type extends MessageType<RenewIpv6PublicAddrLeaseRequest> {
    constructor();
    create(value?: PartialMessage<RenewIpv6PublicAddrLeaseRequest>): RenewIpv6PublicAddrLeaseRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RenewIpv6PublicAddrLeaseRequest): RenewIpv6PublicAddrLeaseRequest;
    internalBinaryWrite(message: RenewIpv6PublicAddrLeaseRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RenewIpv6PublicAddrLeaseRequest
 */
export declare const RenewIpv6PublicAddrLeaseRequest: RenewIpv6PublicAddrLeaseRequest$Type;
declare class ReleaseIpv6PublicAddrLeaseRequest$Type extends MessageType<ReleaseIpv6PublicAddrLeaseRequest> {
    constructor();
    create(value?: PartialMessage<ReleaseIpv6PublicAddrLeaseRequest>): ReleaseIpv6PublicAddrLeaseRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ReleaseIpv6PublicAddrLeaseRequest): ReleaseIpv6PublicAddrLeaseRequest;
    internalBinaryWrite(message: ReleaseIpv6PublicAddrLeaseRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.ReleaseIpv6PublicAddrLeaseRequest
 */
export declare const ReleaseIpv6PublicAddrLeaseRequest: ReleaseIpv6PublicAddrLeaseRequest$Type;
declare class GetIpv6PublicAddrLeaseRequest$Type extends MessageType<GetIpv6PublicAddrLeaseRequest> {
    constructor();
    create(value?: PartialMessage<GetIpv6PublicAddrLeaseRequest>): GetIpv6PublicAddrLeaseRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetIpv6PublicAddrLeaseRequest): GetIpv6PublicAddrLeaseRequest;
    internalBinaryWrite(message: GetIpv6PublicAddrLeaseRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.GetIpv6PublicAddrLeaseRequest
 */
export declare const GetIpv6PublicAddrLeaseRequest: GetIpv6PublicAddrLeaseRequest$Type;
declare class Ipv6PublicAddrLeaseReply$Type extends MessageType<Ipv6PublicAddrLeaseReply> {
    constructor();
    create(value?: PartialMessage<Ipv6PublicAddrLeaseReply>): Ipv6PublicAddrLeaseReply;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Ipv6PublicAddrLeaseReply): Ipv6PublicAddrLeaseReply;
    internalBinaryWrite(message: Ipv6PublicAddrLeaseReply, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.Ipv6PublicAddrLeaseReply
 */
export declare const Ipv6PublicAddrLeaseReply: Ipv6PublicAddrLeaseReply$Type;
declare class GetIpListRequest$Type extends MessageType<GetIpListRequest> {
    constructor();
    create(value?: PartialMessage<GetIpListRequest>): GetIpListRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetIpListRequest): GetIpListRequest;
    internalBinaryWrite(message: GetIpListRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.GetIpListRequest
 */
export declare const GetIpListRequest: GetIpListRequest$Type;
declare class GetIpListResponse$Type extends MessageType<GetIpListResponse> {
    constructor();
    create(value?: PartialMessage<GetIpListResponse>): GetIpListResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetIpListResponse): GetIpListResponse;
    internalBinaryWrite(message: GetIpListResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.GetIpListResponse
 */
export declare const GetIpListResponse: GetIpListResponse$Type;
declare class SendUdpHolePunchPacketRequest$Type extends MessageType<SendUdpHolePunchPacketRequest> {
    constructor();
    create(value?: PartialMessage<SendUdpHolePunchPacketRequest>): SendUdpHolePunchPacketRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendUdpHolePunchPacketRequest): SendUdpHolePunchPacketRequest;
    internalBinaryWrite(message: SendUdpHolePunchPacketRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendUdpHolePunchPacketRequest
 */
export declare const SendUdpHolePunchPacketRequest: SendUdpHolePunchPacketRequest$Type;
declare class SelectPunchListenerRequest$Type extends MessageType<SelectPunchListenerRequest> {
    constructor();
    create(value?: PartialMessage<SelectPunchListenerRequest>): SelectPunchListenerRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SelectPunchListenerRequest): SelectPunchListenerRequest;
    internalBinaryWrite(message: SelectPunchListenerRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SelectPunchListenerRequest
 */
export declare const SelectPunchListenerRequest: SelectPunchListenerRequest$Type;
declare class SelectPunchListenerResponse$Type extends MessageType<SelectPunchListenerResponse> {
    constructor();
    create(value?: PartialMessage<SelectPunchListenerResponse>): SelectPunchListenerResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SelectPunchListenerResponse): SelectPunchListenerResponse;
    internalBinaryWrite(message: SelectPunchListenerResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SelectPunchListenerResponse
 */
export declare const SelectPunchListenerResponse: SelectPunchListenerResponse$Type;
declare class SendPunchPacketConeRequest$Type extends MessageType<SendPunchPacketConeRequest> {
    constructor();
    create(value?: PartialMessage<SendPunchPacketConeRequest>): SendPunchPacketConeRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendPunchPacketConeRequest): SendPunchPacketConeRequest;
    internalBinaryWrite(message: SendPunchPacketConeRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendPunchPacketConeRequest
 */
export declare const SendPunchPacketConeRequest: SendPunchPacketConeRequest$Type;
declare class SendPunchPacketHardSymRequest$Type extends MessageType<SendPunchPacketHardSymRequest> {
    constructor();
    create(value?: PartialMessage<SendPunchPacketHardSymRequest>): SendPunchPacketHardSymRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendPunchPacketHardSymRequest): SendPunchPacketHardSymRequest;
    internalBinaryWrite(message: SendPunchPacketHardSymRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendPunchPacketHardSymRequest
 */
export declare const SendPunchPacketHardSymRequest: SendPunchPacketHardSymRequest$Type;
declare class SendPunchPacketHardSymResponse$Type extends MessageType<SendPunchPacketHardSymResponse> {
    constructor();
    create(value?: PartialMessage<SendPunchPacketHardSymResponse>): SendPunchPacketHardSymResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendPunchPacketHardSymResponse): SendPunchPacketHardSymResponse;
    internalBinaryWrite(message: SendPunchPacketHardSymResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendPunchPacketHardSymResponse
 */
export declare const SendPunchPacketHardSymResponse: SendPunchPacketHardSymResponse$Type;
declare class SendPunchPacketEasySymRequest$Type extends MessageType<SendPunchPacketEasySymRequest> {
    constructor();
    create(value?: PartialMessage<SendPunchPacketEasySymRequest>): SendPunchPacketEasySymRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendPunchPacketEasySymRequest): SendPunchPacketEasySymRequest;
    internalBinaryWrite(message: SendPunchPacketEasySymRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendPunchPacketEasySymRequest
 */
export declare const SendPunchPacketEasySymRequest: SendPunchPacketEasySymRequest$Type;
declare class SendPunchPacketBothEasySymRequest$Type extends MessageType<SendPunchPacketBothEasySymRequest> {
    constructor();
    create(value?: PartialMessage<SendPunchPacketBothEasySymRequest>): SendPunchPacketBothEasySymRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendPunchPacketBothEasySymRequest): SendPunchPacketBothEasySymRequest;
    internalBinaryWrite(message: SendPunchPacketBothEasySymRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendPunchPacketBothEasySymRequest
 */
export declare const SendPunchPacketBothEasySymRequest: SendPunchPacketBothEasySymRequest$Type;
declare class SendPunchPacketBothEasySymResponse$Type extends MessageType<SendPunchPacketBothEasySymResponse> {
    constructor();
    create(value?: PartialMessage<SendPunchPacketBothEasySymResponse>): SendPunchPacketBothEasySymResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: SendPunchPacketBothEasySymResponse): SendPunchPacketBothEasySymResponse;
    internalBinaryWrite(message: SendPunchPacketBothEasySymResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.SendPunchPacketBothEasySymResponse
 */
export declare const SendPunchPacketBothEasySymResponse: SendPunchPacketBothEasySymResponse$Type;
declare class TcpHolePunchRequest$Type extends MessageType<TcpHolePunchRequest> {
    constructor();
    create(value?: PartialMessage<TcpHolePunchRequest>): TcpHolePunchRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TcpHolePunchRequest): TcpHolePunchRequest;
    internalBinaryWrite(message: TcpHolePunchRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.TcpHolePunchRequest
 */
export declare const TcpHolePunchRequest: TcpHolePunchRequest$Type;
declare class TcpHolePunchResponse$Type extends MessageType<TcpHolePunchResponse> {
    constructor();
    create(value?: PartialMessage<TcpHolePunchResponse>): TcpHolePunchResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TcpHolePunchResponse): TcpHolePunchResponse;
    internalBinaryWrite(message: TcpHolePunchResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.TcpHolePunchResponse
 */
export declare const TcpHolePunchResponse: TcpHolePunchResponse$Type;
declare class DirectConnectedPeerInfo$Type extends MessageType<DirectConnectedPeerInfo> {
    constructor();
    create(value?: PartialMessage<DirectConnectedPeerInfo>): DirectConnectedPeerInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DirectConnectedPeerInfo): DirectConnectedPeerInfo;
    internalBinaryWrite(message: DirectConnectedPeerInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.DirectConnectedPeerInfo
 */
export declare const DirectConnectedPeerInfo: DirectConnectedPeerInfo$Type;
declare class PeerInfoForGlobalMap$Type extends MessageType<PeerInfoForGlobalMap> {
    constructor();
    create(value?: PartialMessage<PeerInfoForGlobalMap>): PeerInfoForGlobalMap;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerInfoForGlobalMap): PeerInfoForGlobalMap;
    private binaryReadMap1;
    internalBinaryWrite(message: PeerInfoForGlobalMap, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.PeerInfoForGlobalMap
 */
export declare const PeerInfoForGlobalMap: PeerInfoForGlobalMap$Type;
declare class ReportPeersRequest$Type extends MessageType<ReportPeersRequest> {
    constructor();
    create(value?: PartialMessage<ReportPeersRequest>): ReportPeersRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ReportPeersRequest): ReportPeersRequest;
    internalBinaryWrite(message: ReportPeersRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.ReportPeersRequest
 */
export declare const ReportPeersRequest: ReportPeersRequest$Type;
declare class ReportPeersResponse$Type extends MessageType<ReportPeersResponse> {
    constructor();
    create(value?: PartialMessage<ReportPeersResponse>): ReportPeersResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ReportPeersResponse): ReportPeersResponse;
    internalBinaryWrite(message: ReportPeersResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.ReportPeersResponse
 */
export declare const ReportPeersResponse: ReportPeersResponse$Type;
declare class GlobalPeerMap$Type extends MessageType<GlobalPeerMap> {
    constructor();
    create(value?: PartialMessage<GlobalPeerMap>): GlobalPeerMap;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GlobalPeerMap): GlobalPeerMap;
    private binaryReadMap1;
    internalBinaryWrite(message: GlobalPeerMap, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.GlobalPeerMap
 */
export declare const GlobalPeerMap: GlobalPeerMap$Type;
declare class GetGlobalPeerMapRequest$Type extends MessageType<GetGlobalPeerMapRequest> {
    constructor();
    create(value?: PartialMessage<GetGlobalPeerMapRequest>): GetGlobalPeerMapRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetGlobalPeerMapRequest): GetGlobalPeerMapRequest;
    internalBinaryWrite(message: GetGlobalPeerMapRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.GetGlobalPeerMapRequest
 */
export declare const GetGlobalPeerMapRequest: GetGlobalPeerMapRequest$Type;
declare class GetGlobalPeerMapResponse$Type extends MessageType<GetGlobalPeerMapResponse> {
    constructor();
    create(value?: PartialMessage<GetGlobalPeerMapResponse>): GetGlobalPeerMapResponse;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GetGlobalPeerMapResponse): GetGlobalPeerMapResponse;
    private binaryReadMap1;
    internalBinaryWrite(message: GetGlobalPeerMapResponse, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.GetGlobalPeerMapResponse
 */
export declare const GetGlobalPeerMapResponse: GetGlobalPeerMapResponse$Type;
declare class HandshakeRequest$Type extends MessageType<HandshakeRequest> {
    constructor();
    create(value?: PartialMessage<HandshakeRequest>): HandshakeRequest;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: HandshakeRequest): HandshakeRequest;
    internalBinaryWrite(message: HandshakeRequest, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.HandshakeRequest
 */
export declare const HandshakeRequest: HandshakeRequest$Type;
declare class KcpConnData$Type extends MessageType<KcpConnData> {
    constructor();
    create(value?: PartialMessage<KcpConnData>): KcpConnData;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: KcpConnData): KcpConnData;
    internalBinaryWrite(message: KcpConnData, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.KcpConnData
 */
export declare const KcpConnData: KcpConnData$Type;
declare class PeerConnNoiseMsg1Pb$Type extends MessageType<PeerConnNoiseMsg1Pb> {
    constructor();
    create(value?: PartialMessage<PeerConnNoiseMsg1Pb>): PeerConnNoiseMsg1Pb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerConnNoiseMsg1Pb): PeerConnNoiseMsg1Pb;
    internalBinaryWrite(message: PeerConnNoiseMsg1Pb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.PeerConnNoiseMsg1Pb
 */
export declare const PeerConnNoiseMsg1Pb: PeerConnNoiseMsg1Pb$Type;
declare class PeerConnNoiseMsg2Pb$Type extends MessageType<PeerConnNoiseMsg2Pb> {
    constructor();
    create(value?: PartialMessage<PeerConnNoiseMsg2Pb>): PeerConnNoiseMsg2Pb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerConnNoiseMsg2Pb): PeerConnNoiseMsg2Pb;
    internalBinaryWrite(message: PeerConnNoiseMsg2Pb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.PeerConnNoiseMsg2Pb
 */
export declare const PeerConnNoiseMsg2Pb: PeerConnNoiseMsg2Pb$Type;
declare class RelayNoiseMsg1Pb$Type extends MessageType<RelayNoiseMsg1Pb> {
    constructor();
    create(value?: PartialMessage<RelayNoiseMsg1Pb>): RelayNoiseMsg1Pb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RelayNoiseMsg1Pb): RelayNoiseMsg1Pb;
    internalBinaryWrite(message: RelayNoiseMsg1Pb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RelayNoiseMsg1Pb
 */
export declare const RelayNoiseMsg1Pb: RelayNoiseMsg1Pb$Type;
declare class RelayNoiseMsg2Pb$Type extends MessageType<RelayNoiseMsg2Pb> {
    constructor();
    create(value?: PartialMessage<RelayNoiseMsg2Pb>): RelayNoiseMsg2Pb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RelayNoiseMsg2Pb): RelayNoiseMsg2Pb;
    internalBinaryWrite(message: RelayNoiseMsg2Pb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.RelayNoiseMsg2Pb
 */
export declare const RelayNoiseMsg2Pb: RelayNoiseMsg2Pb$Type;
declare class PeerConnNoiseMsg3Pb$Type extends MessageType<PeerConnNoiseMsg3Pb> {
    constructor();
    create(value?: PartialMessage<PeerConnNoiseMsg3Pb>): PeerConnNoiseMsg3Pb;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerConnNoiseMsg3Pb): PeerConnNoiseMsg3Pb;
    internalBinaryWrite(message: PeerConnNoiseMsg3Pb, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message peer_rpc.PeerConnNoiseMsg3Pb
 */
export declare const PeerConnNoiseMsg3Pb: PeerConnNoiseMsg3Pb$Type;
/**
 * @generated ServiceType for protobuf service peer_rpc.OspfRouteRpc
 */
export declare const OspfRouteRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service peer_rpc.PublicIpv6AddrRpc
 */
export declare const PublicIpv6AddrRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service peer_rpc.DirectConnectorRpc
 */
export declare const DirectConnectorRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service peer_rpc.UdpHolePunchRpc
 */
export declare const UdpHolePunchRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service peer_rpc.TcpHolePunchRpc
 */
export declare const TcpHolePunchRpc: ServiceType;
/**
 * @generated ServiceType for protobuf service peer_rpc.PeerCenterRpc
 */
export declare const PeerCenterRpc: ServiceType;
export {};
