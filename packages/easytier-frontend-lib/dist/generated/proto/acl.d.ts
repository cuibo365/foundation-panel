import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
import { SocketAddr } from './common';
/**
 * Time-based access control
 *
 * @generated from protobuf message acl.TimeWindow
 */
export interface TimeWindow {
    /**
     * Days of week: 0=Sunday, 1=Monday, ..., 6=Saturday
     *
     * @generated from protobuf field: repeated uint32 days_of_week = 1
     */
    days_of_week: number[];
    /**
     * Time in minutes from midnight (0-1439)
     *
     * @generated from protobuf field: uint32 start_time = 2
     */
    start_time: number;
    /**
     * @generated from protobuf field: uint32 end_time = 3
     */
    end_time: number;
    /**
     * Timezone offset in minutes from UTC
     *
     * @generated from protobuf field: int32 timezone_offset = 4
     */
    timezone_offset: number;
}
/**
 * Enhanced rule with priority and metadata
 *
 * @generated from protobuf message acl.Rule
 */
export interface Rule {
    /**
     * Rule identification and metadata
     *
     * @generated from protobuf field: string name = 1
     */
    name: string;
    /**
     * @generated from protobuf field: string description = 2
     */
    description: string;
    /**
     * @generated from protobuf field: uint32 priority = 3
     */
    priority: number;
    /**
     * @generated from protobuf field: bool enabled = 4
     */
    enabled: boolean;
    /**
     * Core matching criteria
     *
     * @generated from protobuf field: acl.Protocol protocol = 5
     */
    protocol: Protocol;
    /**
     * @generated from protobuf field: repeated string ports = 6
     */
    ports: string[];
    /**
     * @generated from protobuf field: repeated string source_ips = 7
     */
    source_ips: string[];
    /**
     * @generated from protobuf field: repeated string destination_ips = 8
     */
    destination_ips: string[];
    /**
     * Enhanced matching criteria
     *
     * @generated from protobuf field: repeated string source_ports = 9
     */
    source_ports: string[];
    /**
     * Action and logging
     *
     * @generated from protobuf field: acl.Action action = 10
     */
    action: Action;
    /**
     * Rate limiting (packets per second)
     *
     * @generated from protobuf field: uint32 rate_limit = 11
     */
    rate_limit: number;
    /**
     * @generated from protobuf field: uint32 burst_limit = 12
     */
    burst_limit: number;
    /**
     * Connection tracking
     *
     * @generated from protobuf field: bool stateful = 13
     */
    stateful: boolean;
    /**
     * Group matching criteria
     *
     * @generated from protobuf field: repeated string source_groups = 14
     */
    source_groups: string[];
    /**
     * @generated from protobuf field: repeated string destination_groups = 15
     */
    destination_groups: string[];
}
/**
 * Rule chain with metadata and optimization hints
 *
 * @generated from protobuf message acl.Chain
 */
export interface Chain {
    /**
     * Chain identification
     *
     * @generated from protobuf field: string name = 1
     */
    name: string;
    /**
     * @generated from protobuf field: acl.ChainType chain_type = 2
     */
    chain_type: ChainType;
    /**
     * @generated from protobuf field: string description = 3
     */
    description: string;
    /**
     * @generated from protobuf field: bool enabled = 4
     */
    enabled: boolean;
    /**
     * Rules in priority order (highest priority first)
     *
     * @generated from protobuf field: repeated acl.Rule rules = 5
     */
    rules: Rule[];
    /**
     * Default action when no rules match
     *
     * @generated from protobuf field: acl.Action default_action = 6
     */
    default_action: Action;
}
/**
 * @generated from protobuf message acl.GroupInfo
 */
export interface GroupInfo {
    /**
     * @generated from protobuf field: repeated acl.GroupIdentity declares = 1
     */
    declares: GroupIdentity[];
    /**
     * @generated from protobuf field: repeated string members = 2
     */
    members: string[];
}
/**
 * @generated from protobuf message acl.GroupIdentity
 */
export interface GroupIdentity {
    /**
     * @generated from protobuf field: string group_name = 1
     */
    group_name: string;
    /**
     * @generated from protobuf field: string group_secret = 2
     */
    group_secret: string;
}
/**
 * @generated from protobuf message acl.AclV1
 */
export interface AclV1 {
    /**
     * @generated from protobuf field: repeated acl.Chain chains = 1
     */
    chains: Chain[];
    /**
     * @generated from protobuf field: acl.GroupInfo group = 2
     */
    group?: GroupInfo;
}
/**
 * Connection tracking entry for stateful ACLs
 *
 * @generated from protobuf message acl.ConnTrackEntry
 */
export interface ConnTrackEntry {
    /**
     * @generated from protobuf field: common.SocketAddr src_addr = 1
     */
    src_addr?: SocketAddr;
    /**
     * @generated from protobuf field: common.SocketAddr dst_addr = 2
     */
    dst_addr?: SocketAddr;
    /**
     * @generated from protobuf field: acl.Protocol protocol = 3
     */
    protocol: Protocol;
    /**
     * @generated from protobuf field: acl.ConnState state = 4
     */
    state: ConnState;
    /**
     * @generated from protobuf field: uint64 created_at = 5
     */
    created_at: bigint;
    /**
     * @generated from protobuf field: uint64 last_seen = 6
     */
    last_seen: bigint;
    /**
     * @generated from protobuf field: uint64 packet_count = 7
     */
    packet_count: bigint;
    /**
     * @generated from protobuf field: uint64 byte_count = 8
     */
    byte_count: bigint;
}
/**
 * Top-level ACL configuration
 *
 * @generated from protobuf message acl.Acl
 */
export interface Acl {
    /**
     * @generated from protobuf field: acl.AclV1 acl_v1 = 2
     */
    acl_v1?: AclV1;
}
/**
 * @generated from protobuf message acl.StatItem
 */
export interface StatItem {
    /**
     * @generated from protobuf field: uint64 packet_count = 1
     */
    packet_count: bigint;
    /**
     * @generated from protobuf field: uint64 byte_count = 2
     */
    byte_count: bigint;
}
/**
 * @generated from protobuf message acl.RuleStats
 */
export interface RuleStats {
    /**
     * @generated from protobuf field: acl.Rule rule = 1
     */
    rule?: Rule;
    /**
     * @generated from protobuf field: acl.StatItem stat = 2
     */
    stat?: StatItem;
}
/**
 * @generated from protobuf message acl.AclStats
 */
export interface AclStats {
    /**
     * @generated from protobuf field: repeated acl.RuleStats rules = 1
     */
    rules: RuleStats[];
    /**
     * @generated from protobuf field: repeated acl.ConnTrackEntry conn_track = 2
     */
    conn_track: ConnTrackEntry[];
    /**
     * @generated from protobuf field: map<string, uint64> global = 3
     */
    global: {
        [key: string]: bigint;
    };
}
/**
 * Enhanced protocol enum with more granular options
 *
 * @generated from protobuf enum acl.Protocol
 */
export declare enum Protocol {
    /**
     * @generated from protobuf enum value: Unspecified = 0;
     */
    Unspecified = 0,
    /**
     * @generated from protobuf enum value: TCP = 1;
     */
    TCP = 1,
    /**
     * @generated from protobuf enum value: UDP = 2;
     */
    UDP = 2,
    /**
     * @generated from protobuf enum value: ICMP = 3;
     */
    ICMP = 3,
    /**
     * @generated from protobuf enum value: ICMPv6 = 4;
     */
    ICMPv6 = 4,
    /**
     * @generated from protobuf enum value: Any = 5;
     */
    Any = 5
}
/**
 * @generated from protobuf enum acl.Action
 */
export declare enum Action {
    /**
     * @generated from protobuf enum value: Noop = 0;
     */
    Noop = 0,
    /**
     * @generated from protobuf enum value: Allow = 1;
     */
    Allow = 1,
    /**
     * Silent drop (no response)
     *
     * @generated from protobuf enum value: Drop = 2;
     */
    Drop = 2
}
/**
 * @generated from protobuf enum acl.ChainType
 */
export declare enum ChainType {
    /**
     * @generated from protobuf enum value: UnspecifiedChain = 0;
     */
    UnspecifiedChain = 0,
    /**
     * send to this node
     *
     * @generated from protobuf enum value: Inbound = 1;
     */
    Inbound = 1,
    /**
     * send from this node
     *
     * @generated from protobuf enum value: Outbound = 2;
     */
    Outbound = 2,
    /**
     * subnet proxy
     *
     * @generated from protobuf enum value: Forward = 3;
     */
    Forward = 3
}
/**
 * @generated from protobuf enum acl.ConnState
 */
export declare enum ConnState {
    /**
     * @generated from protobuf enum value: New = 0;
     */
    New = 0,
    /**
     * @generated from protobuf enum value: Established = 1;
     */
    Established = 1,
    /**
     * @generated from protobuf enum value: Related = 2;
     */
    Related = 2,
    /**
     * @generated from protobuf enum value: Invalid = 3;
     */
    Invalid = 3
}
declare class TimeWindow$Type extends MessageType<TimeWindow> {
    constructor();
    create(value?: PartialMessage<TimeWindow>): TimeWindow;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: TimeWindow): TimeWindow;
    internalBinaryWrite(message: TimeWindow, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.TimeWindow
 */
export declare const TimeWindow: TimeWindow$Type;
declare class Rule$Type extends MessageType<Rule> {
    constructor();
    create(value?: PartialMessage<Rule>): Rule;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Rule): Rule;
    internalBinaryWrite(message: Rule, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.Rule
 */
export declare const Rule: Rule$Type;
declare class Chain$Type extends MessageType<Chain> {
    constructor();
    create(value?: PartialMessage<Chain>): Chain;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Chain): Chain;
    internalBinaryWrite(message: Chain, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.Chain
 */
export declare const Chain: Chain$Type;
declare class GroupInfo$Type extends MessageType<GroupInfo> {
    constructor();
    create(value?: PartialMessage<GroupInfo>): GroupInfo;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GroupInfo): GroupInfo;
    internalBinaryWrite(message: GroupInfo, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.GroupInfo
 */
export declare const GroupInfo: GroupInfo$Type;
declare class GroupIdentity$Type extends MessageType<GroupIdentity> {
    constructor();
    create(value?: PartialMessage<GroupIdentity>): GroupIdentity;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: GroupIdentity): GroupIdentity;
    internalBinaryWrite(message: GroupIdentity, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.GroupIdentity
 */
export declare const GroupIdentity: GroupIdentity$Type;
declare class AclV1$Type extends MessageType<AclV1> {
    constructor();
    create(value?: PartialMessage<AclV1>): AclV1;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: AclV1): AclV1;
    internalBinaryWrite(message: AclV1, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.AclV1
 */
export declare const AclV1: AclV1$Type;
declare class ConnTrackEntry$Type extends MessageType<ConnTrackEntry> {
    constructor();
    create(value?: PartialMessage<ConnTrackEntry>): ConnTrackEntry;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ConnTrackEntry): ConnTrackEntry;
    internalBinaryWrite(message: ConnTrackEntry, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.ConnTrackEntry
 */
export declare const ConnTrackEntry: ConnTrackEntry$Type;
declare class Acl$Type extends MessageType<Acl> {
    constructor();
    create(value?: PartialMessage<Acl>): Acl;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Acl): Acl;
    internalBinaryWrite(message: Acl, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.Acl
 */
export declare const Acl: Acl$Type;
declare class StatItem$Type extends MessageType<StatItem> {
    constructor();
    create(value?: PartialMessage<StatItem>): StatItem;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: StatItem): StatItem;
    internalBinaryWrite(message: StatItem, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.StatItem
 */
export declare const StatItem: StatItem$Type;
declare class RuleStats$Type extends MessageType<RuleStats> {
    constructor();
    create(value?: PartialMessage<RuleStats>): RuleStats;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: RuleStats): RuleStats;
    internalBinaryWrite(message: RuleStats, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.RuleStats
 */
export declare const RuleStats: RuleStats$Type;
declare class AclStats$Type extends MessageType<AclStats> {
    constructor();
    create(value?: PartialMessage<AclStats>): AclStats;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: AclStats): AclStats;
    private binaryReadMap3;
    internalBinaryWrite(message: AclStats, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message acl.AclStats
 */
export declare const AclStats: AclStats$Type;
export {};
