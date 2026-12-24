import { GroupInfo } from '../../types/network';
type __VLS_Props = {
    groupNames?: string[];
};
type __VLS_PublicProps = {
    modelValue: GroupInfo;
} & __VLS_Props;
declare const _default: import('vue').DefineComponent<__VLS_PublicProps, {}, {}, {}, {}, import('vue').ComponentOptionsMixin, import('vue').ComponentOptionsMixin, {
    "rename-group": (...args: any[]) => void;
    "update:modelValue": (value: GroupInfo) => void;
}, string, import('vue').PublicProps, Readonly<__VLS_PublicProps> & Readonly<{
    "onUpdate:modelValue"?: ((value: GroupInfo) => any) | undefined;
    "onRename-group"?: ((...args: any[]) => any) | undefined;
}>, {}, {}, {}, {}, string, import('vue').ComponentProvideOptions, false, {}, HTMLDivElement>;
export default _default;
