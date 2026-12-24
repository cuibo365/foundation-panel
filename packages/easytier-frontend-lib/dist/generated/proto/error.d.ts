import { BinaryWriteOptions, IBinaryWriter, BinaryReadOptions, IBinaryReader, PartialMessage, MessageType } from '@protobuf-ts/runtime';
/**
 * @generated from protobuf message error.OtherError
 */
export interface OtherError {
    /**
     * @generated from protobuf field: string error_message = 1
     */
    error_message: string;
}
/**
 * @generated from protobuf message error.InvalidMethodIndex
 */
export interface InvalidMethodIndex {
    /**
     * @generated from protobuf field: string service_name = 1
     */
    service_name: string;
    /**
     * @generated from protobuf field: uint32 method_index = 2
     */
    method_index: number;
}
/**
 * @generated from protobuf message error.InvalidService
 */
export interface InvalidService {
    /**
     * @generated from protobuf field: string service_name = 1
     */
    service_name: string;
}
/**
 * @generated from protobuf message error.ProstDecodeError
 */
export interface ProstDecodeError {
}
/**
 * @generated from protobuf message error.ProstEncodeError
 */
export interface ProstEncodeError {
}
/**
 * @generated from protobuf message error.ExecuteError
 */
export interface ExecuteError {
    /**
     * @generated from protobuf field: string error_message = 1
     */
    error_message: string;
}
/**
 * @generated from protobuf message error.MalformatRpcPacket
 */
export interface MalformatRpcPacket {
    /**
     * @generated from protobuf field: string error_message = 1
     */
    error_message: string;
}
/**
 * @generated from protobuf message error.Timeout
 */
export interface Timeout {
    /**
     * @generated from protobuf field: string error_message = 1
     */
    error_message: string;
}
/**
 * @generated from protobuf message error.Error
 */
export interface Error {
    /**
     * @generated from protobuf oneof: error_kind
     */
    error_kind: {
        oneofKind: "other_error";
        /**
         * @generated from protobuf field: error.OtherError other_error = 1
         */
        other_error: OtherError;
    } | {
        oneofKind: "invalid_method_index";
        /**
         * @generated from protobuf field: error.InvalidMethodIndex invalid_method_index = 2
         */
        invalid_method_index: InvalidMethodIndex;
    } | {
        oneofKind: "invalid_service";
        /**
         * @generated from protobuf field: error.InvalidService invalid_service = 3
         */
        invalid_service: InvalidService;
    } | {
        oneofKind: "prost_decode_error";
        /**
         * @generated from protobuf field: error.ProstDecodeError prost_decode_error = 4
         */
        prost_decode_error: ProstDecodeError;
    } | {
        oneofKind: "prost_encode_error";
        /**
         * @generated from protobuf field: error.ProstEncodeError prost_encode_error = 5
         */
        prost_encode_error: ProstEncodeError;
    } | {
        oneofKind: "execute_error";
        /**
         * @generated from protobuf field: error.ExecuteError execute_error = 6
         */
        execute_error: ExecuteError;
    } | {
        oneofKind: "malformat_rpc_packet";
        /**
         * @generated from protobuf field: error.MalformatRpcPacket malformat_rpc_packet = 7
         */
        malformat_rpc_packet: MalformatRpcPacket;
    } | {
        oneofKind: "timeout";
        /**
         * @generated from protobuf field: error.Timeout timeout = 8
         */
        timeout: Timeout;
    } | {
        oneofKind: undefined;
    };
}
declare class OtherError$Type extends MessageType<OtherError> {
    constructor();
    create(value?: PartialMessage<OtherError>): OtherError;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: OtherError): OtherError;
    internalBinaryWrite(message: OtherError, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.OtherError
 */
export declare const OtherError: OtherError$Type;
declare class InvalidMethodIndex$Type extends MessageType<InvalidMethodIndex> {
    constructor();
    create(value?: PartialMessage<InvalidMethodIndex>): InvalidMethodIndex;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: InvalidMethodIndex): InvalidMethodIndex;
    internalBinaryWrite(message: InvalidMethodIndex, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.InvalidMethodIndex
 */
export declare const InvalidMethodIndex: InvalidMethodIndex$Type;
declare class InvalidService$Type extends MessageType<InvalidService> {
    constructor();
    create(value?: PartialMessage<InvalidService>): InvalidService;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: InvalidService): InvalidService;
    internalBinaryWrite(message: InvalidService, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.InvalidService
 */
export declare const InvalidService: InvalidService$Type;
declare class ProstDecodeError$Type extends MessageType<ProstDecodeError> {
    constructor();
    create(value?: PartialMessage<ProstDecodeError>): ProstDecodeError;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ProstDecodeError): ProstDecodeError;
    internalBinaryWrite(message: ProstDecodeError, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.ProstDecodeError
 */
export declare const ProstDecodeError: ProstDecodeError$Type;
declare class ProstEncodeError$Type extends MessageType<ProstEncodeError> {
    constructor();
    create(value?: PartialMessage<ProstEncodeError>): ProstEncodeError;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ProstEncodeError): ProstEncodeError;
    internalBinaryWrite(message: ProstEncodeError, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.ProstEncodeError
 */
export declare const ProstEncodeError: ProstEncodeError$Type;
declare class ExecuteError$Type extends MessageType<ExecuteError> {
    constructor();
    create(value?: PartialMessage<ExecuteError>): ExecuteError;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: ExecuteError): ExecuteError;
    internalBinaryWrite(message: ExecuteError, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.ExecuteError
 */
export declare const ExecuteError: ExecuteError$Type;
declare class MalformatRpcPacket$Type extends MessageType<MalformatRpcPacket> {
    constructor();
    create(value?: PartialMessage<MalformatRpcPacket>): MalformatRpcPacket;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: MalformatRpcPacket): MalformatRpcPacket;
    internalBinaryWrite(message: MalformatRpcPacket, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.MalformatRpcPacket
 */
export declare const MalformatRpcPacket: MalformatRpcPacket$Type;
declare class Timeout$Type extends MessageType<Timeout> {
    constructor();
    create(value?: PartialMessage<Timeout>): Timeout;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Timeout): Timeout;
    internalBinaryWrite(message: Timeout, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.Timeout
 */
export declare const Timeout: Timeout$Type;
declare class Error$Type extends MessageType<Error> {
    constructor();
    create(value?: PartialMessage<Error>): Error;
    internalBinaryRead(reader: IBinaryReader, length: number, options: BinaryReadOptions, target?: Error): Error;
    internalBinaryWrite(message: Error, writer: IBinaryWriter, options: BinaryWriteOptions): IBinaryWriter;
}
/**
 * @generated MessageType for protobuf message error.Error
 */
export declare const Error: Error$Type;
export {};
