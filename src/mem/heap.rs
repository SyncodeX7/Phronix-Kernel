use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::uefi::{self, Status};

const HEAP_PAGES: usize = 4096;

pub struct Heap;

impl Heap {
    pub const fn new() -> Self {
        Self
    }
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static SIZE: AtomicUsize = AtomicUsize::new(0);
static USED: AtomicUsize = AtomicUsize::new(0);
static LOCK: AtomicBool = AtomicBool::new(false);

pub fn init() -> Result<usize, Status> {
    let bs = uefi::boot_services();
    if bs.is_null() {
        return Err(usize::MAX);
    }

    let mut address: u64 = 0;
    let status = unsafe { ((*bs).allocate_pages)(0, 2, HEAP_PAGES, &mut address) };
    if uefi::is_error(status) {
        return Err(status);
    }

    let bytes = HEAP_PAGES * 4096;
    BASE.store(address as usize, Ordering::Release);
    SIZE.store(bytes, Ordering::Release);
    USED.store(0, Ordering::Release);
    Ok(bytes)
}

pub fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

pub fn size() -> usize {
    SIZE.load(Ordering::Acquire)
}

pub fn used() -> usize {
    USED.load(Ordering::Acquire)
}

fn lock() {
    while LOCK
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        core::hint::spin_loop();
    }
}

fn unlock() {
    LOCK.store(false, Ordering::Release);
}

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() == 0 {
            return null_mut();
        }

        lock();

        let base = BASE.load(Ordering::Relaxed);
        let size = SIZE.load(Ordering::Relaxed);
        let used = USED.load(Ordering::Relaxed);
        let align = layout.align();

        let start = match used.checked_add(align - 1) {
            Some(value) => (base + value) & !(align - 1),
            None => {
                unlock();
                return null_mut();
            }
        };
        let offset = match start.checked_sub(base) {
            Some(value) => value,
            None => {
                unlock();
                return null_mut();
            }
        };
        let end = match offset.checked_add(layout.size()) {
            Some(value) => value,
            None => {
                unlock();
                return null_mut();
            }
        };
        if end > size {
            unlock();
            return null_mut();
        }

        USED.store(end, Ordering::Relaxed);
        unlock();
        start as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}
