import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
/**
 * The name the management API spells a flag with, where it differs from the
 * flag's own, and whether that field is the flag's negation.
 *
 * @generated from protobuf message easytier.ApiSpelling
 */
export interface ApiSpelling {
    /**
     * @generated from protobuf field: string field = 1
     */
    field: string;
    /**
     * @generated from protobuf field: bool negate = 2
     */
    negate: boolean;
}
/**
 * What a flag is worth and how the layers around it name it.
 *
 * `default` holds the value the core runs for a flag a configuration does not
 * state, written the way the flag's own type reads; an `optional` flag leaves
 * it out, which is what "unset" means. A form has a non-boolean control for
 * `form`; boolean flags need no marker, since the type says so.
 *
 * @generated from protobuf message easytier.FlagMeta
 */
export interface FlagMeta {
    /**
     * @generated from protobuf field: optional string default = 1
     */
    default?: string;
    /**
     * @generated from protobuf field: easytier.ApiSpelling api = 2
     */
    api?: ApiSpelling;
    /**
     * @generated from protobuf field: bool form = 3
     */
    form: boolean;
    /**
     * @generated from protobuf field: bool deprecated = 4
     */
    deprecated: boolean;
}
declare class ApiSpelling$Type extends MessageType<ApiSpelling> {
    constructor();
    create(value?: PartialMessage<ApiSpelling>): ApiSpelling;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ApiSpelling): ApiSpelling;
    internalBinaryWrite(message: ApiSpelling, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message easytier.ApiSpelling
 */
export declare const ApiSpelling: ApiSpelling$Type;
declare class FlagMeta$Type extends MessageType<FlagMeta> {
    constructor();
    create(value?: PartialMessage<FlagMeta>): FlagMeta;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: FlagMeta): FlagMeta;
    internalBinaryWrite(message: FlagMeta, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message easytier.FlagMeta
 */
export declare const FlagMeta: FlagMeta$Type;
export {};
