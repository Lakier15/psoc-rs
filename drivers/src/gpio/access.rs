//! Abstractions around port MMIO access.
//!
//! This file defines the PortAccess trait, which implements access to port MMIO registers.
//! There are two implementations of PortAccess: PortRegAccess, which simply writes to the
//! hardware registers directly; and InitPortAccess, which caches register values in local RAM to
//! allow for much better compiler optimizations when initializing all the pins in a port.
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
#![allow(missing_debug_implementations)] // The types in this module are private

use regs::RegisterValue;

#[cfg(trustzone)]
use crate::security::WithSecurity;

use super::*;

#[repr(usize)]
#[derive(Clone, Copy)]
pub enum Reg {
    Cfg,
    CfgIn,

    Slew,
    #[cfg(mxs40ioss)]
    DriveStrength,

    #[cfg(any(mxs40sioss, mxs22ioss))]
    DriveStrength0,
    #[cfg(any(mxs40sioss, mxs22ioss))]
    DriveStrength1,

    IntrCfg,
    IntrMask,

    Sel0,
    Sel1,

    #[cfg(trustzone)]
    NonsecureMask,

    In,
    Out,
}
const NUM_PORT_REGS: usize = Reg::Out as usize + 1;

pub trait PortAccess {
    /// Reads from a port register.
    ///
    /// SAFETY: The port must exist on the HW and be safe to access.
    unsafe fn read(&self, reg: Reg) -> u32;

    /// Reads from a port register.
    ///
    /// SAFETY: The port must exist on the HW and be safe to access.
    unsafe fn write(&mut self, reg: Reg, v: u32);
}

impl<T: PortAccess> PortAccess for &mut T {
    unsafe fn read(&self, reg: Reg) -> u32 {
        unsafe { (**self).read(reg) }
    }

    unsafe fn write(&mut self, reg: Reg, v: u32) {
        unsafe { (**self).write(reg, v) }
    }
}

pub struct PortRegAccess(pub u8, pub SecurityAttribute);

impl PortAccess for PortRegAccess {
    //#[inline(always)]
    unsafe fn read(&self, reg: Reg) -> u32 {
        unsafe {
            let port = regs::GPIO
                .prt()
                .get_unchecked(self.0 as usize)
                .with_security(self.1);
            let hsiom = regs::HSIOM
                .prt()
                .get_unchecked(self.0 as usize)
                .with_security(self.1);

            #[cfg(trustzone)]
            let hsiom_secure = regs::HSIOM
                .secure_prt()
                .get_unchecked(self.0 as usize)
                .with_security(self.1);
            match reg {
                Reg::Cfg => port.cfg().read().get_raw(),
                Reg::CfgIn => port.cfg_in().read().get_raw(),

                #[cfg(mxs40ioss)]
                Reg::Slew => port.cfg_out().read().get_raw() & 0xFFFF,
                #[cfg(any(mxs40sioss, mxs22ioss))]
                Reg::Slew => port.cfg_slew_ext().read().get_raw(),

                #[cfg(mxs40ioss)]
                Reg::DriveStrength => port.cfg_out().read().get_raw() >> 16,
                #[cfg(any(mxs40sioss, mxs22ioss))]
                Reg::DriveStrength0 => port.cfg_drive_ext0().read().get_raw(),
                #[cfg(any(mxs40sioss, mxs22ioss))]
                Reg::DriveStrength1 => port.cfg_drive_ext1().read().get_raw(),

                Reg::IntrCfg => port.intr_cfg().read().get_raw(),
                Reg::IntrMask => port.intr_mask().read().get_raw(),
                Reg::Sel0 => hsiom.port_sel0().read().get_raw(),
                Reg::Sel1 => hsiom.port_sel1().read().get_raw(),
                #[cfg(trustzone)]
                Reg::NonsecureMask => hsiom_secure.nonsecure_mask().read().get_raw(),
                Reg::In => port.r#in().read().get_raw(),
                Reg::Out => port.out().read().get_raw(),
            }
        }
    }

    //#[inline(always)]
    unsafe fn write(&mut self, reg: Reg, v: u32) {
        unsafe {
            let port = regs::GPIO
                .prt()
                .get_unchecked(self.0 as usize)
                .with_security(self.1);
            let hsiom = regs::HSIOM
                .prt()
                .get_unchecked(self.0 as usize)
                .with_security(self.1);

            #[cfg(trustzone)]
            let hsiom_secure = regs::HSIOM
                .secure_prt()
                .get_unchecked(self.0 as usize)
                .with_security(self.1);
            match reg {
                Reg::Cfg => port.cfg().write_raw(v),
                Reg::CfgIn => port.cfg_in().write_raw(v),

                #[cfg(mxs40ioss)]
                Reg::Slew => port
                    .cfg_out()
                    .modify(|reg| reg.set_raw((reg.get_raw() & !0xFFFF) | (v & 0xFFFF))),
                #[cfg(any(mxs40sioss, mxs22ioss))]
                Reg::Slew => port.cfg_slew_ext().write_raw(v),

                #[cfg(mxs40ioss)]
                Reg::DriveStrength => port
                    .cfg_out()
                    .modify(|reg| reg.set_raw((reg.get_raw() & 0xFFFF) | (v << 16))),
                #[cfg(any(mxs40sioss, mxs22ioss))]
                Reg::DriveStrength0 => port.cfg_drive_ext0().write_raw(v),
                #[cfg(any(mxs40sioss, mxs22ioss))]
                Reg::DriveStrength1 => port.cfg_drive_ext1().write_raw(v),

                Reg::IntrCfg => port.intr_cfg().write_raw(v),
                Reg::IntrMask => port.intr_mask().write_raw(v),
                Reg::Sel0 => hsiom.port_sel0().write_raw(v),
                Reg::Sel1 => hsiom.port_sel1().write_raw(v),
                #[cfg(trustzone)]
                Reg::NonsecureMask => hsiom_secure.nonsecure_mask().write_raw(v),
                Reg::In => {}
                Reg::Out => port.out().write_raw(v),
            }
        }
    }
}

/// A PortAccess that caches intermediate register values to improve compiler optimizations when
/// initializing an entire port at once.
///
/// Using a PortAccess to configure all pins in a port generates suboptimal code, because:
/// - The compiler must read back the old register values and insert the new bitfield values.
/// - The compiler is not allowed to combine writes, since registers are volatile.
///
/// Hence, we cache the register values in an array. This allows the compiler to apply
/// constant-folding optimizations to compute the final values to be written to each register, then
/// just directly emit a series of 32-bit register writes.
pub struct InitPortAccess<P: PortAccess> {
    port: P,
    regs: [u32; NUM_PORT_REGS],
}

impl<P: PortAccess> InitPortAccess<P> {
    pub fn new(port: P) -> Self {
        #[cfg_attr(not(trustzone), expect(unused_mut))]
        let mut this = Self {
            port,
            regs: Default::default(),
        };
        #[cfg(trustzone)]
        unsafe {
            this.write(Reg::NonsecureMask, 0xff)
        };

        this
    }

    fn write_reg(&mut self, reg: Reg) {
        unsafe {
            self.port.write(reg, self.regs[reg as usize]);
        }
    }

    #[inline(always)]
    pub fn finish(mut self) {
        #[cfg(trustzone)]
        self.write_reg(Reg::NonsecureMask);

        self.write_reg(Reg::Cfg);
        self.write_reg(Reg::CfgIn);

        self.write_reg(Reg::Slew);
        #[cfg(mxs40ioss)]
        self.write_reg(Reg::DriveStrength);

        #[cfg(any(mxs40sioss, mxs22ioss))]
        self.write_reg(Reg::DriveStrength0);
        #[cfg(any(mxs40sioss, mxs22ioss))]
        self.write_reg(Reg::DriveStrength1);

        self.write_reg(Reg::IntrCfg);
        self.write_reg(Reg::IntrMask);

        self.write_reg(Reg::Sel0);
        self.write_reg(Reg::Sel1);

        self.write_reg(Reg::In);
        self.write_reg(Reg::Out);
    }
}

impl<P: PortAccess> PortAccess for InitPortAccess<P> {
    unsafe fn read(&self, reg: Reg) -> u32 {
        self.regs[reg as usize]
    }

    unsafe fn write(&mut self, reg: Reg, v: u32) {
        self.regs[reg as usize] = v;
    }
}

pub struct PinAccess<'a, P, AccessType> {
    pub port: P,
    pub pin: u8,
    _access_type: AccessType,
    _p: PhantomData<&'a ()>,
}

// Markers to indicate whether a PinAccess is safe for modifications
// (i.e. interrupts are disabled or we have exclusive access to the port)
pub struct Read;
pub struct Modify;

/// A per-pin bitfield replicated across one or more port registers.
///
/// Pin `n`'s field starts at bit `n * pitch` of the concatenation of `regs` and is `width` bits
/// wide. `pitch` may be larger than `width` when the hardware leaves reserved bits between pins.
#[derive(Clone, Copy)]
pub struct Field<const N: usize = 1> {
    regs: [Reg; N],
    pitch: u8,
    width: u8,
}
impl<const N: usize> Field<N> {
    #[inline(always)]
    fn reg(&self, pin: u8) -> Reg {
        self.regs[((pin * self.pitch) / 32) as usize]
    }

    #[inline(always)]
    fn shift(&self, pin: u8) -> u8 {
        (self.pitch * pin) & 31
    }

    #[inline(always)]
    fn mask(&self) -> u32 {
        (1 << self.width) - 1
    }
}
/// A field whose per-pin pitch equals its width.
const fn field(reg: Reg, width: u8) -> Field {
    Field {
        regs: [reg],
        pitch: width,
        width,
    }
}

const MODE: Field = field(Reg::Cfg, 4);
const THRESHOLD: Field = field(Reg::CfgIn, 1);

// MXS40IOSS: CFG_OUT.SLOWx, one bit per pin in bits [7:0].
#[cfg(mxs40ioss)]
const SLEW: Field = field(Reg::Slew, 1);

// MXS40SIOSS/MXS22IOSS: CFG_SLEW_EXT.SLEWx, a 3-bit field per pin at a 4-bit pitch.
#[cfg(any(mxs40sioss, mxs22ioss))]
const SLEW: Field = Field {
    regs: [Reg::Slew],
    pitch: 4,
    width: 3,
};

// MXS40IOSS: CFG_OUT.DRIVE_SELx, a 2-bit field per pin in bits [31:16] (shifted down by 16 in
// PortRegAccess).
#[cfg(mxs40ioss)]
const DRIVE_STRENGTH: Field = field(Reg::DriveStrength, 2);

// MXS40SIOSS/MXS22IOSS: CFG_DRIVE_EXT{0,1}.DRIVE_SEL_EXTx, a 5-bit field per pin at an 8-bit pitch.
#[cfg(any(mxs40sioss, mxs22ioss))]
const DRIVE_STRENGTH: Field<2> = Field {
    regs: [Reg::DriveStrength0, Reg::DriveStrength1],
    pitch: 8,
    width: 5,
};

const INTERRUPT_MASK: Field = field(Reg::IntrMask, 1);
const INTERRUPT_EDGE: Field = field(Reg::IntrCfg, 2);

// HSIOM PORT_SEL{0,1}.IOx_SEL: a 5-bit field per pin at an 8-bit pitch.
const IO_SEL: Field<2> = Field {
    regs: [Reg::Sel0, Reg::Sel1],
    pitch: 8,
    width: 5,
};

#[cfg(trustzone)]
const NONSECURE_MASK: Field = field(Reg::NonsecureMask, 1);

const IN: Field = field(Reg::In, 1);
const OUT: Field = field(Reg::Out, 1);

impl<P: PortAccess> PinAccess<'_, P, Read> {
    pub unsafe fn steal_read(port: P, pin: u8) -> Self {
        PinAccess {
            port,
            pin,
            _access_type: Read,
            _p: PhantomData,
        }
    }
}

impl<P: PortAccess, AccessType> PinAccess<'_, P, AccessType> {
    //#[inline(always)]
    fn read<const N: usize>(&self, field: Field<N>) -> u32 {
        unsafe { (self.port.read(field.reg(self.pin)) >> field.shift(self.pin)) & field.mask() }
    }

    pub fn mode(&self) -> (DriveMode, bool) {
        let mode = self.read(MODE);
        // SAFETY: DriveMode has a variant for each of the 8 values of a 3-bit field.
        let drive_mode = unsafe { core::mem::transmute::<u32, DriveMode>(mode & 0x7) };
        let input_buffer = (mode & 0x8) != 0;
        (drive_mode, input_buffer)
    }

    pub fn threshold(&self) -> VtripMode {
        match self.read(THRESHOLD) {
            0 => VtripMode::Cmos,
            _ => VtripMode::Ttl,
        }
    }
    /// Panics if the hardware holds a reserved slew rate value.
    pub fn slew_rate(&self) -> SlewRate {
        match self.read(SLEW) {
            0 => SlewRate::Fast,
            1 => SlewRate::Slow,
            _ => unreachable!("reserved GPIO slew rate"),
        }
    }
    /// Panics if the hardware holds a reserved drive strength value.
    pub fn drive_strength(&self) -> DriveStrength {
        match self.read(DRIVE_STRENGTH) {
            #[cfg(mxs40ioss)]
            0 => DriveStrength::Full,
            #[cfg(mxs40ioss)]
            1 => DriveStrength::Half,
            #[cfg(mxs40ioss)]
            2 => DriveStrength::Quarter,
            #[cfg(mxs40ioss)]
            3 => DriveStrength::Eighth,

            #[cfg(any(mxs40sioss, mxs22ioss))]
            0 => DriveStrength::_0,
            #[cfg(any(mxs40sioss, mxs22ioss))]
            1 => DriveStrength::_1,
            #[cfg(any(mxs40sioss, mxs22ioss))]
            2 => DriveStrength::_2,
            #[cfg(any(mxs40sioss, mxs22ioss))]
            3 => DriveStrength::_3,
            #[cfg(mxs22ioss)]
            4 => DriveStrength::_4,
            #[cfg(mxs22ioss)]
            5 => DriveStrength::_5,
            #[cfg(mxs22ioss)]
            6 => DriveStrength::_6,
            #[cfg(mxs22ioss)]
            7 => DriveStrength::_7,

            _ => unreachable!("reserved GPIO drive strength"),
        }
    }
    pub fn interrupt_mask(&self) -> bool {
        self.read(INTERRUPT_MASK) != 0
    }
    pub fn interrupt_edge(&self) -> InterruptEdge {
        match self.read(INTERRUPT_EDGE) {
            0 => InterruptEdge::Disabled,
            1 => InterruptEdge::Rising,
            2 => InterruptEdge::Falling,
            _ => InterruptEdge::RisingFalling,
        }
    }
    pub fn io_sel(&self) -> IoSelector {
        // SAFETY: IO_SEL is 5 bits wide and IoSelector has a variant for each of the 32 values.
        unsafe { core::mem::transmute::<u32, IoSelector>(self.read(IO_SEL)) }
    }
    #[cfg(trustzone)]
    pub fn nonsecure_mask(&self) -> bool {
        self.read(NONSECURE_MASK) != 0
    }
    pub fn input(&self) -> PinState {
        (self.read(IN) != 0).into()
    }
    pub fn out(&self) -> PinState {
        (self.read(OUT) != 0).into()
    }
}

impl<P: PortAccess> PinAccess<'_, P, Modify> {
    pub unsafe fn steal_modify(port: P, pin: u8) -> Self {
        PinAccess {
            port,
            pin,
            _access_type: Modify,
            _p: PhantomData,
        }
    }

    #[inline(always)]
    fn write<const N: usize>(&mut self, field: Field<N>, v: u32) {
        let v = v & field.mask();
        unsafe {
            let old_value =
                self.port.read(field.reg(self.pin)) & !(field.mask() << field.shift(self.pin));
            self.port
                .write(field.reg(self.pin), old_value | v << field.shift(self.pin))
        }
    }

    pub fn set_mode(&mut self, drive_mode: DriveMode, input_buffer: bool) {
        let mode = (input_buffer as u32) << 3 | (drive_mode as u32);
        self.write(MODE, mode);
    }

    // Helpers to save a read_volatile when accessing just one sub-field of the pin mode
    // configuration
    pub fn set_drive_mode(&mut self, drive_mode: DriveMode) {
        unsafe {
            let mut cfg = self.port.read(MODE.reg(self.pin));
            cfg &= !(0x7 << MODE.shift(self.pin));
            cfg |= (drive_mode as u32) << MODE.shift(self.pin);
            self.port.write(MODE.reg(self.pin), cfg);
        }
    }
    pub fn set_input_buffer(&mut self, enabled: bool) {
        unsafe {
            let mut cfg = self.port.read(MODE.reg(self.pin));
            cfg &= !(0x8 << MODE.shift(self.pin));
            cfg |= ((enabled as u32) << 3) << MODE.shift(self.pin);
            self.port.write(MODE.reg(self.pin), cfg);
        }
    }

    pub fn set_threshold(&mut self, v: VtripMode) {
        self.write(THRESHOLD, v as u32);
    }
    pub fn set_slew_rate(&mut self, v: SlewRate) {
        self.write(SLEW, v as u32);
    }
    pub fn set_drive_strength(&mut self, v: DriveStrength) {
        self.write(DRIVE_STRENGTH, v as u32);
    }
    pub fn set_interrupt_mask(&mut self, v: bool) {
        self.write(INTERRUPT_MASK, v as u32);
    }
    pub fn set_interrupt_edge(&mut self, v: InterruptEdge) {
        self.write(INTERRUPT_EDGE, v as u32);
    }
    pub fn set_io_sel(&mut self, v: IoSelector) {
        self.write(IO_SEL, v as u32);
    }
    #[cfg(trustzone)]
    pub fn set_nonsecure_mask(&mut self, v: bool) {
        self.write(NONSECURE_MASK, v as u32);
    }
    pub fn set_out(&mut self, v: PinState) {
        self.write(OUT, v as u32);
    }

    #[inline(always)]
    pub fn initialize<Mode: PinMode>(
        &mut self,
        _mode: Mode,
        config: PinConfig,
        security: security::SecurityAttribute,
    ) {
        _ = security;
        #[cfg(trustzone)]
        self.set_nonsecure_mask(security.is_nonsecure());
        self.set_mode(Mode::DRIVE_MODE, Mode::INPUT_BUFFER);
        self.set_io_sel(Mode::IO_SELECTOR);
        self.set_threshold(config.threshold);
        self.set_slew_rate(config.slew_rate);
        self.set_drive_strength(config.drive_strength);
        self.set_interrupt_edge(config.interrupt_edge);
        self.set_interrupt_mask(config.interrupt_enabled);
        self.set_out(config.initial_output);
    }
}
