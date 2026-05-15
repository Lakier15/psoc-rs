/*
(c) (2016-2024), Cypress Semiconductor Corporation (an Infineon company)

    or an affiliate of Cypress Semiconductor Corporation.



    SPDX-License-Identifier: Apache-2.0



    Licensed under the Apache License, Version 2.0 (the "License");

    you may not use this file except in compliance with the License.

    You may obtain a copy of the License at



      http://www.apache.org/licenses/LICENSE-2.0



    Unless required by applicable law or agreed to in writing, software

    distributed under the License is distributed on an "AS IS" BASIS,

    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.

    See the License for the specific language governing permissions and

    limitations under the License.
*/
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:51 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"Power Policy Unit Registers for CM55_0 PPU"]
unsafe impl ::core::marker::Send for super::PpuCm550 {}
unsafe impl ::core::marker::Sync for super::PpuCm550 {}
impl super::PpuCm550 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Power Policy Register"]
    #[inline(always)]
    pub const fn pwpr(&self) -> &'static crate::common::Reg<self::Pwpr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Pwpr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Power Mode Emulation Register"]
    #[inline(always)]
    pub const fn pmer(&self) -> &'static crate::common::Reg<self::Pmer_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Pmer_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Power Status Register"]
    #[inline(always)]
    pub const fn pwsr(&self) -> &'static crate::common::Reg<self::Pwsr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Pwsr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Device Interface Input Current Status Register"]
    #[inline(always)]
    pub const fn disr(&self) -> &'static crate::common::Reg<self::Disr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Disr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Miscellaneous Input Current Status Register"]
    #[inline(always)]
    pub const fn misr(&self) -> &'static crate::common::Reg<self::Misr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Misr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Stored Status Register"]
    #[inline(always)]
    pub const fn stsr(&self) -> &'static crate::common::Reg<self::Stsr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Stsr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Unlock register"]
    #[inline(always)]
    pub const fn unlk(&self) -> &'static crate::common::Reg<self::Unlk_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Unlk_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Power Configuration Register"]
    #[inline(always)]
    pub const fn pwcr(&self) -> &'static crate::common::Reg<self::Pwcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Pwcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Power Mode Transition Configuration Register"]
    #[inline(always)]
    pub const fn ptcr(&self) -> &'static crate::common::Reg<self::Ptcr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ptcr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Interrupt Mask Register"]
    #[inline(always)]
    pub const fn imr(&self) -> &'static crate::common::Reg<self::Imr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Imr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Additional Interrupt Mask Register"]
    #[inline(always)]
    pub const fn aimr(&self) -> &'static crate::common::Reg<self::Aimr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Aimr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Interrupt Status Register"]
    #[inline(always)]
    pub const fn isr(&self) -> &'static crate::common::Reg<self::Isr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Isr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Additional Interrupt Status Register"]
    #[inline(always)]
    pub const fn aisr(&self) -> &'static crate::common::Reg<self::Aisr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Aisr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "Input Edge Sensitivity Register"]
    #[inline(always)]
    pub const fn iesr(&self) -> &'static crate::common::Reg<self::Iesr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Iesr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Operating Mode Active Edge Sensitivity Register"]
    #[inline(always)]
    pub const fn opsr(&self) -> &'static crate::common::Reg<self::Opsr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Opsr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Functional Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn funrr(&self) -> &'static crate::common::Reg<self::Funrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Funrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Full Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn fulrr(&self) -> &'static crate::common::Reg<self::Fulrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fulrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "Memory Retention RAM Configuration Register"]
    #[inline(always)]
    pub const fn memrr(&self) -> &'static crate::common::Reg<self::Memrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Memrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Power Mode Entry Delay Register 0"]
    #[inline(always)]
    pub const fn edtr0(&self) -> &'static crate::common::Reg<self::Edtr0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Edtr0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(352usize),
            )
        }
    }

    #[doc = "Power Mode Entry Delay Register 1"]
    #[inline(always)]
    pub const fn edtr1(&self) -> &'static crate::common::Reg<self::Edtr1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Edtr1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(356usize),
            )
        }
    }

    #[doc = "Device Control Delay Configuration Register 0"]
    #[inline(always)]
    pub const fn dcdr0(&self) -> &'static crate::common::Reg<self::Dcdr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Dcdr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(368usize),
            )
        }
    }

    #[doc = "Device Control Delay Configuration Register 1"]
    #[inline(always)]
    pub const fn dcdr1(&self) -> &'static crate::common::Reg<self::Dcdr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Dcdr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(372usize),
            )
        }
    }

    #[doc = "PPU Identification Register 0"]
    #[inline(always)]
    pub const fn idr0(&self) -> &'static crate::common::Reg<self::Idr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Idr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4016usize),
            )
        }
    }

    #[doc = "PPU Identification Register 1"]
    #[inline(always)]
    pub const fn idr1(&self) -> &'static crate::common::Reg<self::Idr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Idr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4020usize),
            )
        }
    }

    #[doc = "Implementation Identification Register"]
    #[inline(always)]
    pub const fn iidr(&self) -> &'static crate::common::Reg<self::Iidr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Iidr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4040usize),
            )
        }
    }

    #[doc = "Architecture Identification Register"]
    #[inline(always)]
    pub const fn aidr(&self) -> &'static crate::common::Reg<self::Aidr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Aidr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4044usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID4)"]
    #[inline(always)]
    pub const fn pid4(&self) -> &'static crate::common::Reg<self::Pid4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Pid4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4048usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID0)"]
    #[inline(always)]
    pub const fn pid0(&self) -> &'static crate::common::Reg<self::Pid0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Pid0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4064usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID1)"]
    #[inline(always)]
    pub const fn pid1(&self) -> &'static crate::common::Reg<self::Pid1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Pid1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4068usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID2)"]
    #[inline(always)]
    pub const fn pid2(&self) -> &'static crate::common::Reg<self::Pid2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Pid2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4072usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (PID3)"]
    #[inline(always)]
    pub const fn pid3(&self) -> &'static crate::common::Reg<self::Pid3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Pid3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4076usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID0)"]
    #[inline(always)]
    pub const fn id0(&self) -> &'static crate::common::Reg<self::Id0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Id0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4080usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID1)"]
    #[inline(always)]
    pub const fn id1(&self) -> &'static crate::common::Reg<self::Id1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Id1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4084usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID2)"]
    #[inline(always)]
    pub const fn id2(&self) -> &'static crate::common::Reg<self::Id2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Id2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4088usize),
            )
        }
    }

    #[doc = "Implementation Defined Identification Register (ID3)"]
    #[inline(always)]
    pub const fn id3(&self) -> &'static crate::common::Reg<self::Id3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Id3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4092usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwpr_SPEC;
impl crate::sealed::RegSpec for Pwpr_SPEC {
    type DataType = u32;
}

#[doc = "Power Policy Register"]
pub type Pwpr = crate::RegValueT<Pwpr_SPEC>;

impl Pwpr {
    #[doc = "Power mode policy.  When static power mode transitions are enabled, PWR_DYN_EN is set to 0, this is the target power mode for the PPU.  When dynamic power mode transitions are enabled, PWR_DYN_EN is set to 1, this is the minimum power mode for the PPU.\n\nThis PPU supports the following modes: OFF(0), FULL_RET(5), ON(8).  Do not use WARM_RST(9) or other unsupported modes."]
    #[inline(always)]
    pub fn pwr_policy(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pwpr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pwpr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Power mode dynamic transition enable.  When this bit is set to 1 dynamic transitions are enabled for power modes, allowing transitions to be initiated by changes on power mode DEVACTIVE inputs."]
    #[inline(always)]
    pub fn pwr_dyn_en(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Pwpr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Pwpr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lock_en(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Pwpr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Pwpr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Operating mode policy.\n\nWhen static operating mode transitions are enabled,OP_DYN_EN is set to 0b0, then this is the target operating mode for the PPU.\nWhen dynamic operating mode transitions are enabled,OP_DYN_EN is set to 0b1, then this is the minimum operating mode for the PPU."]
    #[inline(always)]
    pub fn op_policy(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Pwpr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,Pwpr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Operating mode dynamic transition enable.\n\nWhen this bit is set to 0b1 dynamic transitions are enabled for operating modes, allowing transitions to be initiated by changes on operating mode DEVACTIVE inputs."]
    #[inline(always)]
    pub fn op_dyn_en(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Pwpr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Pwpr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Pwpr {
    #[inline(always)]
    fn default() -> Pwpr {
        <crate::RegValueT<Pwpr_SPEC> as RegisterValue<_>>::new(16843008)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmer_SPEC;
impl crate::sealed::RegSpec for Pmer_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Emulation Register"]
pub type Pmer = crate::RegValueT<Pmer_SPEC>;

impl Pmer {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn emu_en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Pmer_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Pmer_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Pmer {
    #[inline(always)]
    fn default() -> Pmer {
        <crate::RegValueT<Pmer_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwsr_SPEC;
impl crate::sealed::RegSpec for Pwsr_SPEC {
    type DataType = u32;
}

#[doc = "Power Status Register"]
pub type Pwsr = crate::RegValueT<Pwsr_SPEC>;

impl Pwsr {
    #[doc = "Power mode status.  These bits reflect the current power mode of the PPU.  See PPU_PWPR.PWR_POLICY for power mode enumeration."]
    #[inline(always)]
    pub fn pwr_status(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pwsr_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pwsr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Power mode dynamic transition status.  When set to 1 power mode dynamic transitions are enabled.  There might be a delay in dynamic transitions becoming active or inactive if the PPU is transitioning when PWR_DYN_EN is programmed."]
    #[inline(always)]
    pub fn pwr_dyn_status(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Pwsr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, Pwsr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lock_status(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Pwsr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, Pwsr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Operating mode policy.\n\nWhen static operating mode transitions are enabled,OP_DYN_EN is set to 0b0, then this is the target operating mode for the PPU.\nWhen dynamic operating mode transitions are enabled,OP_DYN_EN is set to 0b1, then this is the minimum operating mode for the PPU."]
    #[inline(always)]
    pub fn op_status(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Pwsr_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,Pwsr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Operating mode dynamic transition enable.\n\nWhen this bit is set to 0b1 dynamic transitions are enabled for operating modes, allowing transitions to be initiated by changes on operating mode DEVACTIVE inputs."]
    #[inline(always)]
    pub fn op_dyn_status(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Pwsr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24, 1, 0, Pwsr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Pwsr {
    #[inline(always)]
    fn default() -> Pwsr {
        <crate::RegValueT<Pwsr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Disr_SPEC;
impl crate::sealed::RegSpec for Disr_SPEC {
    type DataType = u32;
}

#[doc = "Device Interface Input Current Status Register"]
pub type Disr = crate::RegValueT<Disr_SPEC>;

impl Disr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn pwr_devactive_status(
        self,
    ) -> crate::common::RegisterField<0, 0x7ff, 1, 0, u16, u16, Disr_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0x7ff,1,0,u16,u16,Disr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn op_devactive_status(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Disr_SPEC, crate::common::R> {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,Disr_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Disr {
    #[inline(always)]
    fn default() -> Disr {
        <crate::RegValueT<Disr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Misr_SPEC;
impl crate::sealed::RegSpec for Misr_SPEC {
    type DataType = u32;
}

#[doc = "Miscellaneous Input Current Status Register"]
pub type Misr = crate::RegValueT<Misr_SPEC>;

impl Misr {
    #[doc = "The status of the PCSMPACCEPT input."]
    #[inline(always)]
    pub fn pcsmpaccept_status(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Misr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Misr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Status of the device interface DEVACCEPT inputs.  \n\nThere is one bit for each device interface DEVQACCEPTn.  For example, bit 8 is for Q-Channel 0 DEVQACCEPTn and bit 9 for Q-Channel 1 DEVQACCEPTn.   Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
    #[inline(always)]
    pub fn devaccept_status(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Misr_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Misr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Status of the device interface DEVDENY inputs.  \n\nThere is one bit for each device interface DEVQDENY.  For example, bit 16 is for Q-Channel 0 DEVQDENY, and bit 17 for Q-Channel 1 DEVQDENY.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
    #[inline(always)]
    pub fn devdeny_status(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Misr_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,Misr_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Misr {
    #[inline(always)]
    fn default() -> Misr {
        <crate::RegValueT<Misr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stsr_SPEC;
impl crate::sealed::RegSpec for Stsr_SPEC {
    type DataType = u32;
}

#[doc = "Stored Status Register"]
pub type Stsr = crate::RegValueT<Stsr_SPEC>;

impl Stsr {
    #[doc = "Status of the DEVDENY signals from the last device interface Q-Channel transition.  For Q-Channel:  There is one bit for each device interface DEVQDENY.  For example, bit 0 is for Q-Channel 0 DEVQDENY, and bit 1 for Q-Channel 1 DEVQDENY.  Refer to PPU_DISR.PWR_DEVACTIVE_STATUS for device enumeration."]
    #[inline(always)]
    pub fn stored_devdeny(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Stsr_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Stsr_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Stsr {
    #[inline(always)]
    fn default() -> Stsr {
        <crate::RegValueT<Stsr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Unlk_SPEC;
impl crate::sealed::RegSpec for Unlk_SPEC {
    type DataType = u32;
}

#[doc = "Unlock register"]
pub type Unlk = crate::RegValueT<Unlk_SPEC>;

impl Unlk {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn unlock(self) -> crate::common::RegisterFieldBool<0, 1, 0, Unlk_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Unlk_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Unlk {
    #[inline(always)]
    fn default() -> Unlk {
        <crate::RegValueT<Unlk_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwcr_SPEC;
impl crate::sealed::RegSpec for Pwcr_SPEC {
    type DataType = u32;
}

#[doc = "Power Configuration Register"]
pub type Pwcr = crate::RegValueT<Pwcr_SPEC>;

impl Pwcr {
    #[doc = "When set to 1 enables the device interface handshake for transitions.  All available bits are reset to 1. \n\nThere is one bit for each device interface channel.  For example, bit 0 is for Q-Channel 0, and bit 1 is for Q-Channel 1.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
    #[inline(always)]
    pub fn devreqen(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Pwcr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Pwcr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "These bits enable the power mode DEVACTIVE inputs.  When a bit is to 1 the related DEVACTIVE input is enabled, when set to 0 it is disabled.  All available bits are reset to 1.  \n\nThere is one bit for each device interface Q-Channel DEVQACTIVE.  For example, bit 8 is for the Q-Channel 0 DEVQACTIVE, and bit 9 for the Q-Channel 1 DEVQACTIVE.  Refer to PPU_IDR0.DEVCHAN for device channel enumeration."]
    #[inline(always)]
    pub fn pwr_devactiveen(
        self,
    ) -> crate::common::RegisterField<8, 0x7ff, 1, 0, u16, u16, Pwcr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x7ff,1,0,u16,u16,Pwcr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn op_devactiveen(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Pwcr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,Pwcr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Pwcr {
    #[inline(always)]
    fn default() -> Pwcr {
        <crate::RegValueT<Pwcr_SPEC> as RegisterValue<_>>::new(771)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ptcr_SPEC;
impl crate::sealed::RegSpec for Ptcr_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Transition Configuration Register"]
pub type Ptcr = crate::RegValueT<Ptcr_SPEC>;

impl Ptcr {
    #[doc = "Transition behavior between ON and WARM_RST.  This bit should not be modified when the PPU is in WARM_RST, or if the PPU is performing a transition, otherwise PPU behavior is UNPREDICTABLE.  \n0:  The PPU does not perform a device interface handshake when transitioning between ON and WARM_RST.  \n1:  The PPU performs a device interface handshake when transitioning between ON and WARM_RST.  This disables all Q-Channels for this transition."]
    #[inline(always)]
    pub fn warm_rst_devreqen(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Ptcr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ptcr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn dbg_recov_porst_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Ptcr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ptcr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ptcr {
    #[inline(always)]
    fn default() -> Ptcr {
        <crate::RegValueT<Ptcr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Imr_SPEC;
impl crate::sealed::RegSpec for Imr_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt Mask Register"]
pub type Imr = crate::RegValueT<Imr_SPEC>;

impl Imr {
    #[doc = "Static full policy transition completion event mask."]
    #[inline(always)]
    pub fn sta_policy_trn_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Imr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Static transition acceptance event mask."]
    #[inline(always)]
    pub fn sta_accept_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Imr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Static transition denial event mask."]
    #[inline(always)]
    pub fn sta_deny_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Imr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn emu_accept_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Imr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn emu_deny_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Imr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locked_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, Imr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Imr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Imr {
    #[inline(always)]
    fn default() -> Imr {
        <crate::RegValueT<Imr_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Aimr_SPEC;
impl crate::sealed::RegSpec for Aimr_SPEC {
    type DataType = u32;
}

#[doc = "Additional Interrupt Mask Register"]
pub type Aimr = crate::RegValueT<Aimr_SPEC>;

impl Aimr {
    #[doc = "Unsupported Policy event mask."]
    #[inline(always)]
    pub fn unspt_policy_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Aimr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic transition acceptance event mask."]
    #[inline(always)]
    pub fn dyn_accept_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Aimr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic transition denial event mask."]
    #[inline(always)]
    pub fn dyn_deny_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Aimr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sta_policy_pwr_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Aimr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sta_policy_op_irq_mask(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Aimr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Aimr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Aimr {
    #[inline(always)]
    fn default() -> Aimr {
        <crate::RegValueT<Aimr_SPEC> as RegisterValue<_>>::new(6)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Isr_SPEC;
impl crate::sealed::RegSpec for Isr_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt Status Register"]
pub type Isr = crate::RegValueT<Isr_SPEC>;

impl Isr {
    #[doc = "Static full policy transition completion event status."]
    #[inline(always)]
    pub fn sta_policy_trn_irq(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Static transition acceptance event status."]
    #[inline(always)]
    pub fn sta_accept_irq(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Static transition denial event status."]
    #[inline(always)]
    pub fn sta_deny_irq(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn emu_accept_irq(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn emu_deny_irq(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn locked_irq(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Isr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates there is an interrupt event pending in the Additional Interrupt Status Register (PPU_AISR)."]
    #[inline(always)]
    pub fn other_irq(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, Isr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, Isr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pwr_active_edge_irq(
        self,
    ) -> crate::common::RegisterField<8, 0x7ff, 1, 0, u16, u16, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x7ff,1,0,u16,u16,Isr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn op_active_edge_irq(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Isr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,Isr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Isr {
    #[inline(always)]
    fn default() -> Isr {
        <crate::RegValueT<Isr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Aisr_SPEC;
impl crate::sealed::RegSpec for Aisr_SPEC {
    type DataType = u32;
}

#[doc = "Additional Interrupt Status Register"]
pub type Aisr = crate::RegValueT<Aisr_SPEC>;

impl Aisr {
    #[doc = "Unsupported Policy event status."]
    #[inline(always)]
    pub fn unspt_policy_irq(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Aisr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic transition acceptance event status."]
    #[inline(always)]
    pub fn dyn_accept_irq(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Aisr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic transition denial event status."]
    #[inline(always)]
    pub fn dyn_deny_irq(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Aisr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sta_policy_pwr_irq(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Aisr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sta_policy_op_irq(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Aisr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Aisr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Aisr {
    #[inline(always)]
    fn default() -> Aisr {
        <crate::RegValueT<Aisr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iesr_SPEC;
impl crate::sealed::RegSpec for Iesr_SPEC {
    type DataType = u32;
}

#[doc = "Input Edge Sensitivity Register"]
pub type Iesr = crate::RegValueT<Iesr_SPEC>;

impl Iesr {
    #[doc = "DEVACTIVE 0 edge sensitivity."]
    #[inline(always)]
    pub fn devactive00_edge(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DEVACTIVE 1 edge sensitivity."]
    #[inline(always)]
    pub fn devactive01_edge(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DEVACTIVE 2 edge sensitivity."]
    #[inline(always)]
    pub fn devactive02_edge(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive03_edge(
        self,
    ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<6,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive04_edge(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive05_edge(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<10,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive06_edge(
        self,
    ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<12,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive07_edge(
        self,
    ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<14,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive08_edge(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive09_edge(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive10_edge(
        self,
    ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Iesr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<20,0x3,1,0,u8,u8,Iesr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Iesr {
    #[inline(always)]
    fn default() -> Iesr {
        <crate::RegValueT<Iesr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Opsr_SPEC;
impl crate::sealed::RegSpec for Opsr_SPEC {
    type DataType = u32;
}

#[doc = "Operating Mode Active Edge Sensitivity Register"]
pub type Opsr = crate::RegValueT<Opsr_SPEC>;

impl Opsr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive16_edge(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive17_edge(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive18_edge(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive19_edge(
        self,
    ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<6,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive20_edge(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive21_edge(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<10,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive22_edge(
        self,
    ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<12,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn devactive23_edge(
        self,
    ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, Opsr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<14,0x3,1,0,u8,u8,Opsr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Opsr {
    #[inline(always)]
    fn default() -> Opsr {
        <crate::RegValueT<Opsr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Funrr_SPEC;
impl crate::sealed::RegSpec for Funrr_SPEC {
    type DataType = u32;
}

#[doc = "Functional Retention RAM Configuration Register"]
pub type Funrr = crate::RegValueT<Funrr_SPEC>;

impl Funrr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn func_ret_ram_cfg(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Funrr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Funrr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Funrr {
    #[inline(always)]
    fn default() -> Funrr {
        <crate::RegValueT<Funrr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fulrr_SPEC;
impl crate::sealed::RegSpec for Fulrr_SPEC {
    type DataType = u32;
}

#[doc = "Full Retention RAM Configuration Register"]
pub type Fulrr = crate::RegValueT<Fulrr_SPEC>;

impl Fulrr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn full_ret_ram_cfg(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Fulrr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Fulrr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fulrr {
    #[inline(always)]
    fn default() -> Fulrr {
        <crate::RegValueT<Fulrr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Memrr_SPEC;
impl crate::sealed::RegSpec for Memrr_SPEC {
    type DataType = u32;
}

#[doc = "Memory Retention RAM Configuration Register"]
pub type Memrr = crate::RegValueT<Memrr_SPEC>;

impl Memrr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn mem_ret_ram_cfg(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Memrr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Memrr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Memrr {
    #[inline(always)]
    fn default() -> Memrr {
        <crate::RegValueT<Memrr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Edtr0_SPEC;
impl crate::sealed::RegSpec for Edtr0_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Entry Delay Register 0"]
pub type Edtr0 = crate::RegValueT<Edtr0_SPEC>;

impl Edtr0 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn off_del(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mem_ret_del(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn logic_ret_del(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn full_ret_del(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Edtr0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,Edtr0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Edtr0 {
    #[inline(always)]
    fn default() -> Edtr0 {
        <crate::RegValueT<Edtr0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Edtr1_SPEC;
impl crate::sealed::RegSpec for Edtr1_SPEC {
    type DataType = u32;
}

#[doc = "Power Mode Entry Delay Register 1"]
pub type Edtr1 = crate::RegValueT<Edtr1_SPEC>;

impl Edtr1 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn mem_off_del(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Edtr1_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Edtr1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn func_ret_del(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Edtr1_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Edtr1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Edtr1 {
    #[inline(always)]
    fn default() -> Edtr1 {
        <crate::RegValueT<Edtr1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dcdr0_SPEC;
impl crate::sealed::RegSpec for Dcdr0_SPEC {
    type DataType = u32;
}

#[doc = "Device Control Delay Configuration Register 0"]
pub type Dcdr0 = crate::RegValueT<Dcdr0_SPEC>;

impl Dcdr0 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn clken_rst_dly(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dcdr0_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Dcdr0_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn iso_clken_dly(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Dcdr0_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Dcdr0_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rst_hwstat_dly(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Dcdr0_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,Dcdr0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Dcdr0 {
    #[inline(always)]
    fn default() -> Dcdr0 {
        <crate::RegValueT<Dcdr0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dcdr1_SPEC;
impl crate::sealed::RegSpec for Dcdr1_SPEC {
    type DataType = u32;
}

#[doc = "Device Control Delay Configuration Register 1"]
pub type Dcdr1 = crate::RegValueT<Dcdr1_SPEC>;

impl Dcdr1 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn iso_rst_dly(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dcdr1_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Dcdr1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn clken_iso_dly(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Dcdr1_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Dcdr1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Dcdr1 {
    #[inline(always)]
    fn default() -> Dcdr1 {
        <crate::RegValueT<Dcdr1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Idr0_SPEC;
impl crate::sealed::RegSpec for Idr0_SPEC {
    type DataType = u32;
}

#[doc = "PPU Identification Register 0"]
pub type Idr0 = crate::RegValueT<Idr0_SPEC>;

impl Idr0 {
    #[doc = "No. of Device Interface Channels.\n0: This is a P-Channel PPU.  Refer to PPU_IDR1.OP_ACTIVE for the number of DEVPACTIVE inputs and their meaning.\nnon-zero: The value is the number of Q-Channels.\n\nThe device enumeration is:\nDevice 0: SRSS PDCM,\nDevice 1: CPUSS SEQ between SS level LPD500 EXP & PERI Q-Channel"]
    #[inline(always)]
    pub fn devchan(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Idr0_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "No. of operating modes supported is NUM_OPMODE + 1."]
    #[inline(always)]
    pub fn num_opmode(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Idr0_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "OFF support."]
    #[inline(always)]
    pub fn sta_off_spt(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "OFF_EMU support."]
    #[inline(always)]
    pub fn sta_off_emu_spt(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "MEM_RET support."]
    #[inline(always)]
    pub fn sta_mem_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "MEM_RET_EMU support."]
    #[inline(always)]
    pub fn sta_mem_ret_emu_spt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "LOGIC_RET support."]
    #[inline(always)]
    pub fn sta_lgc_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "MEM_OFF support."]
    #[inline(always)]
    pub fn sta_mem_off_spt(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FULL_RET support."]
    #[inline(always)]
    pub fn sta_full_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FUNC_RET support."]
    #[inline(always)]
    pub fn sta_func_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "ON support."]
    #[inline(always)]
    pub fn sta_on_spt(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "WARM_RST support.  Ignore this bit.  Do not use WARM_RST."]
    #[inline(always)]
    pub fn sta_wrm_rst_spt(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "DBG_RECOV support."]
    #[inline(always)]
    pub fn sta_dbg_recov_spt(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<18, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic OFF support."]
    #[inline(always)]
    pub fn dyn_off_spt(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic OFF_EMU support."]
    #[inline(always)]
    pub fn dyn_off_emu_spt(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic MEM_RET support."]
    #[inline(always)]
    pub fn dyn_mem_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<22, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic MEM_RET_EMU support"]
    #[inline(always)]
    pub fn dyn_mem_ret_emu_spt(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic LOGIC_RET support."]
    #[inline(always)]
    pub fn dyn_lgc_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic MEM_OFF support."]
    #[inline(always)]
    pub fn dyn_mem_off_spt(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic FULL_RET support."]
    #[inline(always)]
    pub fn dyn_full_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic FUNC_RET support."]
    #[inline(always)]
    pub fn dyn_func_ret_spt(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic ON support."]
    #[inline(always)]
    pub fn dyn_on_spt(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Dynamic WARM_RST support."]
    #[inline(always)]
    pub fn dyn_wrm_rst_spt(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, Idr0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<29, 1, 0, Idr0_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Idr0 {
    #[inline(always)]
    fn default() -> Idr0 {
        <crate::RegValueT<Idr0_SPEC> as RegisterValue<_>>::new(336806146)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Idr1_SPEC;
impl crate::sealed::RegSpec for Idr1_SPEC {
    type DataType = u32;
}

#[doc = "PPU Identification Register 1"]
pub type Idr1 = crate::RegValueT<Idr1_SPEC>;

impl Idr1 {
    #[doc = "Power mode entry delay support."]
    #[inline(always)]
    pub fn pwr_mode_entry_del_spt(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Software device delay control configuration support."]
    #[inline(always)]
    pub fn sw_dev_del_spt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Lock and the lock interrupt event are supported."]
    #[inline(always)]
    pub fn lock_spt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mem_ret_ram_reg(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn full_ret_ram_reg(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn func_ret_ram_reg(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Power policy transition completion event status."]
    #[inline(always)]
    pub fn sta_policy_pwr_irq_spt(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Operating policy transition completion event status."]
    #[inline(always)]
    pub fn sta_policy_op_irq_spt(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn op_active(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "OFF to MEM_RET direct transition.  Indicates if direct transitions from OFF to MEM_RET and from OFF_EMU to MEM_RET_EMU are supported."]
    #[inline(always)]
    pub fn off_mem_ret_trans(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Idr1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, Idr1_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Idr1 {
    #[inline(always)]
    fn default() -> Idr1 {
        <crate::RegValueT<Idr1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iidr_SPEC;
impl crate::sealed::RegSpec for Iidr_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Identification Register"]
pub type Iidr = crate::RegValueT<Iidr_SPEC>;

impl Iidr {
    #[doc = "Implementer identification.  \\[11:8\\] The JEP106 continuation code of the implementer.  \\[7\\] Always 0.  \\[6:0\\] The JEP106 identity code of the implementer.  For an Arm implementation, bits \\[11:0\\] are 0x43B."]
    #[inline(always)]
    pub fn implementer(
        self,
    ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Iidr_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xfff,1,0,u16,u16,Iidr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Minor revision of the product."]
    #[inline(always)]
    pub fn revision(
        self,
    ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Iidr_SPEC, crate::common::R> {
        crate::common::RegisterField::<12,0xf,1,0,u8,u8,Iidr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Major revision of the product."]
    #[inline(always)]
    pub fn variant(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Iidr_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,Iidr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "PPU part identification."]
    #[inline(always)]
    pub fn product_id(
        self,
    ) -> crate::common::RegisterField<20, 0xfff, 1, 0, u16, u16, Iidr_SPEC, crate::common::R> {
        crate::common::RegisterField::<20,0xfff,1,0,u16,u16,Iidr_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Iidr {
    #[inline(always)]
    fn default() -> Iidr {
        <crate::RegValueT<Iidr_SPEC> as RegisterValue<_>>::new(190907451)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Aidr_SPEC;
impl crate::sealed::RegSpec for Aidr_SPEC {
    type DataType = u32;
}

#[doc = "Architecture Identification Register"]
pub type Aidr = crate::RegValueT<Aidr_SPEC>;

impl Aidr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn arch_rev_minor(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Aidr_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Aidr_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn arch_rev_major(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Aidr_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Aidr_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Aidr {
    #[inline(always)]
    fn default() -> Aidr {
        <crate::RegValueT<Aidr_SPEC> as RegisterValue<_>>::new(17)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pid4_SPEC;
impl crate::sealed::RegSpec for Pid4_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (PID4)"]
pub type Pid4 = crate::RegValueT<Pid4_SPEC>;

impl Pid4 {
    #[doc = "The JEP106 continuation code of the implementer, which is 0x4 hardcoded value."]
    #[inline(always)]
    pub fn implementer_11_8(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pid4_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pid4_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Pid4 {
    #[inline(always)]
    fn default() -> Pid4 {
        <crate::RegValueT<Pid4_SPEC> as RegisterValue<_>>::new(4)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pid0_SPEC;
impl crate::sealed::RegSpec for Pid0_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (PID0)"]
pub type Pid0 = crate::RegValueT<Pid0_SPEC>;

impl Pid0 {
    #[doc = "PPU part identification bits \\[7:0\\]."]
    #[inline(always)]
    pub fn product_id_7_0(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Pid0_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Pid0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Pid0 {
    #[inline(always)]
    fn default() -> Pid0 {
        <crate::RegValueT<Pid0_SPEC> as RegisterValue<_>>::new(182)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pid1_SPEC;
impl crate::sealed::RegSpec for Pid1_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (PID1)"]
pub type Pid1 = crate::RegValueT<Pid1_SPEC>;

impl Pid1 {
    #[doc = "PPU part identification bits \\[11:8\\]"]
    #[inline(always)]
    pub fn product_id_11_8(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pid1_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pid1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "JEP106_ID bits \\[3:0\\]"]
    #[inline(always)]
    pub fn implementer_3_0(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pid1_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pid1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Pid1 {
    #[inline(always)]
    fn default() -> Pid1 {
        <crate::RegValueT<Pid1_SPEC> as RegisterValue<_>>::new(176)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pid2_SPEC;
impl crate::sealed::RegSpec for Pid2_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (PID2)"]
pub type Pid2 = crate::RegValueT<Pid2_SPEC>;

impl Pid2 {
    #[doc = "JEP106_ID bits \\[6:4\\]"]
    #[inline(always)]
    pub fn implementer_6_4(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Pid2_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,Pid2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Constant HIGH"]
    #[inline(always)]
    pub fn const_high(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Pid2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, Pid2_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Revision 1(4 bits)"]
    #[inline(always)]
    pub fn rev_const(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pid2_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pid2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Pid2 {
    #[inline(always)]
    fn default() -> Pid2 {
        <crate::RegValueT<Pid2_SPEC> as RegisterValue<_>>::new(27)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pid3_SPEC;
impl crate::sealed::RegSpec for Pid3_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (PID3)"]
pub type Pid3 = crate::RegValueT<Pid3_SPEC>;

impl Pid3 {
    #[doc = "Constant LOW (4 bits)"]
    #[inline(always)]
    pub fn pid3_rev_const(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pid3_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pid3_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Minor revision of the product."]
    #[inline(always)]
    pub fn pid3_revision(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pid3_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pid3_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Pid3 {
    #[inline(always)]
    fn default() -> Pid3 {
        <crate::RegValueT<Pid3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Id0_SPEC;
impl crate::sealed::RegSpec for Id0_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (ID0)"]
pub type Id0 = crate::RegValueT<Id0_SPEC>;

impl Id0 {
    #[doc = "ID0 hard coded value"]
    #[inline(always)]
    pub fn id0(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id0_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Id0 {
    #[inline(always)]
    fn default() -> Id0 {
        <crate::RegValueT<Id0_SPEC> as RegisterValue<_>>::new(13)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Id1_SPEC;
impl crate::sealed::RegSpec for Id1_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (ID1)"]
pub type Id1 = crate::RegValueT<Id1_SPEC>;

impl Id1 {
    #[doc = "ID1 hardcoded value"]
    #[inline(always)]
    pub fn id1(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id1_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Id1 {
    #[inline(always)]
    fn default() -> Id1 {
        <crate::RegValueT<Id1_SPEC> as RegisterValue<_>>::new(240)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Id2_SPEC;
impl crate::sealed::RegSpec for Id2_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (ID2)"]
pub type Id2 = crate::RegValueT<Id2_SPEC>;

impl Id2 {
    #[doc = "ID2 hardcoded value"]
    #[inline(always)]
    pub fn id2(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id2_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Id2 {
    #[inline(always)]
    fn default() -> Id2 {
        <crate::RegValueT<Id2_SPEC> as RegisterValue<_>>::new(5)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Id3_SPEC;
impl crate::sealed::RegSpec for Id3_SPEC {
    type DataType = u32;
}

#[doc = "Implementation Defined Identification Register (ID3)"]
pub type Id3 = crate::RegValueT<Id3_SPEC>;

impl Id3 {
    #[doc = "ID3 hardcoded value"]
    #[inline(always)]
    pub fn id3(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id3_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id3_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Id3 {
    #[inline(always)]
    fn default() -> Id3 {
        <crate::RegValueT<Id3_SPEC> as RegisterValue<_>>::new(177)
    }
}
