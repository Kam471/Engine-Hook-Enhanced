//! The PC DirectStorage 1.4 interfaces this backend calls (`dstorage.h`,
//! SDK version 400), declared by vtable order. Only the slots the loader
//! uses are called; the others are declared so the order is the header's.
//!
//! Struct layouts are asserted here against what the C++ compiler makes of
//! the header; `tests_header.rs` reads the vendored header itself and checks
//! every interface id, base, method order and constant.

#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::mem::offset_of;

use windows::core::{GUID, HRESULT, IUnknown, PCSTR, PCWSTR};

/// `DSTORAGE_QUEUE_DESC`: a queue of `CreateQueue`, which takes uncompressed,
/// GDeflate and every application format on one queue.
#[repr(C)]
pub struct QueueDesc {
    pub source_type: u64,
    pub capacity: u16,
    pub priority: i8,
    pub name: *const u8,
    pub device: *mut c_void,
}

const _: () = {
    assert!(size_of::<QueueDesc>() == 32);
    assert!(offset_of!(QueueDesc, capacity) == 8 && offset_of!(QueueDesc, priority) == 10);
    assert!(offset_of!(QueueDesc, name) == 16 && offset_of!(QueueDesc, device) == 24);
};

/// `DSTORAGE_QUEUE_INFO`: the creation descriptor, then the queue's empty
/// slots (`capacity - 1` when empty: one slot tells empty from full) and the
/// entries left before DirectStorage submits on its own. Every enqueued
/// entry (request, status write, signal) takes one slot until it completes;
/// an enqueue with no empty slot blocks (`IDStorageQueue::EnqueueRequest`,
/// `EnqueueStatus`, `EnqueueSignal` reference pages).
#[repr(C)]
pub struct QueueInfo {
    /// `DSTORAGE_QUEUE_DESC`, not read here.
    pub desc: [u64; 4],
    pub empty_slots: u16,
    pub until_auto_submit: u16,
}

const _: () = {
    assert!(size_of::<QueueInfo>() == 40);
    assert!(offset_of!(QueueInfo, empty_slots) == 32 && offset_of!(QueueInfo, until_auto_submit) == 34);
};

/// `DSTORAGE_REQUEST_SOURCE_FILE`.
pub const SOURCE_FILE: u64 = 0;
/// `DSTORAGE_PRIORITY_NORMAL`.
pub const PRIORITY_NORMAL: i8 = 0;
/// `DSTORAGE_MIN_QUEUE_CAPACITY`.
pub const MIN_CAPACITY: u16 = 0x80;
/// `DSTORAGE_MAX_QUEUE_CAPACITY`.
pub const MAX_CAPACITY: u16 = 0x2000;
/// `DSTORAGE_COMPRESSION_FORMAT_GDEFLATE`.
pub const FORMAT_GDEFLATE: u64 = 1;
/// `DSTORAGE_CUSTOM_COMPRESSION_0`: here blocks that threads of
/// ours unpack (`cpu.rs`).
pub const FORMAT_CPU: u64 = 0x80;
/// `DSTORAGE_REQUEST_DESTINATION_BUFFER`.
pub const DESTINATION_BUFFER: u64 = 1;
/// `DSTORAGE_REQUEST_DESTINATION_MULTIPLE_SUBRESOURCES_RANGE`.
pub const DESTINATION_SUBRESOURCES_RANGE: u64 = 5;

/// `DSTORAGE_REQUEST` (`dstorage.h` 601-640): options (two words: format
/// and GACL transform in the first, source type bit 0 and destination type
/// bits 1-7 in the second), source union (24 bytes), destination union
/// (40 bytes), uncompressed size, cancellation tag, name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request {
    pub options: [u64; 2],
    pub source: [u64; 3],
    pub destination: [u64; 5],
    pub uncompressed_size: u32,
    pub _pad: u32,
    pub cancellation_tag: u64,
    pub name: *const u8,
}

const _: () = {
    assert!(size_of::<Request>() == 104);
    assert!(offset_of!(Request, source) == 16 && offset_of!(Request, destination) == 40);
    assert!(offset_of!(Request, uncompressed_size) == 80 && offset_of!(Request, cancellation_tag) == 88);
    assert!(offset_of!(Request, name) == 96);
};

/// `DSTORAGE_ERROR_RECORD` as a failed request fills it: how many commands
/// failed since the last read, and the first of them.
#[repr(C)]
pub struct ErrorRecord {
    pub failures: u32,
    pub _pad: u32,
    pub hresult: i32,
    /// `DSTORAGE_COMMAND_TYPE`: what follows is a request's only for
    /// [`COMMAND_REQUEST`].
    pub command: i32,
    pub file_name: [u16; 260],
    pub request_name: [u8; 64],
    pub request: Request,
}

const _: () = {
    assert!(size_of::<ErrorRecord>() == 704);
    assert!(offset_of!(ErrorRecord, hresult) == 8 && offset_of!(ErrorRecord, command) == 12);
    assert!(offset_of!(ErrorRecord, file_name) == 16 && offset_of!(ErrorRecord, request_name) == 536);
    assert!(offset_of!(ErrorRecord, request) == 600);
};

/// `DSTORAGE_CUSTOM_DECOMPRESSION_REQUEST`: a read that landed in the runtime's
/// memory and waits for its unpacked bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomRequest {
    pub id: u64,
    pub format: u8,
    pub _reserved: [u8; 3],
    /// [`DEST_IN_UPLOAD_HEAP`].
    pub flags: u32,
    pub src_size: u64,
    pub src: *const u8,
    pub dst_size: u64,
    pub dst: *mut u8,
}

const _: () = {
    assert!(size_of::<CustomRequest>() == 48);
    assert!(offset_of!(CustomRequest, format) == 8 && offset_of!(CustomRequest, flags) == 12);
    assert!(offset_of!(CustomRequest, src_size) == 16 && offset_of!(CustomRequest, src) == 24);
    assert!(offset_of!(CustomRequest, dst_size) == 32 && offset_of!(CustomRequest, dst) == 40);
};

/// `DSTORAGE_CUSTOM_DECOMPRESSION_RESULT`.
#[repr(C)]
pub struct CustomResult {
    pub id: u64,
    pub result: HRESULT,
}

const _: () = assert!(size_of::<CustomResult>() == 16 && offset_of!(CustomResult, result) == 8);

/// `DSTORAGE_GET_REQUEST_FLAG_SELECT_CUSTOM`.
pub const SELECT_CUSTOM: u32 = 1;
/// `DSTORAGE_CUSTOM_DECOMPRESSION_FLAG_DEST_IN_UPLOAD_HEAP`.
#[cfg(test)]
pub const DEST_IN_UPLOAD_HEAP: u32 = 1;

/// `DSTORAGE_COMMAND_TYPE_REQUEST`.
pub const COMMAND_REQUEST: i32 = 0;

#[windows::core::interface("6924ea0c-c3cd-4826-b10a-f64f4ed927c1")]
pub unsafe trait IDStorageFactory: IUnknown {
    pub unsafe fn CreateQueue(&self, desc: *const QueueDesc, riid: *const GUID, out: *mut *mut c_void) -> HRESULT;
    pub unsafe fn OpenFile(&self, path: PCWSTR, riid: *const GUID, out: *mut *mut c_void) -> HRESULT;
    pub unsafe fn CreateStatusArray(&self, capacity: u32, name: PCSTR, riid: *const GUID, out: *mut *mut c_void) -> HRESULT;
    pub unsafe fn SetDebugFlags(&self, flags: u32);
    pub unsafe fn SetStagingBufferSize(&self, size: u32) -> HRESULT;
}

/// Version 1.4 (`dstorage.h`: SDK version 400) and later.
#[windows::core::interface("1e0da17e-b6d9-4c17-91b0-e57ae9bda12e")]
pub unsafe trait IDStorageFactory1: IDStorageFactory {
    pub unsafe fn CreateQueue1(&self, desc: *const c_void, riid: *const GUID, out: *mut *mut c_void) -> HRESULT;
}

#[windows::core::interface("5de95e7b-955a-4868-a73c-243b29f4b8da")]
pub unsafe trait IDStorageFile: IUnknown {
    pub unsafe fn Close(&self);
    pub unsafe fn GetFileInformation(&self, info: *mut c_void) -> HRESULT;
}

/// `IDStorageStatusArray` (`dstorage.h` 1070-1103): one entry per request
/// here, written once every request enqueued before it completed.
#[windows::core::interface("82397587-7cd5-453b-a02e-31379bd64656")]
pub unsafe trait IDStorageStatusArray: IUnknown {
    pub unsafe fn IsComplete(&self, index: u32) -> bool;
    pub unsafe fn GetHResult(&self, index: u32) -> HRESULT;
}

/// `E_PENDING`: a status entry whose requests have not completed.
pub const E_PENDING: i32 = 0x8000_000Au32 as i32;

#[windows::core::interface("cfdbd83f-9e06-4fda-8ea5-69042137f49b")]
pub unsafe trait IDStorageQueue: IUnknown {
    pub unsafe fn EnqueueRequest(&self, request: *const Request);
    pub unsafe fn EnqueueStatus(&self, status: *mut c_void, index: u32);
    pub unsafe fn EnqueueSignal(&self, fence: *mut c_void, value: u64);
    pub unsafe fn Submit(&self);
    pub unsafe fn CancelRequestsWithTag(&self, mask: u64, value: u64);
    pub unsafe fn Close(&self);
    pub unsafe fn GetErrorEvent(&self) -> *mut c_void;
    pub unsafe fn RetrieveErrorRecord(&self, record: *mut ErrorRecord);
    pub unsafe fn Query(&self, info: *mut QueueInfo);
}

#[windows::core::interface("dd2f482c-5eff-41e8-9c9e-d2374b278128")]
pub unsafe trait IDStorageQueue1: IDStorageQueue {
    pub unsafe fn EnqueueSetEvent(&self, event: *mut c_void);
}

#[windows::core::interface("b1c9d643-3a49-44a2-b46f-653649470d18")]
pub unsafe trait IDStorageQueue2: IDStorageQueue1 {
    /// `DSTORAGE_COMPRESSION_SUPPORT` flags for a compression format.
    pub unsafe fn GetCompressionSupport(&self, format: u8) -> u32;
}

/// The reads in an application format, handed out for unpacking. The factory
/// answers it to `QueryInterface`.
#[windows::core::interface("97179b2f-2c21-49ca-8291-4e1bf4a160df")]
pub unsafe trait IDStorageCustomDecompressionQueue: IUnknown {
    pub unsafe fn GetEvent(&self) -> *mut c_void;
    pub unsafe fn GetRequests(&self, max: u32, requests: *mut CustomRequest, count: *mut u32) -> HRESULT;
    pub unsafe fn SetRequestResults(&self, count: u32, results: *const CustomResult) -> HRESULT;
}

#[windows::core::interface("0d47c6c9-e61a-4706-93b4-68bfe3f4aa4a")]
pub unsafe trait IDStorageCustomDecompressionQueue1: IDStorageCustomDecompressionQueue {
    pub unsafe fn GetRequests1(&self, flags: u32, max: u32, requests: *mut CustomRequest, count: *mut u32) -> HRESULT;
}

/// `DSTORAGE_CONFIGURATION`: every field zero is DirectStorage's default.
#[repr(C)]
#[derive(Default)]
pub struct Configuration {
    pub submit_threads: u32,
    pub cpu_decompression_threads: i32,
    /// `BOOL`, as every field after it.
    pub force_mapping_layer: i32,
    pub disable_bypass_io: i32,
    pub disable_telemetry: i32,
    pub disable_gpu_metacommand: i32,
    pub disable_gpu_decompression: i32,
}

const _: () = assert!(size_of::<Configuration>() == 28 && offset_of!(Configuration, disable_telemetry) == 16);

/// `HRESULT WINAPI DStorageSetConfiguration(DSTORAGE_CONFIGURATION const*)`.
pub type SetConfiguration = unsafe extern "system" fn(*const Configuration) -> HRESULT;
/// `HRESULT WINAPI DStorageGetFactory(REFIID riid, void** ppv)`.
pub type GetFactory = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;

#[cfg(test)]
#[path = "tests_header.rs"]
mod tests;
