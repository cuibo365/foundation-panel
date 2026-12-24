import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
import { IpAddr, UUID } from './common';
/**
 * @generated from protobuf message core_config.CoreConfig
 */
export interface CoreConfig {
    /**
     * @generated from protobuf field: core_config.NodeConfig node = 1
     */
    node?: NodeConfig;
    /**
     * @generated from protobuf field: core_config.RouteConfig routes = 2
     */
    routes?: RouteConfig;
    /**
     * @generated from protobuf field: core_config.PeerPolicyConfig peer_policy = 3
     */
    peer_policy?: PeerPolicyConfig;
    /**
     * @generated from protobuf field: core_config.TrafficConfig traffic = 4
     */
    traffic?: TrafficConfig;
}
/**
 * @generated from protobuf message core_config.NodeConfig
 */
export interface NodeConfig {
    /**
     * @generated from protobuf field: optional uint32 peer_id = 1
     */
    peer_id?: number;
    /**
     * @generated from protobuf field: optional common.UUID instance_id = 2
     */
    instance_id?: UUID;
    /**
     * @generated from protobuf field: optional string hostname = 3
     */
    hostname?: string;
    /**
     * @generated from protobuf field: string network_name = 4
     */
    network_name: string;
}
/**
 * @generated from protobuf message core_config.RouteConfig
 */
export interface RouteConfig {
    /**
     * @generated from protobuf field: optional core_config.IpPrefix ipv4 = 1
     */
    ipv4?: IpPrefix;
    /**
     * @generated from protobuf field: optional core_config.IpPrefix ipv6 = 2
     */
    ipv6?: IpPrefix;
    /**
     * @generated from protobuf field: repeated core_config.IpPrefix advertised_routes = 3
     */
    advertised_routes: IpPrefix[];
    /**
     * @generated from protobuf field: repeated core_config.ProxyNetworkConfig proxy_networks = 4
     */
    proxy_networks: ProxyNetworkConfig[];
    /**
     * @generated from protobuf field: repeated core_config.ForeignNetworkConfig foreign_networks = 5
     */
    foreign_networks: ForeignNetworkConfig[];
}
/**
 * @generated from protobuf message core_config.IpPrefix
 */
export interface IpPrefix {
    /**
     * @generated from protobuf field: common.IpAddr address = 1
     */
    address?: IpAddr;
    /**
     * @generated from protobuf field: uint32 prefix_len = 2
     */
    prefix_len: number;
}
/**
 * @generated from protobuf message core_config.ProxyNetworkConfig
 */
export interface ProxyNetworkConfig {
    /**
     * @generated from protobuf field: core_config.IpPrefix real = 1
     */
    real?: IpPrefix;
    /**
     * @generated from protobuf field: optional core_config.IpPrefix mapped = 2
     */
    mapped?: IpPrefix;
}
/**
 * @generated from protobuf message core_config.ForeignNetworkConfig
 */
export interface ForeignNetworkConfig {
    /**
     * @generated from protobuf field: string name = 1
     */
    name: string;
    /**
     * @generated from protobuf field: repeated core_config.IpPrefix cidrs = 2
     */
    cidrs: IpPrefix[];
}
/**
 * @generated from protobuf message core_config.PeerPolicyConfig
 */
export interface PeerPolicyConfig {
    /**
     * @generated from protobuf field: optional bool p2p_enabled = 1
     */
    p2p_enabled?: boolean;
    /**
     * @generated from protobuf field: optional bool relay_peer_rpc = 2
     */
    relay_peer_rpc?: boolean;
    /**
     * @generated from protobuf field: optional bool relay_data = 3
     */
    relay_data?: boolean;
    /**
     * @generated from protobuf field: optional bool latency_first = 4
     */
    latency_first?: boolean;
    /**
     * @generated from protobuf field: optional bool encryption_required = 5
     */
    encryption_required?: boolean;
}
/**
 * @generated from protobuf message core_config.TrafficConfig
 */
export interface TrafficConfig {
    /**
     * @generated from protobuf field: optional uint32 mtu = 1
     */
    mtu?: number;
    /**
     * @generated from protobuf field: optional uint64 instance_recv_bps_limit = 2
     */
    instance_recv_bps_limit?: bigint;
    /**
     * @generated from protobuf field: optional uint64 foreign_relay_bps_limit = 3
     */
    foreign_relay_bps_limit?: bigint;
}
/**
 * Raw file/management input. Domain parsing and defaults belong to Raw -> Parsed.
 * Future generators may rename these messages, preserving field numbers, types
 * and collection wrapper nesting.
 *
 * @generated from protobuf message core_config.DnsConfigRaw
 */
export interface DnsConfigRaw {
    /**
     * @generated from protobuf field: core_config.RepeatedDnsZoneConfigRaw zone = 1
     */
    zone?: RepeatedDnsZoneConfigRaw;
    /**
     * @generated from protobuf field: optional string domain = 2
     */
    domain?: string;
}
/**
 * @generated from protobuf message core_config.RepeatedDnsZoneConfigRaw
 */
export interface RepeatedDnsZoneConfigRaw {
    /**
     * @generated from protobuf field: repeated core_config.DnsZoneConfigRaw items = 1
     */
    items: DnsZoneConfigRaw[];
}
/**
 * @generated from protobuf message core_config.DnsZoneConfigRaw
 */
export interface DnsZoneConfigRaw {
    /**
     * @generated from protobuf field: string origin = 1
     */
    origin: string;
    /**
     * @generated from protobuf field: optional uint32 ttl = 2
     */
    ttl?: number;
    /**
     * @generated from protobuf field: core_config.RepeatedDnsRecordRaw records = 3
     */
    records?: RepeatedDnsRecordRaw;
}
/**
 * @generated from protobuf message core_config.RepeatedDnsRecordRaw
 */
export interface RepeatedDnsRecordRaw {
    /**
     * @generated from protobuf field: repeated core_config.DnsRecordRaw items = 1
     */
    items: DnsRecordRaw[];
}
/**
 * @generated from protobuf message core_config.DnsRecordRaw
 */
export interface DnsRecordRaw {
    /**
     * @generated from protobuf field: string name = 1
     */
    name: string;
    /**
     * @generated from protobuf field: core_config.DnsRecordType type = 2
     */
    type: DnsRecordType;
    /**
     * @generated from protobuf field: optional uint32 ttl = 3
     */
    ttl?: number;
    /**
     * One RDATA in presentation format, without an owner, TTL, class or type.
     *
     * @generated from protobuf field: optional string value = 4
     */
    value?: string;
}
/**
 * The values are DNS RR type codes, restricted to the supported input types.
 *
 * @generated from protobuf enum core_config.DnsRecordType
 */
export declare enum DnsRecordType {
    /**
     * @generated from protobuf enum value: DNS_RECORD_TYPE_UNSPECIFIED = 0;
     */
    DNS_RECORD_TYPE_UNSPECIFIED = 0,
    /**
     * @generated from protobuf enum value: A = 1;
     */
    A = 1,
    /**
     * @generated from protobuf enum value: NS = 2;
     */
    NS = 2,
    /**
     * @generated from protobuf enum value: CNAME = 5;
     */
    CNAME = 5,
    /**
     * @generated from protobuf enum value: SOA = 6;
     */
    SOA = 6,
    /**
     * @generated from protobuf enum value: PTR = 12;
     */
    PTR = 12,
    /**
     * @generated from protobuf enum value: HINFO = 13;
     */
    HINFO = 13,
    /**
     * @generated from protobuf enum value: MX = 15;
     */
    MX = 15,
    /**
     * @generated from protobuf enum value: TXT = 16;
     */
    TXT = 16,
    /**
     * @generated from protobuf enum value: AAAA = 28;
     */
    AAAA = 28,
    /**
     * @generated from protobuf enum value: SRV = 33;
     */
    SRV = 33,
    /**
     * @generated from protobuf enum value: NAPTR = 35;
     */
    NAPTR = 35,
    /**
     * @generated from protobuf enum value: CERT = 37;
     */
    CERT = 37,
    /**
     * @generated from protobuf enum value: SSHFP = 44;
     */
    SSHFP = 44,
    /**
     * @generated from protobuf enum value: TLSA = 52;
     */
    TLSA = 52,
    /**
     * @generated from protobuf enum value: CSYNC = 62;
     */
    CSYNC = 62,
    /**
     * @generated from protobuf enum value: SVCB = 64;
     */
    SVCB = 64,
    /**
     * @generated from protobuf enum value: HTTPS = 65;
     */
    HTTPS = 65,
    /**
     * @generated from protobuf enum value: OPENPGPKEY = 61;
     */
    OPENPGPKEY = 61,
    /**
     * @generated from protobuf enum value: CAA = 257;
     */
    CAA = 257,
    /**
     * @generated from protobuf enum value: ANAME = 65305;
     */
    ANAME = 65305
}
declare class CoreConfig$Type extends MessageType<CoreConfig> {
    constructor();
    create(value?: PartialMessage<CoreConfig>): CoreConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: CoreConfig): CoreConfig;
    internalBinaryWrite(message: CoreConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.CoreConfig
 */
export declare const CoreConfig: CoreConfig$Type;
declare class NodeConfig$Type extends MessageType<NodeConfig> {
    constructor();
    create(value?: PartialMessage<NodeConfig>): NodeConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: NodeConfig): NodeConfig;
    internalBinaryWrite(message: NodeConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.NodeConfig
 */
export declare const NodeConfig: NodeConfig$Type;
declare class RouteConfig$Type extends MessageType<RouteConfig> {
    constructor();
    create(value?: PartialMessage<RouteConfig>): RouteConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RouteConfig): RouteConfig;
    internalBinaryWrite(message: RouteConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.RouteConfig
 */
export declare const RouteConfig: RouteConfig$Type;
declare class IpPrefix$Type extends MessageType<IpPrefix> {
    constructor();
    create(value?: PartialMessage<IpPrefix>): IpPrefix;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: IpPrefix): IpPrefix;
    internalBinaryWrite(message: IpPrefix, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.IpPrefix
 */
export declare const IpPrefix: IpPrefix$Type;
declare class ProxyNetworkConfig$Type extends MessageType<ProxyNetworkConfig> {
    constructor();
    create(value?: PartialMessage<ProxyNetworkConfig>): ProxyNetworkConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ProxyNetworkConfig): ProxyNetworkConfig;
    internalBinaryWrite(message: ProxyNetworkConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.ProxyNetworkConfig
 */
export declare const ProxyNetworkConfig: ProxyNetworkConfig$Type;
declare class ForeignNetworkConfig$Type extends MessageType<ForeignNetworkConfig> {
    constructor();
    create(value?: PartialMessage<ForeignNetworkConfig>): ForeignNetworkConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ForeignNetworkConfig): ForeignNetworkConfig;
    internalBinaryWrite(message: ForeignNetworkConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.ForeignNetworkConfig
 */
export declare const ForeignNetworkConfig: ForeignNetworkConfig$Type;
declare class PeerPolicyConfig$Type extends MessageType<PeerPolicyConfig> {
    constructor();
    create(value?: PartialMessage<PeerPolicyConfig>): PeerPolicyConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: PeerPolicyConfig): PeerPolicyConfig;
    internalBinaryWrite(message: PeerPolicyConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.PeerPolicyConfig
 */
export declare const PeerPolicyConfig: PeerPolicyConfig$Type;
declare class TrafficConfig$Type extends MessageType<TrafficConfig> {
    constructor();
    create(value?: PartialMessage<TrafficConfig>): TrafficConfig;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TrafficConfig): TrafficConfig;
    internalBinaryWrite(message: TrafficConfig, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.TrafficConfig
 */
export declare const TrafficConfig: TrafficConfig$Type;
declare class DnsConfigRaw$Type extends MessageType<DnsConfigRaw> {
    constructor();
    create(value?: PartialMessage<DnsConfigRaw>): DnsConfigRaw;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DnsConfigRaw): DnsConfigRaw;
    internalBinaryWrite(message: DnsConfigRaw, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.DnsConfigRaw
 */
export declare const DnsConfigRaw: DnsConfigRaw$Type;
declare class RepeatedDnsZoneConfigRaw$Type extends MessageType<RepeatedDnsZoneConfigRaw> {
    constructor();
    create(value?: PartialMessage<RepeatedDnsZoneConfigRaw>): RepeatedDnsZoneConfigRaw;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RepeatedDnsZoneConfigRaw): RepeatedDnsZoneConfigRaw;
    internalBinaryWrite(message: RepeatedDnsZoneConfigRaw, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.RepeatedDnsZoneConfigRaw
 */
export declare const RepeatedDnsZoneConfigRaw: RepeatedDnsZoneConfigRaw$Type;
declare class DnsZoneConfigRaw$Type extends MessageType<DnsZoneConfigRaw> {
    constructor();
    create(value?: PartialMessage<DnsZoneConfigRaw>): DnsZoneConfigRaw;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DnsZoneConfigRaw): DnsZoneConfigRaw;
    internalBinaryWrite(message: DnsZoneConfigRaw, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.DnsZoneConfigRaw
 */
export declare const DnsZoneConfigRaw: DnsZoneConfigRaw$Type;
declare class RepeatedDnsRecordRaw$Type extends MessageType<RepeatedDnsRecordRaw> {
    constructor();
    create(value?: PartialMessage<RepeatedDnsRecordRaw>): RepeatedDnsRecordRaw;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RepeatedDnsRecordRaw): RepeatedDnsRecordRaw;
    internalBinaryWrite(message: RepeatedDnsRecordRaw, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.RepeatedDnsRecordRaw
 */
export declare const RepeatedDnsRecordRaw: RepeatedDnsRecordRaw$Type;
declare class DnsRecordRaw$Type extends MessageType<DnsRecordRaw> {
    constructor();
    create(value?: PartialMessage<DnsRecordRaw>): DnsRecordRaw;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: DnsRecordRaw): DnsRecordRaw;
    internalBinaryWrite(message: DnsRecordRaw, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message core_config.DnsRecordRaw
 */
export declare const DnsRecordRaw: DnsRecordRaw$Type;
export {};
