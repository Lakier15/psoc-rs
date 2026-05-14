//! Proc macros for use by drivers
// Copyright (c) 2026, Infineon Technologies AG or an affiliate of Infineon Technologies AG.
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except
// in compliance with the License. You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software distributed under the
// License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either
// express or implied. See the License for the specific language governing permissions and
// limitations under the License.

use proc_macro::TokenStream;

mod hsiom;
mod optional_interrupt;

/// Declares an optional interrupt handler. The interrupt handler will be included only if
/// referenced in post-monomrphized code using the [`require_interrupt!`] macro:
///
///
/// ```rust
/// use macros::*;
///
/// impl<T> SomeDriver<T> {
///     fn do_something_with_interrupt(&mut self) {
///         require_interrupt!(IOSS_INTERRUPTS_GPIO_0);
///     }
/// }
///
/// #[optional_interrupt]
/// fn IOSS_INTERRUPTS_GPIO_0() {
///     // ...
/// }
/// ```
///
/// Takes an optional format string, allowing the interrupt to use a vector name distinct from the
/// function name. This is useful for defining interrupt handlers from macros:
///
/// ```rust
/// macro_rules! impl_port {
///     ($port:literal) => {
///         #[optional_interrupt("IOSS_INTERRUPTS_GPIO_{}", $port)]
///         fn handle_interrupt() {
///             // ...
///         }
///     }
/// }
/// ```
///
/// All format arguments must be string or integer literals.
///
/// ## Detailed explanation
///
/// Some drivers internally define and use interrupt handlers. We could declare driver-provided
/// interrupt handlers using the normal cortex-m-rt interrupt macro:
///
/// ```rust
/// use crate::die::interrupt;
/// #[interrupt]
/// fn IOSS_INTERRUPTS_GPIO_0() {
///     // ...
/// }
/// ```
///
/// However. this creates an interrupt handler that is unconditionally included in the final
/// binary, even if the particular driver is not needed by the application.
/// This is problematic: unneed interrupt handlers waste flash, and prevent the user from
/// providing their own interrupt handler.
///
/// For instance: consider the GPIO driver, which supports async using interrupts. If we define
/// those interrupts for 15 ports, then an application which doesn't use async has 15 unneeded
/// interrupt handlers + all static variables referenced by those handlers, *and* users can't
/// define their own GPIO interrupts. (Also, consider that users might want to use async on some
/// ports and custom interrupt handlers on other ports.)
///
/// So, we provide a modified version of cortex-m-rt's interrupt macro, called
/// `#[optional_interrupt]`.  The implementation takes advantage of generic monomorphization: if an
/// invocation of [`require_interrupt!`] is ever compiled to assembly, the referenced interrupt
/// handler will be present in the final binary. But if the only uses of [`require_interrupt!`] are
/// from generic code, and that generic code is never instantiated by the user application, then
/// the function will not be monomorphized and thus never emitted as assembly.
///
/// ## Implementation details
///
/// The output of this macro looks like this:
///
/// ```rust
/// fn interrupt_handler() {
///     // ...
/// }
///
/// #[inline(never)]
/// unsafe fn interrupt_handler_reference<T>() {
///     unsafe {
///         core::arch::asm!(
///             ".ifndef _exported_<mangled name of interrupt_handler>"
///             "   .set _exported_<mangled name of interrupt_handler>, 1"
///             "   .pushsection .text.<mangled name of interrupt_handler>, \"axG\", %progbits, <mangled name of interrupt_handler>, comdat",
///             "   .globl IOSS_INTERRUPTS_GPIO_0",
///             "   .thumb_func",
///             "IOSS_INTERRUPTS_GPIO_0:",
///             "   b <mangled name of interrupt_handler>",
///             "   .popsection",
///             ".endif",
///             options(nomem, nostack),
///         );
///     }
/// }
/// ```
///
/// The output of the [`require_interrupt!`] macro looks like this:
///
/// ```rust
/// unsafe {
///     core::arch::asm!("/* {} */", sym interrupt_handler_reference::<()>,
///     options(nomem, nostack));
/// }
/// ```
///
/// The `interrupt_handler_reference` function does not do anything; but it contains assembly code
/// that reexports the interrupt handler using its vector symbol. Since this function is generic,
/// this ensures that the interrupt handler is only reexported if it is referenced post-mono. The
/// [`require_interrupt!`] macro creates a no-op reference to `interrupt_handler_reference`.
///
/// This function is written to be resilient regardless of codegen unit partitioning:
///
/// - We use a branch instead of a symbol alias in case `interrupt_handler_reference` and
///   `interrupt_handler` are placed in different CGUs, as it is not possible to define an alias
///   of a symbol placed in another CGU. (One might think we could avoid this by putting the
///   inline assembly in the interrupt handler itself (and making the interrupt handler generic),
///   but the compiler is allowed to outline inline assembly into a different CGU.
/// - We place an .ifndef guard around the declaration in case the function is monomorphized
///   multiple times within the same CGU.
/// - We place the symbol in a COMDAT section, so in the event the symbol is monomorphized into
///   multiple CGUs, the linker will arbitrarily pick one and discard the others.
///   See <https://maskray.me/blog/2021-07-25-comdat-and-section-group>
/// - The symbol is strongly exported (`.globl`), so that it will conflict with any definition not
///   in the same COMDAT group, including application-defined interrupt handlers and other
///   driver-defined handlers for the same interrupt. (Note that the COMDAT group & ifdef name both
///   use the mangled name of the interrupt handler, to ensure the latter case.)
///
/// All of this ensures that, under all circumstances:
///
///  1) Unneeded interrupt handlers are not emitted, so they don't take up flash space.
///  2) Unneeded interrupt handlers don't prevent the user from defining their own.
///  3) if an application tries to define an interrupt handler for an interrupt that's also handled
///     by a driver, it will cause a symbol redefinition error.
#[proc_macro_attribute]
pub fn optional_interrupt(args: TokenStream, input: TokenStream) -> TokenStream {
    optional_interrupt::optional_interrupt(args, input)
}

#[proc_macro]
pub fn require_interrupt(item: TokenStream) -> TokenStream {
    optional_interrupt::require_interrupt(item)
}

/// Defines modes and traits for HSIOM pin mappings.
///
/// Example:
///
/// ```rs
/// use psoc_rs::gpio;
///
/// hsiom!(UartTx<N>, scb.uart_tx, gpio::mode::Strong);
/// ```
///
/// expands to:
///
/// ```rs
/// use psoc_rs::gpio;
///
/// #[derive(Clone, Copy)]
/// pub struct UartTx<const N: u8>;
/// impl gpio::PinMode for UartTx<0> {
///     const DRIVE_MODE: gpio::DriveMode = gpio::DriveMode::Strong;
///     const INPUT_BUFFER: bool = false;
///     const IO_SELECTOR: gpio::IoSelector = gpio::IoSelector::Act4;
/// }
///
/// pub trait UartTxPin<const N: u8> {}
/// impl UartTxPin<0> for gpio::Pin<9, 3, UartTx<0>>  {}
///
/// // ...
///
///
/// ```
#[proc_macro]
pub fn hsiom(args: TokenStream) -> TokenStream {
    hsiom::hsiom(args)
}
