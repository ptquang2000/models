#![cfg_attr(not(test), no_main)]

#[macro_use]
#[path = "models.rs"]
mod models;
use models::*;

#[cfg(test)]
#[path = "test_models.rs"]
mod test_models;

type BOOL = core::ffi::c_int;
type CHAR = core::ffi::c_char;
type HANDLE = *mut core::ffi::c_void;
type DWORD = core::ffi::c_ulong;
type LONG = core::ffi::c_long;
type LONGLONG = core::ffi::c_longlong;
type VOID = core::ffi::c_void;
type WORD = core::ffi::c_ushort;
type WCHAR = u16;
type UINT = core::ffi::c_uint;
type ULONG = core::ffi::c_ulong;

const MEM_COMMIT: DWORD = 0x00001000;
const MEM_RESERVE: DWORD = 0x00002000;
const PAGE_READWRITE: DWORD = 0x04;
const MEM_RELEASE: DWORD = 0x00008000;

const GENERIC_READ: DWORD = 0x80000000;
const FILE_SHARE_READ: DWORD = 0x00000001;
const OPEN_EXISTING: DWORD = 3;

const INVALID_HANDLE_VALUE: *mut core::ffi::c_void = -1isize as _;

fn debug_platform_initialize_platform_memory() -> PlatformMemory {
    let storage_size = megabytes!(1) + kilobytes!(64);
    let mut buffer = unsafe {
        VirtualAlloc(
            core::ptr::null_mut(),
            storage_size,
            MEM_RESERVE | MEM_COMMIT,
            PAGE_READWRITE,
        )
    };
    let mut numbers_arena = MemoryArena {
        base: buffer as _,
        size: storage_size,
        used: 0,
    };
    PlatformMemory {
        read_entire_file_stub: Some(debug_platform_read_entire_file),
        free_file_memory_stub: Some(debug_platform_free_file_memory),
        numbers_arena,
    }
}

fn debug_platform_read_entire_file(filename: &str) -> Option<(core::ptr::NonNull<()>, usize)> {
    debug_assert!(filename.ends_with('\0'));
    let mut result = None;
    unsafe {
        let file_handle = CreateFileA(
            filename.as_ptr() as _,
            GENERIC_READ,
            FILE_SHARE_READ,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            core::ptr::null_mut(),
        );
        if file_handle != INVALID_HANDLE_VALUE {
            let mut file_size = LargeInteger { quad_part: 0 };
            if GetFileSizeEx(file_handle, core::ptr::addr_of_mut!(file_size)) != 0 {
                let file_size = file_size.quad_part as _;
                let contents = VirtualAlloc(
                    core::ptr::null_mut(),
                    file_size,
                    MEM_RESERVE | MEM_COMMIT,
                    PAGE_READWRITE,
                );
                if !contents.is_null() {
                    let mut byte_reads = 0;
                    if ReadFile(
                        file_handle,
                        contents,
                        file_size as _,
                        core::ptr::addr_of_mut!(byte_reads),
                        core::ptr::null_mut(),
                    ) != 0
                        && byte_reads == file_size as _
                    {
                        result = Some((core::ptr::NonNull::new(contents as _).unwrap(), file_size));
                    } else {
                        VirtualFree(contents, 0, MEM_RELEASE);
                    }
                }
            }
        }
        CloseHandle(file_handle);
    }
    result
}

fn debug_platform_free_file_memory(memory: core::ptr::NonNull<()>, size: usize) {
    unsafe { VirtualFree(memory.as_ptr() as _, 0, MEM_RELEASE) };
}

#[repr(C)]
struct SecurityAttributes {
    length: DWORD,
    security_descriptor: *mut VOID,
    inherit_handle: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct LargeInteger_0 {
    low_part: DWORD,
    high_part: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct LargeInteger_1 {
    low_part: DWORD,
    high_part: LONG,
}

#[repr(C)]
union LargeInteger {
    anonymous: LargeInteger_0,
    u: LargeInteger_1,
    quad_part: LONGLONG,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
struct Overlapped_0_0 {
    offset: DWORD,
    offset_high: DWORD,
}

#[repr(C)]
union Overlapped_0 {
    anonymous: Overlapped_0_0,
    pointer: *mut VOID,
}

#[repr(C)]
struct Overlapped {
    internal: *mut ULONG,
    internal_high: *mut ULONG,
    anonymous: Overlapped_0,
    event: HANDLE,
}

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(
        address: *mut VOID,
        size: usize,
        allocation_type: DWORD,
        protect: DWORD,
    ) -> *mut VOID;
    fn VirtualFree(address: *mut VOID, size: usize, free_type: DWORD) -> BOOL;

    fn CreateFileA(
        file_name: *mut VOID,
        desired_Access: DWORD,
        share_mode: DWORD,
        security_attributes: *mut SecurityAttributes,
        creation_disposition: DWORD,
        flags_and_attributes: DWORD,
        template_file: HANDLE,
    ) -> HANDLE;
    fn GetFileSizeEx(file: HANDLE, file_size: *mut LargeInteger) -> BOOL;
    fn ReadFile(
        file: HANDLE,
        buffer: *mut VOID,
        number_of_bytes_to_read: DWORD,
        number_of_bytes_read: *mut DWORD,
        overlapped: *mut Overlapped,
    ) -> BOOL;

    fn CloseHandle(object: HANDLE) -> BOOL;
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn main(
    argc: core::ffi::c_int,
    argv: *const *const core::ffi::c_char,
) -> core::ffi::c_int {
    0
}
