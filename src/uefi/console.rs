use core::fmt::{self, Write};
use core::sync::atomic::Ordering;

use crate::arch::x86_64::serial;

use super::CON_OUT;

pub fn _print(args: fmt::Arguments) {
    let mut writer = Writer;
    let _ = fmt::write(&mut writer, args);
}

pub fn clear() {
    let con = CON_OUT.load(Ordering::Acquire);
    if con.is_null() {
        serial::write_str("\x1b[2J\x1b[H");
        return;
    }
    unsafe {
        ((*con).set_attribute)(con, 0x07);
        ((*con).clear_screen)(con);
    }
}

struct Writer;

impl Writer {
    fn emit(&mut self, unit: u16) {
        let con = CON_OUT.load(Ordering::Acquire);
        let text = [unit, 0];
        unsafe {
            ((*con).output_string)(con, text.as_ptr());
        }
    }
}

impl Write for Writer {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if CON_OUT.load(Ordering::Acquire).is_null() {
            serial::write_str(text);
            return Ok(());
        }

        for ch in text.chars() {
            if ch == '\n' {
                self.emit('\r' as u16);
                self.emit('\n' as u16);
                continue;
            }
            let mut buf = [0u16; 2];
            for unit in ch.encode_utf16(&mut buf) {
                self.emit(*unit);
            }
        }
        Ok(())
    }
}
