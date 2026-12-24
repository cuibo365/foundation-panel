import { AclRule } from '../../types/network';
type __VLS_Props = {
    visible: boolean;
    groupNames?: string[];
};
type __VLS_PublicProps = {
    'rule': AclRule;
} & __VLS_Props;
declare const _default: import('vue').DefineComponent<__VLS_PublicProps, {}, {}, {}, {}, import('vue').ComponentOptionsMixin, import('vue').ComponentOptionsMixin, {
    "update:visible": (...args: any[]) => void;
    save: (...args: any[]) => void;
    "update:rule": (value: AclRule) => void;
}, string, import('vue').PublicProps, Readonly<__VLS_PublicProps> & Readonly<{
    "onUpdate:visible"?: ((...args: any[]) => any) | undefined;
    onSave?: ((...args: any[]) => any) | undefined;
    "onUpdate:rule"?: ((value: AclRule) => any) | undefined;
}>, {}, {}, {}, {}, string, import('vue').ComponentProvideOptions, false, {}, any>;
export default _default;
