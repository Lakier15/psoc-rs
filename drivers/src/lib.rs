//! Rust drivers for PSOC devices
//!
//! This crate implements peripheral drivers for SoCs from Infineon's ModusToolbox platform. Do not
//! depend on this crate directly; use the `psoc-rs` crate instead, which configures and reexports
//! the appropriate drivers for your specific device.
//!
#![no_std]
#![warn(missing_docs, missing_debug_implementations)]

pub mod die;
pub mod gpio;
pub mod interrupt;
pub mod security;
pub mod sys;

/// Helper type used to mark structures as non-exhaustive without disabling struct update syntax.
///
/// This type is used within configuration structures whose fields may vary across driver and
/// hardware revisions. Instead of creating such a structure directly, use the `new()` or
/// `default()` function to obtain the default configuration and apply updates to that so that your
/// code will not break if ported to a different device or driver version.
///
/// ```rust
/// use mtb_drivers:::gpio::{PinConfig, PinState};
///
/// let my_pin_config = PinConfig {
///     initial_state: PinState::High,
///     ..PinConfig::new()
/// };
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NonExhaustive;

psoc_macros::hsiom!(UartTx<N>, scb.uart_tx, gpio::mode::Strong::<false>);
