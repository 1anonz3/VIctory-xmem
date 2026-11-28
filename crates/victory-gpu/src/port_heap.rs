use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::OnceLock;

pub(crate) struct PortHeap;

#[inline]
fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        unsafe extern "system" { fn GetEnvironmentVariableA(name: *const u8, value: *mut u8, size: u32) -> u32; }
        let mut value = [0; 2];
        let size = unsafe { GetEnvironmentVariableA(c"VICTORY_PORT_HEAP".as_ptr().cast(), value.as_mut_ptr(), 2) };
        size == 1 && value[0] == b'1'
    })
}

unsafe impl GlobalAlloc for PortHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { if enabled() { mimalloc::MiMalloc.alloc(layout) } else { System.alloc(layout) } }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe { if enabled() { mimalloc::MiMalloc.alloc_zeroed(layout) } else { System.alloc_zeroed(layout) } }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { if enabled() { mimalloc::MiMalloc.dealloc(ptr, layout) } else { System.dealloc(ptr, layout) } }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { if enabled() { mimalloc::MiMalloc.realloc(ptr, layout, size) } else { System.realloc(ptr, layout, size) } }
    }
}

#[cfg(not(feature = "diagnostics"))]
#[global_allocator]
static HEAP: PortHeap = PortHeap;
