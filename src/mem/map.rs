use core::ffi::c_void;
use core::ptr::null_mut;

use crate::uefi::{self, MemoryDescriptor};

const PAGE_SIZE: u64 = 4096;

struct Summary {
    usable: u64,
    mapped: u64,
    regions: usize,
}

pub fn print_summary() {
    match snapshot() {
        Some(summary) => println!(
            "memory: {} MiB usable of {} MiB mapped in {} regions",
            summary.usable / (1024 * 1024),
            summary.mapped / (1024 * 1024),
            summary.regions
        ),
        None => println!("memory: could not read the firmware map"),
    }
}

fn snapshot() -> Option<Summary> {
    let bs = uefi::boot_services();
    if bs.is_null() {
        return None;
    }

    unsafe {
        let mut size = 0usize;
        let mut key = 0usize;
        let mut descriptor_size = 0usize;
        let mut version = 0u32;
        ((*bs).get_memory_map)(
            &mut size,
            null_mut(),
            &mut key,
            &mut descriptor_size,
            &mut version,
        );
        if size == 0 || descriptor_size == 0 {
            return None;
        }

        let capacity = size + descriptor_size * 8;
        let mut buffer: *mut c_void = null_mut();
        let status = ((*bs).allocate_pool)(2, capacity, &mut buffer);
        if uefi::is_error(status) || buffer.is_null() {
            return None;
        }

        let mut map_size = capacity;
        let status = ((*bs).get_memory_map)(
            &mut map_size,
            buffer as *mut MemoryDescriptor,
            &mut key,
            &mut descriptor_size,
            &mut version,
        );
        if uefi::is_error(status) {
            ((*bs).free_pool)(buffer);
            return None;
        }

        let mut summary = Summary {
            usable: 0,
            mapped: 0,
            regions: 0,
        };
        let count = map_size / descriptor_size;
        let mut cursor = buffer as *const u8;

        for _ in 0..count {
            let descriptor = &*(cursor as *const MemoryDescriptor);
            let bytes = descriptor.number_of_pages * PAGE_SIZE;
            summary.mapped += bytes;
            match descriptor.kind {
                1 | 2 | 3 | 4 | 7 => summary.usable += bytes,
                _ => {}
            }
            summary.regions += 1;
            cursor = cursor.add(descriptor_size);
        }

        ((*bs).free_pool)(buffer);
        Some(summary)
    }
}
