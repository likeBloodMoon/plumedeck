//! Large blocks, which here are pictures, come straight from Windows and go
//! straight back. The heap would keep some of them for later, and later may
//! never come.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;

const LARGE: usize = 128 << 10;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualAlloc(at: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    fn VirtualFree(at: *mut c_void, size: usize, kind: u32) -> i32;
}

pub struct Direct;

// SAFETY: a block's size decides who owns it, and Rust hands the same size
// back when it frees one. VirtualAlloc gives zeroed memory on 64 KB borders,
// enough for any alignment asked for here.
unsafe impl GlobalAlloc for Direct {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.size() < LARGE {
            return unsafe { System.alloc(l) };
        }
        // Reserve and commit; read and write.
        unsafe { VirtualAlloc(std::ptr::null_mut(), l.size(), 0x3000, 4).cast() }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if l.size() < LARGE {
            return unsafe { System.dealloc(p, l) };
        }
        unsafe { VirtualFree(p.cast(), 0, 0x8000) };
    }
}
