import * as Api from '../modules/api';
import * as NetworkTypes from '../types/network';
type __VLS_Props = {
    api: Api.RemoteClient;
    newConfigGenerator?: () => NetworkTypes.NetworkConfig;
    pauseAutoRefresh?: boolean;
};
declare const instanceId: import('vue').ModelRef<string | undefined, string, string | undefined, string | undefined>;
type __VLS_PublicProps = {
    'instanceId'?: typeof instanceId['value'];
} & __VLS_Props;
declare const _default: import('vue').DefineComponent<__VLS_PublicProps, {}, {}, {}, {}, import('vue').ComponentOptionsMixin, import('vue').ComponentOptionsMixin, {
    update: (...args: any[]) => void;
    "update:instanceId": (value: string | undefined) => void;
}, string, import('vue').PublicProps, Readonly<__VLS_PublicProps> & Readonly<{
    onUpdate?: ((...args: any[]) => any) | undefined;
    "onUpdate:instanceId"?: ((value: string | undefined) => any) | undefined;
}>, {}, {}, {}, {}, string, import('vue').ComponentProvideOptions, false, {
    configFile: HTMLInputElement;
    menuRef: ({
        $props: import('primevue').MenuProps & import('vue').VNodeProps & import('vue').AllowedComponentProps & import('vue').ComponentCustomProps;
        $slots: import('primevue').MenuSlots;
        $emit: ((e: "focus", event: Event) => void) & ((e: "blur", event: Event) => void) & ((e: "show") => void) & ((e: "hide") => void);
    } & import('primevue').MenuMethods) | null;
}, HTMLDivElement>;
export default _default;
