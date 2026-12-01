use core::sync::atomic::Ordering;

use super::{CON_IN, InputKey, is_error};

pub fn poll_key() -> Option<u16> {
    let con = CON_IN.load(Ordering::Acquire);
    if con.is_null() {
        return None;
    }

    let mut key = InputKey::default();
    let status = unsafe { ((*con).read_key_stroke)(con, &mut key) };
    if is_error(status) {
        None
    } else {
        Some(key.unicode_char)
    }
}

pub fn read_key() -> u16 {
    loop {
        if let Some(key) = poll_key() {
            return key;
        }
        crate::uefi::stall_us(1000);
    }
}
