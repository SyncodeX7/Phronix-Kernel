macro_rules! print {
    ($($arg:tt)*) => {
        $crate::uefi::console::_print(format_args!($($arg)*))
    };
}

macro_rules! println {
    () => {
        $crate::uefi::console::_print(format_args!("\n"))
    };
    ($($arg:tt)*) => {{
        $crate::uefi::console::_print(format_args!($($arg)*));
        $crate::uefi::console::_print(format_args!("\n"));
    }};
}
