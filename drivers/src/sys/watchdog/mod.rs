//! Watchdog timers.
//!
//! PSOC devices have two types of watchdog timers: the WDT and the multi-counter WDT. A WDT is a
//! basic 16- or 32-bit timer (depending on the device) that can generate an interrupt or reset
//! when reaching a match value. A MCWDT is a more advanced timer supporting multiple counters that
//! can be run independently or chained together, various types of overflow and alarm events,

/// Multi-counter watchdog timers.
pub mod mcwdt;

/// Watchdog timer.
pub mod wdt;
