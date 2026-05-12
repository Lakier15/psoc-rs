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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Tue, 12 May 2026 17:21:49 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"RAMC0/1/2"]
unsafe impl ::core::marker::Send for super::Ramc {}
unsafe impl ::core::marker::Sync for super::Ramc {}
impl super::Ramc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "ECC control"]
    #[inline(always)]
    pub const fn ecc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::EccCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "ECC status 0"]
    #[inline(always)]
    pub const fn ecc_status0(
        &self,
    ) -> &'static crate::common::Reg<self::EccStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::EccStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "ECC status 1"]
    #[inline(always)]
    pub const fn ecc_status1(
        &self,
    ) -> &'static crate::common::Reg<self::EccStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::EccStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "ECC match"]
    #[inline(always)]
    pub const fn ecc_match(
        &self,
    ) -> &'static crate::common::Reg<self::EccMatch_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccMatch_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "SRAM power partition power control"]
    #[inline(always)]
    pub const fn pwr_macro_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrMacroCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrMacroCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "SRAM power partition power control Lock"]
    #[inline(always)]
    pub const fn pwr_macro_ctl_lock(
        &self,
    ) -> &'static crate::common::Reg<self::PwrMacroCtlLock_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrMacroCtlLock_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(576usize),
            )
        }
    }

    #[doc = "SRAM power switch power up & sequence delay"]
    #[inline(always)]
    pub const fn pwr_delay_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::PwrDelayCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PwrDelayCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(640usize),
            )
        }
    }

    #[doc = "MPC Memory Protection Controller registers"]
    #[inline(always)]
    pub const fn mpc(self) -> crate::ramc::Mpc {
        unsafe { crate::ramc::_Mpc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(16384usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl_SPEC;
impl crate::sealed::RegSpec for Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Control"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "Wait states."]
    #[inline(always)]
    pub fn sram_ws(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ctl::SramWs,
        ctl::SramWs,
        Ctl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ctl::SramWs,
            ctl::SramWs,
            Ctl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Force EAM clock gating to be always ON.\n0: Disabled\n1: Enabled\n\nThis bit provides fail safe mechanism for dynamic clock gating added on EAM block."]
    #[inline(always)]
    pub fn clock_force(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct SramWs_SPEC;
    pub type SramWs = crate::EnumBitfieldStruct<u8, SramWs_SPEC>;
    impl SramWs {
        #[doc = "N/A"]
        pub const WS_0: Self = Self::new(0);

        #[doc = "N/A"]
        pub const WS_1: Self = Self::new(1);

        #[doc = "N/A"]
        pub const WS_2: Self = Self::new(2);

        #[doc = "N/A"]
        pub const WS_3: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Status"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Write buffer empty. This information is used when entering DeepSleep power mode: WB_EMPTY must be \'1\' before a transition to system DeepSleep power mode.\n\'0\': Write buffer NOT empty.\n\'1\': Write buffer empty.\n\nNote: the SRAM controller write buffer is only used when ECC checking is enabled. (RAMi_CTL.ECC_EN is \'1\')."]
    #[inline(always)]
    pub fn wb_empty(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "After a PWR_MACRO_CTL.OFF change this flag indicates if the new power mode has taken effect or not. \n1: Indicates change is effective;\n0: Indicates change is in progress;"]
    #[inline(always)]
    pub fn pwr_done(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Status {
    #[inline(always)]
    fn default() -> Status {
        <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(17)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccCtl_SPEC;
impl crate::sealed::RegSpec for EccCtl_SPEC {
    type DataType = u32;
}

#[doc = "ECC control"]
pub type EccCtl = crate::RegValueT<EccCtl_SPEC>;

impl EccCtl {
    #[doc = "ECC enable:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn en(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1,
        1,
        0,
        ecc_ctl::En,
        ecc_ctl::En,
        EccCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1,
            1,
            0,
            ecc_ctl::En,
            ecc_ctl::En,
            EccCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "ECC auto correction:\n\'0\': Disabled. Corrected ECC errors are ONLY HW corrected \'on-the-fly\' (not corrected in the SRAM). Fault reporting is enabled.\n\'1\': Enabled. Correctable ECC errors are HW corrected \'on-the-fly\' and in the SRAM, without CPU intervention. Fault reporting is enabled.\n\nNote: This field is ignored when EN is \'0\' or when CHECK_EN is \'0\'."]
    #[inline(always)]
    pub fn auto_correct(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "ECC parity injection:\n\'0\': Disabled.\n\'1\': Enabled. Instead of calculating the parity from the transfer\'s write data, the parity is taken from PARITY upon a match of the transfer\'s write address with ECC_MATCH.WORD_ADDR (no match is performed on the transfer\'s write strobes/mask).\n\nNote: Parity injection invalidates the write buffer for this word address. If only a part of 64-bit data word is written AND consistency should be maintained, STATUS.ALL_WB_EMPTY is \'1\' should be checked before.\n\nNote: This field is ignored when EN is \'0\'."]
    #[inline(always)]
    pub fn inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "ECC checking enable:\n\'0\': Disabled. No ECC checking and associated bus errors. No fault reporting. Intended for SRAM initialization.\n\'1\': Enabled.\n\nNote: This field is ignored when EN is \'0\'."]
    #[inline(always)]
    pub fn check_en(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, EccCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Injected parity."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0x7f,1,0,u8,u8,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccCtl {
    #[inline(always)]
    fn default() -> EccCtl {
        <crate::RegValueT<EccCtl_SPEC> as RegisterValue<_>>::new(3)
    }
}
pub mod ecc_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct En_SPEC;
    pub type En = crate::EnumBitfieldStruct<u8, En_SPEC>;
    impl En {
        #[doc = "N/A"]
        pub const ECC_DISABLED: Self = Self::new(0);

        #[doc = "N/A"]
        pub const ECC_ENABLED: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccStatus0_SPEC;
impl crate::sealed::RegSpec for EccStatus0_SPEC {
    type DataType = u32;
}

#[doc = "ECC status 0"]
pub type EccStatus0 = crate::RegValueT<EccStatus0_SPEC>;

impl EccStatus0 {
    #[doc = "ECC error address. This register captures the address location when ECC error happens."]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        EccStatus0_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            EccStatus0_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for EccStatus0 {
    #[inline(always)]
    fn default() -> EccStatus0 {
        <crate::RegValueT<EccStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccStatus1_SPEC;
impl crate::sealed::RegSpec for EccStatus1_SPEC {
    type DataType = u32;
}

#[doc = "ECC status 1"]
pub type EccStatus1 = crate::RegValueT<EccStatus1_SPEC>;

impl EccStatus1 {
    #[doc = "This register captures the ECC syndrome when ECC error happens."]
    #[inline(always)]
    pub fn syndrome(
        self,
    ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, EccStatus1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x7f,1,0,u8,u8,EccStatus1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for EccStatus1 {
    #[inline(always)]
    fn default() -> EccStatus1 {
        <crate::RegValueT<EccStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccMatch_SPEC;
impl crate::sealed::RegSpec for EccMatch_SPEC {
    type DataType = u32;
}

#[doc = "ECC match"]
pub type EccMatch = crate::RegValueT<EccMatch_SPEC>;

impl EccMatch {
    #[doc = "Specifies the word address where an error will be injected.\n- On a write transfer to this SRAM address and when the ECC_CTL.INJ_EN bit is \'1\', the parity (ECC_CTL.PARITY) is injected."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<0, 0x1ffffff, 1, 0, u32, u32, EccMatch_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1ffffff,1,0,u32,u32,EccMatch_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccMatch {
    #[inline(always)]
    fn default() -> EccMatch {
        <crate::RegValueT<EccMatch_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrMacroCtl_SPEC;
impl crate::sealed::RegSpec for PwrMacroCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power partition power control"]
pub type PwrMacroCtl = crate::RegValueT<PwrMacroCtl_SPEC>;

impl PwrMacroCtl {
    #[doc = "Each bit represent the individual RAM power partition power state.  One bit for each macro of RAM controller when all 32 bits are populated as 32 independent power partitions.\n0: Macros in power partion is to be powered-ON\n1: Macros in power partion is to be powered-OFF\n\nNote 1: it is not allowed to disable a macro during access to its address range.\nNote 2: it is not allowed to disable few macros while enable others in the same AHB write transaction.\n\nIt is mandatory to check for STATUS.PWR_DONE to become 1 once this PWR_MACRO_DTL register contents are changed to ensure SRAM mode transition is completed successfully."]
    #[inline(always)]
    pub fn off(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        PwrMacroCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PwrMacroCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrMacroCtl {
    #[inline(always)]
    fn default() -> PwrMacroCtl {
        <crate::RegValueT<PwrMacroCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrMacroCtlLock_SPEC;
impl crate::sealed::RegSpec for PwrMacroCtlLock_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power partition power control Lock"]
pub type PwrMacroCtlLock = crate::RegValueT<PwrMacroCtlLock_SPEC>;

impl PwrMacroCtlLock {
    #[doc = "Prohibits Read/Write access to PWR_MACRO_CTL register when this field is not equal to 0.  Requires at least two different writes to unlock.\nNote that this field is 2 bits to force multiple writes only.\nBy default AHB reads/writes to PWR_MACRO_CTL register are locked."]
    #[inline(always)]
    pub fn pwr_macro_ctl_lock(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        pwr_macro_ctl_lock::PwrMacroCtlLock,
        pwr_macro_ctl_lock::PwrMacroCtlLock,
        PwrMacroCtlLock_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            pwr_macro_ctl_lock::PwrMacroCtlLock,
            pwr_macro_ctl_lock::PwrMacroCtlLock,
            PwrMacroCtlLock_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PwrMacroCtlLock {
    #[inline(always)]
    fn default() -> PwrMacroCtlLock {
        <crate::RegValueT<PwrMacroCtlLock_SPEC> as RegisterValue<_>>::new(3)
    }
}
pub mod pwr_macro_ctl_lock {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMacroCtlLock_SPEC;
    pub type PwrMacroCtlLock = crate::EnumBitfieldStruct<u8, PwrMacroCtlLock_SPEC>;
    impl PwrMacroCtlLock {
        #[doc = "No effect"]
        pub const NO_CHG: Self = Self::new(0);

        #[doc = "Clears bit 0"]
        pub const CLR_0: Self = Self::new(1);

        #[doc = "Clears bit 1"]
        pub const CLR_1: Self = Self::new(2);

        #[doc = "Sets both bits 0 and 1"]
        pub const SET_01: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PwrDelayCtl_SPEC;
impl crate::sealed::RegSpec for PwrDelayCtl_SPEC {
    type DataType = u32;
}

#[doc = "SRAM power switch power up & sequence delay"]
pub type PwrDelayCtl = crate::RegValueT<PwrDelayCtl_SPEC>;

impl PwrDelayCtl {
    #[doc = "Number of IMO clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn up(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, PwrDelayCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,PwrDelayCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of IMO clock cycles delay needed for sequence-0 of SRAM power transition"]
    #[inline(always)]
    pub fn seq0_delay(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, PwrDelayCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,PwrDelayCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of IMO clock cycles delay needed for sequence-1 of SRAM power transition"]
    #[inline(always)]
    pub fn seq1_delay(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, PwrDelayCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,PwrDelayCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PwrDelayCtl {
    #[inline(always)]
    fn default() -> PwrDelayCtl {
        <crate::RegValueT<PwrDelayCtl_SPEC> as RegisterValue<_>>::new(151126025)
    }
}

#[doc = "MPC Memory Protection Controller registers"]
#[non_exhaustive]
pub struct _Mpc;

#[doc = "MPC Memory Protection Controller registers"]
pub type Mpc = &'static _Mpc;

unsafe impl ::core::marker::Sync for _Mpc {}
impl _Mpc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<mpc::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<mpc::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "Max value of block-based index register"]
    #[inline(always)]
    pub const fn blk_max(&self) -> &'static crate::common::Reg<mpc::BlkMax_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mpc::BlkMax_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "Block size & initialization in progress"]
    #[inline(always)]
    pub const fn blk_cfg(&self) -> &'static crate::common::Reg<mpc::BlkCfg_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mpc::BlkCfg_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
    #[inline(always)]
    pub const fn blk_idx(
        &self,
    ) -> &'static crate::common::Reg<mpc::BlkIdx_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::BlkIdx_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
    #[inline(always)]
    pub const fn blk_lut(
        &self,
    ) -> &'static crate::common::Reg<mpc::BlkLut_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::BlkLut_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "Control register with lock bit and auto-increment only"]
    #[inline(always)]
    pub const fn rot_ctrl(
        &self,
    ) -> &'static crate::common::Reg<mpc::RotCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::RotCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Max value of block-based index register for ROT"]
    #[inline(always)]
    pub const fn rot_blk_max(
        &self,
    ) -> &'static crate::common::Reg<mpc::RotBlkMax_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mpc::RotBlkMax_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "Same as BLK_CFG"]
    #[inline(always)]
    pub const fn rot_blk_cfg(
        &self,
    ) -> &'static crate::common::Reg<mpc::RotBlkCfg_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mpc::RotBlkCfg_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(524usize),
            )
        }
    }

    #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
    #[inline(always)]
    pub const fn rot_blk_idx(
        &self,
    ) -> &'static crate::common::Reg<mpc::RotBlkIdx_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::RotBlkIdx_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(528usize),
            )
        }
    }

    #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
    #[inline(always)]
    pub const fn rot_blk_pc(
        &self,
    ) -> &'static crate::common::Reg<mpc::RotBlkPc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::RotBlkPc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(532usize),
            )
        }
    }

    #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
    #[inline(always)]
    pub const fn rot_blk_lut(
        &self,
    ) -> &'static crate::common::Reg<mpc::RotBlkLut_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::RotBlkLut_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(536usize),
            )
        }
    }
}

unsafe impl AsPtr for _Mpc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod mpc {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg_SPEC;
    impl crate::sealed::RegSpec for Cfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "Response Configuration for Security and PC violations\n0: Read-Zero Write Ignore (RAZ/WI)\n1: Bus Error"]
        #[inline(always)]
        pub fn response(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Cfg {
        #[inline(always)]
        fn default() -> Cfg {
            <crate::RegValueT<Cfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "Auto-increment BLK_IDX by 1 for this protection context as a side effect of each read/write access to BLK_LUT"]
        #[inline(always)]
        pub fn auto_inc(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Security lockdown for this protection context. Software can set this bit but not clear it once set.  When set, write operations to BLK_LUT are not possible  from this protection context. Setting LOCK also blocks writes to CTRL itself (for that PC copy). All writes are ignored."]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Ctrl {
        #[inline(always)]
        fn default() -> Ctrl {
            <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(256)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlkMax_SPEC;
    impl crate::sealed::RegSpec for BlkMax_SPEC {
        type DataType = u32;
    }

    #[doc = "Max value of block-based index register"]
    pub type BlkMax = crate::RegValueT<BlkMax_SPEC>;

    impl BlkMax {
        #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; See product datasheet for details on protection of external memories."]
        #[inline(always)]
        pub fn value(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BlkMax_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                BlkMax_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for BlkMax {
        #[inline(always)]
        fn default() -> BlkMax {
            <crate::RegValueT<BlkMax_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlkCfg_SPEC;
    impl crate::sealed::RegSpec for BlkCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Block size & initialization in progress"]
    pub type BlkCfg = crate::RegValueT<BlkCfg_SPEC>;

    impl BlkCfg {
        #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ... up to 15: 1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
        #[inline(always)]
        pub fn block_size(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, BlkCfg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to BLK_LUT is blocked (BLK_IDX increment is also ignored). The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
        #[inline(always)]
        pub fn init_in_progress(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkCfg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for BlkCfg {
        #[inline(always)]
        fn default() -> BlkCfg {
            <crate::RegValueT<BlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlkIdx_SPEC;
    impl crate::sealed::RegSpec for BlkIdx_SPEC {
        type DataType = u32;
    }

    #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
    pub type BlkIdx = crate::RegValueT<BlkIdx_SPEC>;

    impl BlkIdx {
        #[doc = "Index value for accessing block-based lookup table using BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
        #[inline(always)]
        pub fn value(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BlkIdx_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                BlkIdx_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for BlkIdx {
        #[inline(always)]
        fn default() -> BlkIdx {
            <crate::RegValueT<BlkIdx_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlkLut_SPEC;
    impl crate::sealed::RegSpec for BlkLut_SPEC {
        type DataType = u32;
    }

    #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
    pub type BlkLut = crate::RegValueT<BlkLut_SPEC>;

    impl BlkLut {
        #[doc = "NS bit for block 0 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 1 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 2 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 3 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 4 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 5 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 6 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 7 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 8 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns8(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 9 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns9(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 10 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns10(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 11 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns11(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 12 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns12(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 13 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns13(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 14 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns14(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 15 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns15(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 16 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns16(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 17 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns17(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 18 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns18(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 19 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns19(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 20 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns20(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 21 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns21(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<21,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 22 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns22(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<22,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 23 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns23(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<23,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 24 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns24(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 25 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns25(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 26 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns26(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 27 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns27(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 28 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns28(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 29 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns29(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<29,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 30 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns30(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 31 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns31(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for BlkLut {
        #[inline(always)]
        fn default() -> BlkLut {
            <crate::RegValueT<BlkLut_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotCtrl_SPEC;
    impl crate::sealed::RegSpec for RotCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Control register with lock bit and auto-increment only"]
    pub type RotCtrl = crate::RegValueT<RotCtrl_SPEC>;

    impl RotCtrl {
        #[doc = "Auto-increment BLK_IDX by 1 for each read/write of ROT_BLK_LUT"]
        #[inline(always)]
        pub fn auto_inc(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RotCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Security lockdown for the root-of-trust configuration registers. Software can set this bit but not clear it once set.  When set, write operations to ROT_BLK_LUT are not possible. Write is ignored."]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, RotCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RotCtrl {
        #[inline(always)]
        fn default() -> RotCtrl {
            <crate::RegValueT<RotCtrl_SPEC> as RegisterValue<_>>::new(256)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotBlkMax_SPEC;
    impl crate::sealed::RegSpec for RotBlkMax_SPEC {
        type DataType = u32;
    }

    #[doc = "Max value of block-based index register for ROT"]
    pub type RotBlkMax = crate::RegValueT<RotBlkMax_SPEC>;

    impl RotBlkMax {
        #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
        #[inline(always)]
        pub fn value(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RotBlkMax_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RotBlkMax_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RotBlkMax {
        #[inline(always)]
        fn default() -> RotBlkMax {
            <crate::RegValueT<RotBlkMax_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotBlkCfg_SPEC;
    impl crate::sealed::RegSpec for RotBlkCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Same as BLK_CFG"]
    pub type RotBlkCfg = crate::RegValueT<RotBlkCfg_SPEC>;

    impl RotBlkCfg {
        #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ...up to 15:1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
        #[inline(always)]
        pub fn block_size(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RotBlkCfg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to ROT_BLK_LUT is RAZWI. The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
        #[inline(always)]
        pub fn init_in_progress(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, RotBlkCfg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RotBlkCfg {
        #[inline(always)]
        fn default() -> RotBlkCfg {
            <crate::RegValueT<RotBlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotBlkIdx_SPEC;
    impl crate::sealed::RegSpec for RotBlkIdx_SPEC {
        type DataType = u32;
    }

    #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
    pub type RotBlkIdx = crate::RegValueT<RotBlkIdx_SPEC>;

    impl RotBlkIdx {
        #[doc = "Index value for accessing block-based lookup table using ROT_BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
        #[inline(always)]
        pub fn value(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RotBlkIdx_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RotBlkIdx_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RotBlkIdx {
        #[inline(always)]
        fn default() -> RotBlkIdx {
            <crate::RegValueT<RotBlkIdx_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotBlkPc_SPEC;
    impl crate::sealed::RegSpec for RotBlkPc_SPEC {
        type DataType = u32;
    }

    #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
    pub type RotBlkPc = crate::RegValueT<RotBlkPc_SPEC>;

    impl RotBlkPc {
        #[doc = "Specify PC values for ROT_BLK_IDX and ROT_BLK_LUT"]
        #[inline(always)]
        pub fn pc(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RotBlkPc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,RotBlkPc_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RotBlkPc {
        #[inline(always)]
        fn default() -> RotBlkPc {
            <crate::RegValueT<RotBlkPc_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RotBlkLut_SPEC;
    impl crate::sealed::RegSpec for RotBlkLut_SPEC {
        type DataType = u32;
    }

    #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
    pub type RotBlkLut = crate::RegValueT<RotBlkLut_SPEC>;

    impl RotBlkLut {
        #[doc = "W/R/NS bits for block 0 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr0(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 1 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr1(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 2 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr2(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 3 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr3(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 4 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr4(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 5 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr5(
            self,
        ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 6 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr6(
            self,
        ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 7 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr7(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RotBlkLut {
        #[inline(always)]
        fn default() -> RotBlkLut {
            <crate::RegValueT<RotBlkLut_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
