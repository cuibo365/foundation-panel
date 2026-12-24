import { PeerRoutePair, StunInfo } from '../types/network';
export declare function numericValue(value: unknown): number | undefined;
export declare function peerConns(info: PeerRoutePair): import('../types/network').PeerConnInfo[];
export declare function latencyMs(info: PeerRoutePair): string;
export declare function lossRate(info: PeerRoutePair): string;
export declare function udpNatTypeName(stunInfo: StunInfo | undefined): string;
