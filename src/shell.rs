use crate::arch::x86_64::cpu;
use crate::mem;

const MAX_LINE: usize = 256;

pub fn run() -> ! {
    println!();
    println!("type help for a list of commands");
    println!();

    let mut buffer = [0u8; MAX_LINE];
    loop {
        print!("phronix> ");
        if let Some(line) = read_line(&mut buffer) {
            execute(line);
        }
    }
}

fn read_line(buffer: &mut [u8]) -> Option<&str> {
    let mut len = 0usize;

    loop {
        let key = crate::uefi::input::read_key();
        match key {
            0x000d | 0x000a => {
                println!();
                return core::str::from_utf8(&buffer[..len]).ok();
            }
            0x0008 | 0x007f => {
                if len > 0 {
                    len -= 1;
                    print!("\u{8} \u{8}");
                }
            }
            other if (0x20..0x7f).contains(&other) && len < buffer.len() => {
                buffer[len] = other as u8;
                len += 1;
                print!("{}", other as u8 as char);
            }
            _ => {}
        }
    }
}

fn execute(line: &str) {
    let line = line.trim();
    if line.is_empty() {
        return;
    }

    let mut words = line.split_whitespace();
    let command = words.next().unwrap_or("");

    match command {
        "help" => {
            println!("help          show this text");
            println!("echo <text>   print text back");
            println!("uname         system name and version");
            println!("cpu           processor vendor and model");
            println!("mem           heap and firmware memory report");
            println!("clear         clear the screen");
            println!("reboot        reset the machine");
            println!("halt          stop the cpu");
            println!("panic         crash on purpose");
        }
        "echo" => {
            let rest = line.strip_prefix("echo").unwrap_or("").trim_start();
            println!("{}", rest);
        }
        "uname" => println!("Phronix phronix 0.1.0 x86_64"),
        "cpu" => {
            let vendor_bytes = cpu::vendor();
            let vendor = core::str::from_utf8(&vendor_bytes).unwrap_or("unknown");
            let brand_bytes = cpu::brand();
            let end = brand_bytes
                .iter()
                .position(|&byte| byte == 0)
                .unwrap_or(brand_bytes.len());
            let brand = core::str::from_utf8(&brand_bytes[..end])
                .unwrap_or("")
                .trim();
            if brand.is_empty() {
                println!("cpu: {}", vendor);
            } else {
                println!("cpu: {} {}", vendor, brand);
            }
        }
        "mem" => mem::print_report(),
        "clear" => crate::uefi::console::clear(),
        "reboot" => {
            println!("restarting");
            crate::uefi::reset();
        }
        "halt" => {
            println!("halted");
            crate::arch::x86_64::halt();
        }
        "panic" => panic!("asked nicely"),
        other => println!("{}: command not found", other),
    }
}
