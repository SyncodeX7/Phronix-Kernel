use core::arch::x86_64::__cpuid;

pub fn vendor() -> [u8; 12] {
    let info = __cpuid(0);
    let mut out = [0u8; 12];
    out[0..4].copy_from_slice(&info.ebx.to_le_bytes());
    out[4..8].copy_from_slice(&info.edx.to_le_bytes());
    out[8..12].copy_from_slice(&info.ecx.to_le_bytes());
    out
}

pub fn brand() -> [u8; 48] {
    let mut out = [0u8; 48];
    let highest = __cpuid(0x8000_0000).eax;
    if highest < 0x8000_0004 {
        return out;
    }

    for index in 0..3 {
        let info = __cpuid(0x8000_0002 + index);
        let base = index as usize * 16;
        out[base..base + 4].copy_from_slice(&info.eax.to_le_bytes());
        out[base + 4..base + 8].copy_from_slice(&info.ebx.to_le_bytes());
        out[base + 8..base + 12].copy_from_slice(&info.ecx.to_le_bytes());
        out[base + 12..base + 16].copy_from_slice(&info.edx.to_le_bytes());
    }

    out
}
