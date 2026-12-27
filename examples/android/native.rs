//! Original, dependency-free native payloads for delivery tests only.
#![no_std]

#[cfg(anchor)]
#[no_mangle]
pub extern "C" fn anchor() -> i32 {
    1
}

#[cfg(any(voice, large))]
#[no_mangle]
pub extern "C" fn voice_sample_rate() -> i32 {
    48_000
}

// Deterministic, hard-to-compress sample data for the ARM64 growth case.
#[cfg(large)]
#[no_mangle]
pub static VOICE_TABLE: [u8; 65536] = {
    let mut data = [0; 65536];
    let mut sample = 1u32;
    let mut i = 0;
    while i < data.len() {
        sample = sample.wrapping_mul(1664525).wrapping_add(1013904223);
        data[i] = (sample >> 24) as u8;
        i += 1;
    }
    data
};
