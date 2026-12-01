#![no_std]
#![no_main]

extern crate alloc;

#[macro_use]
mod macros;

mod arch;
mod mem;
mod shell;
mod sync;
mod uefi;
mod vfs;

use core::panic::PanicInfo;

use uefi::{Handle, Status, SystemTable};

#[global_allocator]
static ALLOCATOR: mem::heap::Heap = mem::heap::Heap::new();

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(image: Handle, st: *mut SystemTable) -> Status {
    uefi::init(image, st);
    arch::x86_64::serial::init();
    uefi::console::clear();

    println!("phronix kernel 0.1.0");
    println!("booting on x86_64");
    println!();

    match mem::heap::init() {
        Ok(bytes) => println!("heap: {} KiB at {:#x}", bytes / 1024, mem::heap::base()),
        Err(status) => {
            println!("heap setup failed: {:#x}", status);
            arch::x86_64::halt();
        }
    }

    match uefi::load_options() {
        Some(cmdline) => println!("cmdline: {}", cmdline),
        None => println!("cmdline: (none)"),
    }

    mem::map::print_summary();

    let fs = vfs::FileSystem::new();
    shell::run(&fs);
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!();
    println!("panic: {}", info);
    crate::arch::x86_64::halt();
}
