//! System Resources Subsystem (SRSS) drivers

use core::arch::asm;

pub mod clock;
pub mod watchdog;

#[cfg(feature = "embassy-time")]
pub mod embassy_time;

/// Delays for at least the specified number of cycles.
pub fn delay_cycles(cycles: u32) {
    let i = cycles / 4 + 1;
    unsafe {
        asm!(
            ".p2align 3",
            "1:",
            "  adds {i}, {i}, 1",    // 1 cycle
            "  subs {i}, {i}, 2",    // 1 cycle
            "  bne  1b",             // 2 cycles (if taken)
            i = inout(reg) i => _,
            options(nomem, nostack)
        );
    }
}

/// Delays for at least the specified number of microseconds.
pub fn delay_microseconds(microseconds: u64) {
    let mut cycles = (clock::current_cpu_frequency() / 1_000_000) as u64 * microseconds;
    while cycles > u32::MAX as u64 {
        delay_cycles(u32::MAX);
        cycles -= 1 << 32;
    }
    delay_cycles(cycles as u32);
}
