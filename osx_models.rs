#![cfg_attr(not(test), no_main)]

#[macro_use]
#[path = "models.rs"]
mod models;
use models::*;

#[cfg(test)]
#[path = "test_models.rs"]
mod test_models;

const PROT_READ: core::ffi::c_int = 0x1;
const PROT_WRITE: core::ffi::c_int = 0x2;

const O_RDONLY: core::ffi::c_int = 0x0000;
const S_IRUSR: core::ffi::c_int = 0x0000400;
const S_IRGRP: core::ffi::c_int = 0x0000040;
const S_IROTH: core::ffi::c_int = 0x0000004;

const SEEK_END: core::ffi::c_int = 2;

const MAP_PRIVATE: core::ffi::c_int = 0x02;
const MAP_ANON: core::ffi::c_int = 0x1000;
const MAP_FAILED: *mut core::ffi::c_void = (-1isize) as *mut core::ffi::c_void;

fn debug_platform_initialize_platform_memory() -> PlatformMemory {
    let storage_size = megabytes!(1) + kilobytes!(64);
    let mut buffer = unsafe {
        mmap(
            core::ptr::null_mut(),
            storage_size,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANON,
            -1,
            0,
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
        let fd = open(
            filename.as_ptr() as *const _,
            O_RDONLY,
            S_IRUSR | S_IRGRP | S_IROTH,
        );
        if fd != -1 {
            let size = lseek(fd, 0, SEEK_END);
            if size != -1 {
                let addr = mmap(
                    core::ptr::null_mut(),
                    size as usize,
                    PROT_READ | PROT_WRITE,
                    MAP_PRIVATE,
                    fd,
                    0,
                );
                if addr != MAP_FAILED {
                    result = Some((core::ptr::NonNull::new(addr as _).unwrap(), size as usize));
                }
            }
            close(fd);
        }
    }
    result
}

fn debug_platform_free_file_memory(memory: core::ptr::NonNull<()>, size: usize) {
    unsafe { munmap(memory.as_ptr() as _, size) };
}

#[link_name = "c"]
extern "C" {
    fn mmap(
        addr: *mut core::ffi::c_void,
        length: usize,
        prot: core::ffi::c_int,
        flags: core::ffi::c_int,
        fildes: core::ffi::c_int,
        offset: core::ffi::c_long,
    ) -> *mut core::ffi::c_void;
    fn munmap(addr: *mut core::ffi::c_void, len: usize) -> core::ffi::c_int;

    fn open(path: *const core::ffi::c_char, oflag: core::ffi::c_int, ...) -> core::ffi::c_int;
    fn close(fildes: core::ffi::c_int) -> core::ffi::c_int;
    fn lseek(
        fildes: core::ffi::c_int,
        offset: core::ffi::c_longlong,
        whence: core::ffi::c_int,
    ) -> core::ffi::c_longlong;
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn main(
    argc: core::ffi::c_int,
    argv: *const *const core::ffi::c_char,
) -> core::ffi::c_int {
    0
}
