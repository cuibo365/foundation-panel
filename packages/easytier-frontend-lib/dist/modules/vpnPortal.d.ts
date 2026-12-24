import { NetworkInstance, NodeInfo, VpnPortalClientConfig, VpnPortalConfig } from '../types/network';
export declare function createVpnPortalConfig(): VpnPortalConfig;
export declare function vpnPortalListener(listener: string): URL | undefined;
export declare function vpnPortalEndpoint(listener: string, node?: NodeInfo): string;
export declare function normalizeVpnPortalEndpoint(value: string, port: string): string;
export declare function vpnPortalClientConfig(config: string, endpoint: string): string;
export declare function vpnPortalIpv4(value: string): number | undefined;
export declare function vpnPortalUsedIps(instance: NetworkInstance, clients: {
    virtual_ip: string;
}[]): Set<number>;
export declare function suggestVpnPortalAddress(instance: NetworkInstance, clients: VpnPortalClientConfig[], used: Set<number>): {
    address: string;
    prefix?: number;
};
export declare function validVpnPortalAddress(address: string, prefix: number | undefined, used: Set<number>): boolean;
