import { NetworkingMethod, NetworkPeerConfig, NetworkConfig as ProtoNetworkConfig, PortForwardConfig, VpnPortalClientConfig, VpnPortalConfig } from '../generated/proto/api_manage';
import { DnsRecordType, DnsRecordRaw } from '../generated/proto/core_config';
import { VpnPortalClientState, VpnPortalClientInfo, VpnPortalInfo } from '../generated/proto/api_instance';
import { Action as AclAction, ChainType as AclChainType, Protocol as AclProtocol, Acl, AclV1, Chain as AclChain, GroupIdentity, GroupInfo, Rule as AclRule } from '../generated/proto/acl';
import { CompressionAlgoPb, NatType, PeerFeatureFlag, Ipv6Inet, SecureModeConfig } from '../generated/proto/common';
export { AclAction, AclChainType, AclProtocol, CompressionAlgoPb, DnsRecordType, NatType, NetworkingMethod };
export { VpnPortalClientState };
export type { Acl, AclChain, AclRule, AclV1, GroupIdentity, GroupInfo, NetworkPeerConfig, PeerFeatureFlag, PortForwardConfig, SecureModeConfig, VpnPortalClientConfig, VpnPortalClientInfo, VpnPortalConfig, VpnPortalInfo };
export declare const PEER_PROTOCOLS: {
    [proto: string]: number;
};
type ConfigJson<T> = T extends {
    items: Array<infer Item>;
} ? ConfigJson<Item>[] : T extends DnsRecordRaw ? ConfigJson<Omit<T, 'type'>> & {
    type: DnsRecordType | keyof typeof DnsRecordType;
} : T extends object ? {
    [Key in keyof T]: ConfigJson<T[Key]>;
} : T;
export type DnsConfig = ConfigJson<NonNullable<ProtoNetworkConfig['dns']>>;
export type DnsRecord = ConfigJson<DnsRecordRaw>;
export type NetworkConfig = Omit<ProtoNetworkConfig, 'instance_id' | 'instance_recv_bps_limit' | 'mtu' | 'networking_method' | 'dns'> & {
    instance_id: string;
    dns?: DnsConfig;
    mtu: number | null;
    instance_recv_bps_limit: number | string | null;
    networking_method: NetworkingMethod | string;
    credential_secret?: string;
};
export type NormalizedAclV1 = AclV1 & {
    group: GroupInfo;
};
/**
 * The value a flag runs with when the configuration does not state one, so a
 * form shows what an unset flag means instead of showing it as off.
 */
export declare function defaultFlagValue(field: keyof NetworkConfig): boolean;
/** The flags the management API carries, so a form's value reaches the backend. */
export declare function apiCarries(field: string): boolean;
/**
 * The flags a config form offers as checkboxes, in schema order: every boolean
 * flag the message declares that the management API carries, less the deprecated ones.
 */
export declare function formFlags(): {
    field: keyof NetworkConfig;
    help: string;
}[];
export declare function DEFAULT_NETWORK_CONFIG(): NetworkConfig;
export declare function ensureAclRuleLists(rule: AclRule): AclRule;
export declare function ensureAclChain(chain: AclChain): AclChain;
export declare function ensureGroupInfo(group: GroupInfo): GroupInfo;
export declare function ensureAclV1(acl: Acl): NormalizedAclV1;
export declare function normalizeNetworkConfig(config: NetworkConfig): NetworkConfig;
export declare function toBackendNetworkConfig(config: NetworkConfig): NetworkConfig;
export declare function normalizeVpnPortalInfo(info: unknown): VpnPortalInfo;
export interface NetworkInstance {
    instance_id: string;
    running: boolean;
    error_msg: string;
    detail?: NetworkInstanceRunningInfo;
}
export interface NetworkInstanceRunningInfo {
    dev_name: string;
    my_node_info: NodeInfo;
    events: Array<string>;
    routes: Route[];
    peers: PeerInfo[];
    peer_route_pairs: PeerRoutePair[];
    running: boolean;
    error_msg?: string;
}
export interface Ipv4Addr {
    addr: number;
}
export interface Ipv4Inet {
    address: Ipv4Addr;
    network_length: number;
}
export interface Ipv6Addr {
    part1: number;
    part2: number;
    part3: number;
    part4: number;
}
export interface Url {
    url: string;
}
export interface NodeInfo {
    virtual_ipv4: Ipv4Inet;
    virtual_ipv6?: Ipv6Inet;
    hostname: string;
    version: string;
    ips: {
        public_ipv4: Ipv4Addr;
        interface_ipv4s: Ipv4Addr[];
        public_ipv6: Ipv6Addr;
        interface_ipv6s: Ipv6Addr[];
        listeners: {
            serialization: string;
            scheme_end: number;
            username_end: number;
            host_start: number;
            host_end: number;
            host: any;
            port?: number;
            path_start: number;
            query_start?: number;
            fragment_start?: number;
        }[];
    };
    stun_info: StunInfo;
    listeners: Url[];
    peer_id: number;
}
export interface StunInfo {
    udp_nat_type?: number | string;
    tcp_nat_type?: number | string;
    last_update_time?: number | string;
}
export interface Route {
    peer_id: number;
    ipv4_addr: Ipv4Inet | string | null;
    next_hop_peer_id: number;
    cost: number;
    proxy_cidrs: string[];
    hostname: string;
    stun_info?: StunInfo;
    feature_flag?: PeerFeatureFlag;
    inst_id: string;
    version: string;
}
export interface PeerInfo {
    peer_id: number;
    conns: PeerConnInfo[];
    default_conn_id?: CommonUuid;
}
export interface PeerConnInfo {
    conn_id: string;
    my_peer_id: number;
    is_client: boolean;
    peer_id: number;
    features: string[];
    tunnel?: TunnelInfo;
    stats?: PeerConnStats;
    loss_rate?: number | string;
}
export interface PeerRoutePair {
    route: Route;
    peer?: PeerInfo;
}
export interface UrlPb {
    url: string;
}
export interface TunnelInfo {
    tunnel_type: string;
    local_addr: UrlPb;
    remote_addr: UrlPb;
}
export interface PeerConnStats {
    rx_bytes: number | string;
    tx_bytes: number | string;
    rx_packets: number | string;
    tx_packets: number | string;
    latency_us: number | string;
}
export interface CommonUuid {
    part1?: number;
    part2?: number;
    part3?: number;
    part4?: number;
}
export declare const addRow: (rows: PortForwardConfig[]) => void;
export declare const removeRow: (index: number, rows: PortForwardConfig[]) => void;
export declare enum EventType {
    TunDeviceReady = "TunDeviceReady",// string
    TunDeviceError = "TunDeviceError",// string
    PeerAdded = "PeerAdded",// number
    PeerRemoved = "PeerRemoved",// number
    PeerConnAdded = "PeerConnAdded",// PeerConnInfo
    PeerConnRemoved = "PeerConnRemoved",// PeerConnInfo
    ListenerAdded = "ListenerAdded",// any
    ListenerAddFailed = "ListenerAddFailed",// any, string
    ListenerAcceptFailed = "ListenerAcceptFailed",// any, string
    ConnectionAccepted = "ConnectionAccepted",// string, string
    ConnectionError = "ConnectionError",// string, string, string
    Connecting = "Connecting",// any
    ConnectError = "ConnectError",// string, string, string
    VpnPortalStarted = "VpnPortalStarted",// string
    VpnPortalClientConnected = "VpnPortalClientConnected",// string, string
    VpnPortalClientDisconnected = "VpnPortalClientDisconnected",// string, string, string
    DhcpIpv6Changed = "DhcpIpv6Changed",
    DhcpIpv6Conflicted = "DhcpIpv6Conflicted",
    DhcpIpv4Changed = "DhcpIpv4Changed",// ipv4 | null, ipv4 | null
    DhcpIpv4Conflicted = "DhcpIpv4Conflicted",// ipv4 | null
    PortForwardAdded = "PortForwardAdded",// PortForwardConfigPb
    ProxyCidrsUpdated = "ProxyCidrsUpdated",// string[], string[]
    UdpBroadcastRelayStartResult = "UdpBroadcastRelayStartResult"
}
