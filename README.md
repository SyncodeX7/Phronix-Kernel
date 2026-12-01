# phronix

A Unix-like kernel for x86_64, written in Rust. The end goal is a small but complete POSIX system that boots to a usable shell. Redox is the main source of ideas: keep the structure simple, write it all in Rust, and make the interfaces explicit.

Right now Phronix is at the very beginning. It boots as a UEFI application, sets up serial and the text console, reads the firmware memory map, installs a bump allocator, and runs a small shell built into the kernel. The shell exists so kernel code can be exercised before there are user programs or a proper terminal layer.

## what works

- booting through My-UEFI-Bootloader
- the UEFI text console, with COM1 as a fallback when no console is present
- reading the load options from the bootloader
- firmware memory map reporting
- a basic allocator backed by pages claimed at boot
- an in-kernel shell with a handful of commands

There is no process model, virtual memory, VFS, or syscall interface yet. Those come next.

## building

The bootloader is a separate repository and needs to sit next to this one:

```
.
├── My-UEFI-Bootloader
└── Phronix-Kernel
```

Install the usual tools on Arch:

```
sudo pacman -S rustup nasm lld qemu-system-x86 edk2-ovmf dosfstools mtools
rustup target add x86_64-unknown-uefi
```

Build the kernel only:

```
make kernel
```

Build a 64 MiB FAT image with the bootloader, kernel, and loader config:

```
make image
```

Run it in QEMU with a window:

```
make run
```

Run it headless, with the serial port on the current terminal:

```
make headless
```

Run the boot test:

```
make test
```

The image ends up at `build/esp.img`. The bootloader menu waits three seconds and then starts `\EFI\Phronix\KERNEL.EFI`.

## layout

```
src/main.rs            entry point and panic handler
src/uefi/              firmware tables, console, keyboard, load options
src/arch/x86_64/       port io, serial, cpuid, halt
src/mem/               heap and memory map
src/shell.rs           the built-in command loop
boot/                  loader configuration copied into the image
scripts/               image and QEMU helpers
```

## license

GPLv3 or later. See LICENSE.
