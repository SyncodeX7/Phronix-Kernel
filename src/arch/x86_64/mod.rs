pub mod cpu;
pub mod io;
pub mod serial;

use core::arch::asm;

pub fn halt() -> ! {
    unsafe {
        asm!("cli");
    }
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}
