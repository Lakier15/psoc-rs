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

use core::{marker::PhantomData, ops::Deref};

#[cfg(any(mxs40ssrss, mxs22srss))]
use crate::regs::srss::mcwdt_struct::mcwdt_config::{WdtLowerMode0, WdtLowerMode1};
use crate::{
    regs::{
        self, AsPtr, RegisterValue,
        srss::{
            McwdtStruct,
            mcwdt_struct::{
                mcwdt_config::{WdtMode0, WdtMode1, WdtMode2},
                mcwdt_lock,
            },
        },
    },
    security::{self, Security, WithSecurity},
};

/// A multi-counter watchdog timer.
///
/// The MCWDT contains three independent sub-counters: two 16-bit counters and one 32-bit counter.
/// The sub-counters can be cascaded together (counter 0 into counter 1, counter 1 into counter 2).
/// The 16-bit counters can generate an interrupt or reset the device on match. The 32-bit counter
/// can only generate an interrupt.
///
#[cfg_attr(
    any(mxs40ssrss, mxs22srss),
    doc = "The 16-bit sub-counters additionally support a configurable lower limit; servicing"
)]
#[cfg_attr(
    any(mxs40ssrss, mxs22srss),
    doc = "the watchdog before the counter reaches the lower limit can raise an interrupt or"
)]
#[cfg_attr(any(mxs40ssrss, mxs22srss), doc = "reset the device.")]
///
/// `N` selects which MCWDT instance is driven.
#[non_exhaustive]
#[derive(Debug)]
pub struct MultiWdt<const N: u8, Sec: Security = security::Default>(Sec);

impl<const N: u8> MultiWdt<N> {
    /// Unsafely creates the MCWDT driver instance.
    ///
    /// # Safety
    ///
    /// The caller is responsible for ensuring the hardware is present on the device, configured
    /// correctly, and not accessed concurrently.
    pub const unsafe fn steal() -> Self {
        cfg_select! {
            not(mcwdt1) => {
                const { assert!(N == 0, "this device only has a single MCWDT") };
            }
            _ => {}
        }
        Self(security::DEFAULT)
    }
}

impl<const N: u8, Sec: Security> MultiWdt<N, Sec> {
    /// Changes the security attribute which will be used to access this MCWDT.
    pub const fn with_security<New: Security>(self, sec: New) -> MultiWdt<N, New> {
        MultiWdt(sec)
    }

    #[inline(always)]
    fn regs(&self) -> McwdtStruct {
        cfg_select! {
            not(any(mcwdt1, mxs22srss)) => {
                let _ = N;
                regs::SRSS.mcwdt_struct().with_security(self.0)
            }
            _ => {
                regs::SRSS.mcwdt_struct().get(N as usize).with_security(self.0)
            }
        }
    }

    #[inline(always)]
    fn erased(&self) -> AnyMultiWdt<'_> {
        AnyMultiWdt {
            regs: self.regs(),
            _p: PhantomData,
        }
    }

    /// Type-erases this MCWDT, returning an `AnyMultiWdt` with the static lifetime.
    pub fn into_erased(self) -> AnyMultiWdt<'static> {
        AnyMultiWdt {
            regs: self.regs(),
            _p: PhantomData,
        }
    }

    /// Type-erases this MCWDT, returning an `AnyMultiWdt` with a borrowed lifetime.
    pub fn as_erased(&mut self) -> AnyMultiWdt<'_> {
        self.erased()
    }

    /// Unlocks the MCWDT, allowing writes to its configuration registers.
    pub fn unlock(&mut self) -> UnlockedMultiWdt<'_, N, Sec> {
        self.as_erased().unlock();
        UnlockedMultiWdt {
            inner: Self(self.0),
            _p: PhantomData,
        }
    }

    /// Unlocks the MCWDT, consuming `self`.
    pub fn into_unlocked(mut self) -> UnlockedMultiWdt<'static, N, Sec> {
        self.unlock();
        UnlockedMultiWdt {
            inner: Self(self.0),
            _p: PhantomData,
        }
    }

    /// Returns the current values of the two 16-bit sub-counters.
    pub fn counters_16bit(&self) -> (u16, u16) {
        self.erased().counters_16bit()
    }

    /// Returns the current value of the 32-bit sub-counter.
    pub fn counter_32bit(&self) -> u32 {
        self.erased().counter_32bit()
    }

    /// Returns the current MCWDT configuration.
    pub fn config(&self) -> Config {
        self.erased().config()
    }

    /// Returns the lower limits for the two 16-bit sub-counters.
    ///
    /// Servicing the watchdog before a sub-counter reaches its lower limit triggers the action
    /// configured in [`Config::lower_mode_16bit_0`]/[`Config::lower_mode_16bit_1`].
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub fn lower_limits(&self) -> (u16, u16) {
        self.erased().lower_limits()
    }

    /// Waits for any pending MCWDT control updates to take effect.
    ///
    /// Writes to [`set_control`][UnlockedMultiWdt::set_control] are applied asynchronously over a
    /// small number of LFCLK cycles. This method blocks until none of the sub-counters have a
    /// pending reset and the enable state of every sub-counter matches its requested state.
    pub fn wait_control(&self) {
        self.erased().wait_control()
    }

    /// Returns the set of pending MCWDT interrupts.
    pub fn requested_interrupts(&self) -> InterruptSet {
        self.erased().requested_interrupts()
    }

    /// Returns the set of pending and unmasked MCWDT interrupts.
    pub fn masked_interrupts(&self) -> InterruptSet {
        self.erased().masked_interrupts()
    }
}

/// An MCWDT that has been unlocked, allowing writes to its configuration registers.
#[derive(Debug)]
pub struct UnlockedMultiWdt<'a, const N: u8, Sec: Security = security::Default> {
    inner: MultiWdt<N, Sec>,
    _p: PhantomData<&'a mut MultiWdt<N>>,
}

impl<const N: u8, Sec: Security> Deref for UnlockedMultiWdt<'_, N, Sec> {
    type Target = MultiWdt<N, Sec>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<'a, const N: u8> UnlockedMultiWdt<'a, N> {
    /// Changes the security attribute which will be used to access this MCWDT.
    pub fn with_security<New: Security>(self, sec: New) -> UnlockedMultiWdt<'a, N, New> {
        UnlockedMultiWdt {
            inner: self.inner.with_security(sec),
            _p: PhantomData,
        }
    }

    #[inline(always)]
    fn erased(&mut self) -> AnyUnlockedMultiWdt<'_> {
        AnyUnlockedMultiWdt {
            regs: self.regs(),
            _p: PhantomData,
        }
    }

    /// Type-erases this unlocked MCWDT, returning an `AnyUnlockedMultiWdt` with a borrowed
    /// lifetime.
    pub fn as_erased(&mut self) -> AnyUnlockedMultiWdt<'_> {
        self.erased()
    }

    /// Sets the MCWDT configuration register.
    ///
    /// Configures the per-sub-counter match action, cascade chain, clear-on-match behavior, and
    /// the bit position used by the 32-bit sub-counter to generate matches.
    pub fn set_config(&mut self, config: Config) {
        self.erased().set_config(config)
    }

    /// Sets the MCWDT control register.
    ///
    /// Writes are applied asynchronously; use [`wait_control`][MultiWdt::wait_control] to block
    /// until they take effect.
    pub fn set_control(&mut self, ctl: Control) {
        self.erased().set_control(ctl)
    }

    /// Sets the match values for the two 16-bit sub-counters.
    pub fn set_match_16bit(&mut self, counter0: u16, counter1: u16) {
        self.erased().set_match_16bit(counter0, counter1)
    }

    /// Sets the lower limits for the two 16-bit sub-counters.
    ///
    /// See [`MultiWdt::lower_limits`] for details.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub fn set_lower_limits(&mut self, counter0: u16, counter1: u16) {
        self.erased().set_lower_limits(counter0, counter1)
    }

    /// Enables the given set of MCWDT interrupts.
    pub fn enable_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        self.erased().enable_interrupts(interrupts)
    }

    /// Disables the given set of MCWDT interrupts.
    pub fn disable_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        self.erased().disable_interrupts(interrupts)
    }

    /// Sets the full set of enabled MCWDT interrupts, replacing the previous mask.
    pub fn set_enabled_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        self.erased().set_enabled_interrupts(interrupts)
    }

    /// Clears the given set of pending MCWDT interrupts.
    pub fn clear_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        self.erased().clear_interrupts(interrupts)
    }
}

impl<const N: u8> UnlockedMultiWdt<'static, N> {
    /// Unsafely creates an unlocked MCWDT driver instance.
    ///
    /// # Safety
    ///
    /// The caller is responsible for ensuring the hardware is present on the device, configured
    /// correctly, and not accessed concurrently.
    pub const unsafe fn steal() -> Self {
        unsafe {
            UnlockedMultiWdt {
                inner: MultiWdt::<N>::steal(),
                _p: PhantomData,
            }
        }
    }
}

impl<const N: u8, Sec: Security> UnlockedMultiWdt<'static, N, Sec> {
    /// Type-erases this unlocked MCWDT, returning an `AnyUnlockedMultiWdt` with the static
    /// lifetime.
    pub fn into_erased(self) -> AnyUnlockedMultiWdt<'static> {
        AnyUnlockedMultiWdt {
            regs: self.regs(),
            _p: PhantomData,
        }
    }

    /// Locks the MCWDT.
    pub fn lock(self) {
        unsafe {
            self.regs()
                .mcwdt_lock()
                .modify(|r| r.mcwdt_lock().set(mcwdt_lock::McwdtLock::SET_01))
        }
    }

    /// Consumes `self` and returns a locked MCWDT.
    pub fn into_locked(self) -> MultiWdt<N> {
        self.lock();
        unsafe { MultiWdt::steal() }
    }
}

impl<const N: u8> From<MultiWdt<N>> for AnyMultiWdt<'static> {
    fn from(wdt: MultiWdt<N>) -> Self {
        wdt.into_erased()
    }
}

impl<'a, const N: u8> From<&'a mut MultiWdt<N>> for AnyMultiWdt<'a> {
    fn from(wdt: &'a mut MultiWdt<N>) -> Self {
        wdt.as_erased()
    }
}

/// A bit set of MCWDT sub-counter interrupts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InterruptSet(u8);

impl InterruptSet {
    /// Creates an empty `InterruptSet`.
    pub const fn new() -> Self {
        Self(0)
    }

    /// Creates an `InterruptSet` containing every sub-counter interrupt.
    pub const fn all() -> Self {
        Self(0b111)
    }

    /// Returns whether this set contains the interrupt for the given sub-counter.
    pub const fn contains(self, subcounter: SubCounter) -> bool {
        self.0 & (1 << subcounter as u8) != 0
    }

    /// Inserts the interrupt for the given sub-counter, returning the new set.
    pub const fn insert(mut self, subcounter: SubCounter) -> Self {
        self.0 |= 1 << subcounter as u8;
        self
    }

    /// Removes the interrupt for the given sub-counter, returning the new set.
    pub const fn remove(mut self, subcounter: SubCounter) -> Self {
        self.0 &= !(1 << subcounter as u8);
        self
    }
}

impl From<SubCounter> for InterruptSet {
    fn from(value: SubCounter) -> Self {
        Self::new().insert(value)
    }
}

/// MCWDT configuration.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Config {
    /// Action taken when the first 16-bit sub-counter matches.
    pub mode_16bit_0: MatchAction,
    /// Cascade behavior for the first 16-bit sub-counter into the second.
    pub cascade_0_1: CascadeMode,
    /// Clear the first 16-bit sub-counter when it matches.
    pub clear_on_match_0: bool,
    /// Action taken when the second 16-bit sub-counter matches.
    pub mode_16bit_1: MatchAction,
    /// Cascade behavior for the second 16-bit sub-counter into the 32-bit sub-counter.
    pub cascade_1_2: CascadeMode,
    /// Clear the second 16-bit sub-counter when it matches.
    pub clear_on_match_1: bool,
    /// If `Some(bit)`, raise an interrupt one LFCLK cycle after `bit` (0..=31) of the 32-bit
    /// sub-counter toggles. If `None`, the 32-bit sub-counter free-runs without raising
    /// interrupts.
    pub interrupt_bit_32bit: Option<u8>,
    /// Action taken when the watchdog is serviced before the first 16-bit sub-counter reaches
    /// its lower limit.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub lower_mode_16bit_0: LowerMatchAction,
    /// When [`cascade_0_1`][Self::cascade_0_1] is not [`CascadeMode::Independent`], only consider
    /// the cascade match condition satisfied when sub-counters 0 and 1 match simultaneously,
    /// instead of just sub-counter 1.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub require_double_match_0_1: bool,
    /// Action taken when the watchdog is serviced before the second 16-bit sub-counter reaches
    /// its lower limit.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub lower_mode_16bit_1: LowerMatchAction,
    /// When [`cascade_1_2`][Self::cascade_1_2] is not [`CascadeMode::Independent`], only consider
    /// the cascade match condition satisfied when sub-counters 1 and 2 match simultaneously,
    /// instead of just sub-counter 2.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub require_double_match_1_2: bool,
}

/// Action taken by a 16-bit MCWDT sub-counter on a match condition.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MatchAction {
    /// Do nothing on match.
    #[default]
    None = 0,
    /// Raise an interrupt on match.
    Interrupt = 1,
    /// Reset the device on match.
    Reset = 2,
    /// Raise an interrupt on match; reset the device if three consecutive matches are unserviced.
    InterruptThenReset = 3,
}

/// Action taken by a 16-bit MCWDT sub-counter when the watchdog is serviced before its lower
/// limit is reached.
#[cfg(any(mxs40ssrss, mxs22srss))]
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LowerMatchAction {
    /// Do nothing.
    #[default]
    None = 0,
    /// Raise an interrupt.
    Interrupt = 1,
    /// Reset the device.
    Reset = 2,
}

/// How an MCWDT sub-counter increments its successor in a cascade chain.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CascadeMode {
    /// The sub-counters are not cascaded.
    #[default]
    Independent,
    /// Increment the successor when the current sub-counter matches.
    CarryOnMatch,
    /// Increment the successor when the current sub-counter rolls over.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    CarryOnRollover,
}

impl CascadeMode {
    #[inline(always)]
    fn from_bits(
        cascade: bool,
        #[cfg(any(mxs40ssrss, mxs22srss))] carry_on_rollover: bool,
    ) -> Self {
        if !cascade {
            return Self::Independent;
        }
        cfg_select! {
            any(mxs40ssrss, mxs22srss) => {
                if carry_on_rollover {
                    Self::CarryOnRollover
                } else {
                    Self::CarryOnMatch
                }
            }
            _ => Self::CarryOnMatch,
        }
    }

    /// Returns `(cascade, carry_on_rollover)`.
    #[inline(always)]
    fn to_bits(self) -> (bool, bool) {
        match self {
            Self::Independent => (false, false),
            Self::CarryOnMatch => (true, false),
            #[cfg(any(mxs40ssrss, mxs22srss))]
            Self::CarryOnRollover => (true, true),
        }
    }
}

/// MCWDT control register state.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Control {
    /// Request a reset of the first 16-bit sub-counter.
    pub reset_16bit_0: bool,
    /// Enable the first 16-bit sub-counter.
    pub enable_16bit_0: bool,
    /// Request a reset of the second 16-bit sub-counter.
    pub reset_16bit_1: bool,
    /// Enable the second 16-bit sub-counter.
    pub enable_16bit_1: bool,
    /// Request a reset of the 32-bit sub-counter.
    pub reset_32bit: bool,
    /// Enable the 32-bit sub-counter.
    pub enable_32bit: bool,
}

/// Identifies one of the MCWDT sub-counters.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub enum SubCounter {
    /// The first 16-bit sub-counter.
    _16bit_0 = 0,
    /// The second 16-bit sub-counter.
    _16bit_1 = 1,
    /// The 32-bit sub-counter.
    _32bit = 2,
}

/// A type-erased multi-counter watchdog timer. The MCWDT instance is tracked at runtime.
///
/// See [`MultiWdt`] for documentation on the MCWDT hardware.
#[non_exhaustive]
pub struct AnyMultiWdt<'a> {
    regs: McwdtStruct,
    _p: PhantomData<&'a ()>,
}

impl core::fmt::Debug for AnyMultiWdt<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AnyMultiWdt")
            .field("regs", &self.regs.as_ptr())
            .finish()
    }
}

impl<'a> AnyMultiWdt<'a> {
    /// Changes the security attribute which will be used to access this MCWDT.
    pub fn with_security<Sec: Security>(self, sec: Sec) -> AnyMultiWdt<'a> {
        AnyMultiWdt {
            regs: self.regs.with_security(sec),
            _p: PhantomData,
        }
    }

    /// Reborrows this MCWDT with a shorter lifetime.
    pub fn reborrow(&mut self) -> AnyMultiWdt<'_> {
        AnyMultiWdt {
            regs: self.regs,
            _p: PhantomData,
        }
    }

    /// Unlocks the MCWDT, allowing writes to its configuration registers.
    pub fn unlock(&mut self) -> AnyUnlockedMultiWdt<'_> {
        unsafe {
            self.regs
                .mcwdt_lock()
                .init(|r| r.mcwdt_lock().set(mcwdt_lock::McwdtLock::CLR_0));
            self.regs
                .mcwdt_lock()
                .init(|r| r.mcwdt_lock().set(mcwdt_lock::McwdtLock::CLR_1));
        }
        AnyUnlockedMultiWdt {
            regs: self.regs,
            _p: PhantomData,
        }
    }

    /// Unlocks the MCWDT, consuming `self`.
    pub fn into_unlocked(mut self) -> AnyUnlockedMultiWdt<'static> {
        self.unlock();
        AnyUnlockedMultiWdt {
            regs: self.regs,
            _p: PhantomData,
        }
    }

    /// Returns the current values of the two 16-bit sub-counters.
    pub fn counters_16bit(&self) -> (u16, u16) {
        let v = unsafe { self.regs.mcwdt_cntlow().read() };
        (v.wdt_ctr0().get(), v.wdt_ctr1().get())
    }

    /// Returns the current value of the 32-bit sub-counter.
    pub fn counter_32bit(&self) -> u32 {
        unsafe { self.regs.mcwdt_cnthigh().read().wdt_ctr2().get() }
    }

    /// Returns the current MCWDT configuration.
    ///
    /// # Panics
    ///
    /// Panics if a lower-limit action field holds the reserved value `3` (only possible if it was
    /// written outside this driver).
    pub fn config(&self) -> Config {
        let v = unsafe { self.regs.mcwdt_config().read() };
        Config {
            mode_16bit_0: match v.wdt_mode0().get() {
                WdtMode0::NOTHING => MatchAction::None,
                WdtMode0::INT => MatchAction::Interrupt,
                WdtMode0::RESET => MatchAction::Reset,
                WdtMode0::INT_THEN_RESET => MatchAction::InterruptThenReset,
                _ => unreachable!(),
            },
            cascade_0_1: CascadeMode::from_bits(
                v.wdt_cascade0_1().get(),
                #[cfg(any(mxs40ssrss, mxs22srss))]
                v.wdt_carry0_1().get(),
            ),
            clear_on_match_0: v.wdt_clear0().get(),
            mode_16bit_1: match v.wdt_mode1().get() {
                WdtMode1::NOTHING => MatchAction::None,
                WdtMode1::INT => MatchAction::Interrupt,
                WdtMode1::RESET => MatchAction::Reset,
                WdtMode1::INT_THEN_RESET => MatchAction::InterruptThenReset,
                _ => unreachable!(),
            },
            cascade_1_2: CascadeMode::from_bits(
                v.wdt_cascade1_2().get(),
                #[cfg(any(mxs40ssrss, mxs22srss))]
                v.wdt_carry1_2().get(),
            ),
            clear_on_match_1: v.wdt_clear1().get(),
            interrupt_bit_32bit: (v.wdt_mode2().get().0 != 0).then(|| v.wdt_bits2().get()),
            #[cfg(any(mxs40ssrss, mxs22srss))]
            lower_mode_16bit_0: match v.wdt_lower_mode0().get() {
                WdtLowerMode0::NOTHING => LowerMatchAction::None,
                WdtLowerMode0::INT => LowerMatchAction::Interrupt,
                WdtLowerMode0::RESET => LowerMatchAction::Reset,
                _ => unreachable!("reserved MCWDT lower-limit action"),
            },
            #[cfg(any(mxs40ssrss, mxs22srss))]
            require_double_match_0_1: v.wdt_match0_1().get(),
            #[cfg(any(mxs40ssrss, mxs22srss))]
            lower_mode_16bit_1: match v.wdt_lower_mode1().get() {
                WdtLowerMode1::NOTHING => LowerMatchAction::None,
                WdtLowerMode1::INT => LowerMatchAction::Interrupt,
                WdtLowerMode1::RESET => LowerMatchAction::Reset,
                _ => unreachable!("reserved MCWDT lower-limit action"),
            },
            #[cfg(any(mxs40ssrss, mxs22srss))]
            require_double_match_1_2: v.wdt_match1_2().get(),
        }
    }

    /// Returns the lower limits for the two 16-bit sub-counters.
    ///
    /// Servicing the watchdog before a sub-counter reaches its lower limit triggers the action
    /// configured in [`Config::lower_mode_16bit_0`]/[`Config::lower_mode_16bit_1`].
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub fn lower_limits(&self) -> (u16, u16) {
        let v = unsafe { self.regs.mcwdt_lower_limit().read() };
        (v.wdt_lower_limit0().get(), v.wdt_lower_limit1().get())
    }

    /// Waits for any pending MCWDT control updates to take effect.
    ///
    /// Writes to [`set_control`][AnyUnlockedMultiWdt::set_control] are applied asynchronously over
    /// a small number of LFCLK cycles. This method blocks until none of the sub-counters have a
    /// pending reset and the enable state of every sub-counter matches its requested state.
    pub fn wait_control(&self) {
        loop {
            let v = unsafe { self.regs.mcwdt_ctl().read() };

            if v.wdt_reset0().get() || v.wdt_reset1().get() || v.wdt_reset2().get() {
                continue;
            }

            if v.wdt_enable0().get() != v.wdt_enabled0().get() {
                continue;
            }
            if v.wdt_enable1().get() != v.wdt_enabled1().get() {
                continue;
            }
            if v.wdt_enable2().get() != v.wdt_enabled2().get() {
                continue;
            }

            break;
        }
    }

    /// Returns the set of pending MCWDT interrupts.
    pub fn requested_interrupts(&self) -> InterruptSet {
        unsafe {
            let bits = self.regs.mcwdt_intr().read().get_raw();
            InterruptSet(bits as u8 & InterruptSet::all().0)
        }
    }

    /// Returns the set of pending and unmasked MCWDT interrupts.
    pub fn masked_interrupts(&self) -> InterruptSet {
        unsafe {
            let bits = self.regs.mcwdt_intr_masked().read().get_raw();
            InterruptSet(bits as u8 & InterruptSet::all().0)
        }
    }
}

/// A type-erased unlocked MCWDT, allowing writes to its configuration registers.
pub struct AnyUnlockedMultiWdt<'a> {
    regs: McwdtStruct,
    _p: PhantomData<&'a ()>,
}

impl core::fmt::Debug for AnyUnlockedMultiWdt<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AnyUnlockedMultiWdt")
            .field("regs", &self.regs.as_ptr())
            .finish()
    }
}

impl Deref for AnyUnlockedMultiWdt<'_> {
    type Target = AnyMultiWdt<'static>;

    fn deref(&self) -> &Self::Target {
        // SAFETY: AnyMultiWdt and AnyUnlockedMultiWdt have identical layout (regs + PhantomData).
        unsafe { &*(self as *const Self as *const AnyMultiWdt<'static>) }
    }
}

impl<'a> AnyUnlockedMultiWdt<'a> {
    /// Changes the security attribute which will be used to access this MCWDT.
    pub fn with_security<Sec: Security>(self, sec: Sec) -> AnyMultiWdt<'a> {
        AnyMultiWdt {
            regs: self.regs.with_security(sec),
            _p: PhantomData,
        }
    }

    /// Reborrows this MCWDT with a shorter lifetime.
    pub fn reborrow(&mut self) -> AnyUnlockedMultiWdt<'_> {
        AnyUnlockedMultiWdt {
            regs: self.regs,
            _p: PhantomData,
        }
    }

    /// Sets the MCWDT configuration register.
    ///
    /// Configures the per-sub-counter match action, cascade chain, clear-on-match behavior, and
    /// the bit position used by the 32-bit sub-counter to generate matches.
    pub fn set_config(&mut self, config: Config) {
        let (mode_32bit, bits_32bit) = match config.interrupt_bit_32bit {
            Some(bit) => {
                debug_assert!(bit <= 31, "interrupt_bit_32bit must be at most 31");
                (1, bit)
            }
            None => (0, 0),
        };
        let (cascade_0_1, carry_0_1) = config.cascade_0_1.to_bits();
        let (cascade_1_2, carry_1_2) = config.cascade_1_2.to_bits();
        let _ = (carry_0_1, carry_1_2);
        unsafe {
            self.regs.mcwdt_config().init(|r| {
                let r = r
                    .wdt_mode0()
                    .set(WdtMode0::new(config.mode_16bit_0 as u8))
                    .wdt_clear0()
                    .set(config.clear_on_match_0)
                    .wdt_cascade0_1()
                    .set(cascade_0_1)
                    .wdt_mode1()
                    .set(WdtMode1::new(config.mode_16bit_1 as u8))
                    .wdt_clear1()
                    .set(config.clear_on_match_1)
                    .wdt_cascade1_2()
                    .set(cascade_1_2)
                    .wdt_mode2()
                    .set(WdtMode2::new(mode_32bit))
                    .wdt_bits2()
                    .set(bits_32bit);
                cfg_select! {
                    any(mxs40ssrss, mxs22srss) => {
                        r.wdt_carry0_1()
                            .set(carry_0_1)
                            .wdt_match0_1()
                            .set(config.require_double_match_0_1)
                            .wdt_lower_mode0()
                            .set(WdtLowerMode0::new(config.lower_mode_16bit_0 as u8))
                            .wdt_carry1_2()
                            .set(carry_1_2)
                            .wdt_match1_2()
                            .set(config.require_double_match_1_2)
                            .wdt_lower_mode1()
                            .set(WdtLowerMode1::new(config.lower_mode_16bit_1 as u8))
                    }
                    _ => r,
                }
            })
        }
    }

    /// Sets the MCWDT control register.
    ///
    /// Writes are applied asynchronously; use [`wait_control`][AnyMultiWdt::wait_control] to block
    /// until they take effect.
    pub fn set_control(&mut self, ctl: Control) {
        unsafe {
            self.regs.mcwdt_ctl().init(|r| {
                r.wdt_reset0()
                    .set(ctl.reset_16bit_0)
                    .wdt_enable0()
                    .set(ctl.enable_16bit_0)
                    .wdt_reset1()
                    .set(ctl.reset_16bit_1)
                    .wdt_enable1()
                    .set(ctl.enable_16bit_1)
                    .wdt_reset2()
                    .set(ctl.reset_32bit)
                    .wdt_enable2()
                    .set(ctl.enable_32bit)
            })
        }
    }

    /// Sets the match values for the two 16-bit sub-counters.
    pub fn set_match_16bit(&mut self, counter0: u16, counter1: u16) {
        unsafe {
            self.regs
                .mcwdt_match()
                .init(|r| r.wdt_match0().set(counter0).wdt_match1().set(counter1));
        }
    }

    /// Sets the lower limits for the two 16-bit sub-counters.
    ///
    /// See [`AnyMultiWdt::lower_limits`] for details.
    #[cfg(any(mxs40ssrss, mxs22srss))]
    pub fn set_lower_limits(&mut self, counter0: u16, counter1: u16) {
        unsafe {
            self.regs.mcwdt_lower_limit().init(|r| {
                r.wdt_lower_limit0()
                    .set(counter0)
                    .wdt_lower_limit1()
                    .set(counter1)
            });
        }
    }

    /// Enables the given set of MCWDT interrupts.
    pub fn enable_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        let mask = interrupts.into().0 as u32;
        unsafe {
            self.regs
                .mcwdt_intr_mask()
                .modify(|r| r.set_raw(r.get_raw() | mask));
        }
    }

    /// Disables the given set of MCWDT interrupts.
    pub fn disable_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        let mask = interrupts.into().0 as u32;
        unsafe {
            self.regs
                .mcwdt_intr_mask()
                .modify(|r| r.set_raw(r.get_raw() & !mask));
        }
    }

    /// Sets the full set of enabled MCWDT interrupts, replacing the previous mask.
    pub fn set_enabled_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        let mask = interrupts.into().0 as u32;
        unsafe {
            self.regs.mcwdt_intr_mask().init(|r| r.set_raw(mask));
        }
    }

    /// Clears the given set of pending MCWDT interrupts.
    pub fn clear_interrupts(&mut self, interrupts: impl Into<InterruptSet>) {
        let mask = interrupts.into().0 as u32;
        unsafe {
            self.regs.mcwdt_intr().init(|r| r.set_raw(mask));
        }
    }
}

impl AnyUnlockedMultiWdt<'static> {
    /// Locks the MCWDT.
    pub fn lock(self) {
        unsafe {
            self.regs
                .mcwdt_lock()
                .modify(|r| r.mcwdt_lock().set(mcwdt_lock::McwdtLock::SET_01))
        }
    }

    /// Consumes `self` and returns a locked type-erased MCWDT.
    pub fn into_locked(self) -> AnyMultiWdt<'static> {
        let regs = self.regs;
        self.lock();
        AnyMultiWdt {
            regs,
            _p: PhantomData,
        }
    }
}
