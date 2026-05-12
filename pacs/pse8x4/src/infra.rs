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
#[doc = r"LPPASS infrastructure"]
unsafe impl ::core::marker::Send for super::Infra {}
unsafe impl ::core::marker::Sync for super::Infra {}
impl super::Infra {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Low Power Clock divider for PTC (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn clock_ptc_lp_div(
        &self,
    ) -> &'static crate::common::Reg<self::ClockPtcLpDiv_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClockPtcLpDiv_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Low Power Clock divider for DAC (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn clock_dac_lp_div(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::ClockDacLpDiv_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8usize))
        }
    }

    #[doc = "Clock enable for IP priority enabler (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn clock_prio_hs_div(
        &self,
    ) -> &'static crate::common::Reg<self::ClockPrioHsDiv_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClockPrioHsDiv_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Sub IP Block IP priority enabler configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn prio_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::PrioCfg_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x20usize))
        }
    }

    #[doc = "LPOSC configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn lposc(self) -> crate::infra::Lposc {
        unsafe { crate::infra::_Lposc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(256usize)) }
    }

    #[doc = "AREF configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn aref(self) -> crate::infra::Aref {
        unsafe { crate::infra::_Aref::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(512usize)) }
    }

    #[doc = "PRB configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn prb(self) -> crate::infra::Prb {
        unsafe { crate::infra::_Prb::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(768usize)) }
    }

    #[doc = "Wakeup Timer configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn timer(self) -> crate::infra::Timer {
        unsafe { crate::infra::_Timer::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(1024usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClockPtcLpDiv_SPEC;
impl crate::sealed::RegSpec for ClockPtcLpDiv_SPEC {
    type DataType = u32;
}

#[doc = "Low Power Clock divider for PTC (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type ClockPtcLpDiv = crate::RegValueT<ClockPtcLpDiv_SPEC>;

impl ClockPtcLpDiv {
    #[doc = "Actual divide value is DIV_VAL+1. The root clock for this divider is the LPPASS LPOSC (4.096MHz nominal).  This field is only used if the PTC is enabled (AC.PTC_CMP0(1)_EN=1) and the Autonomous Controller is configured for LP mode (ACTRLR.STATUS.MODE=LP)."]
    #[inline(always)]
    pub fn div_val(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, ClockPtcLpDiv_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            ClockPtcLpDiv_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClockPtcLpDiv {
    #[inline(always)]
    fn default() -> ClockPtcLpDiv {
        <crate::RegValueT<ClockPtcLpDiv_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClockDacLpDiv_SPEC;
impl crate::sealed::RegSpec for ClockDacLpDiv_SPEC {
    type DataType = u32;
}

#[doc = "Low Power Clock divider for DAC (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type ClockDacLpDiv = crate::RegValueT<ClockDacLpDiv_SPEC>;

impl ClockDacLpDiv {
    #[doc = "Actual divide value is DIV_VAL+1.  The root clock for this divider is the LPPASS LPOSC (4.096MHz nominal). This field is only used if the DAC is enabled (AC.DAC0(1)_EN=1) and the Autonomous Controller is configured for LP mode (ACTRLR.STATUS.MODE=LP)."]
    #[inline(always)]
    pub fn div_val(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, ClockDacLpDiv_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            ClockDacLpDiv_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClockDacLpDiv {
    #[inline(always)]
    fn default() -> ClockDacLpDiv {
        <crate::RegValueT<ClockDacLpDiv_SPEC> as RegisterValue<_>>::new(3)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ClockPrioHsDiv_SPEC;
impl crate::sealed::RegSpec for ClockPrioHsDiv_SPEC {
    type DataType = u32;
}

#[doc = "Clock enable for IP priority enabler (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type ClockPrioHsDiv = crate::RegValueT<ClockPrioHsDiv_SPEC>;

impl ClockPrioHsDiv {
    #[doc = "Actual divide value is DIV_VAL+1.  The DIV value must be set to ensure that the corresponding clock rate is set to 4MHz.  (The high speed system clock frequency is expected to be set to 80MHz, therby a defult DIV_VAL of 19 yields a 4MHz PRIO_HS clock)."]
    #[inline(always)]
    pub fn div_val(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        ClockPrioHsDiv_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            ClockPrioHsDiv_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClockPrioHsDiv {
    #[inline(always)]
    fn default() -> ClockPrioHsDiv {
        <crate::RegValueT<ClockPrioHsDiv_SPEC> as RegisterValue<_>>::new(19)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PrioCfg_SPEC;
impl crate::sealed::RegSpec for PrioCfg_SPEC {
    type DataType = u32;
}

#[doc = "Sub IP Block IP priority enabler configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type PrioCfg = crate::RegValueT<PrioCfg_SPEC>;

impl PrioCfg {
    #[doc = "Actual count value is COUNT_VAL+1.  This field determines the time delay between the Autonomous Controller (AC) setting the particular block enable bit and the corresponding assertion of the ready status bit.  The delay time is based on a 4MHz clock (the corresponding delay time is 250ns*COUNT_VAL+1 (Delay time ranges from 250ns to 16us)).  If delay times greater than 16us are required, then multiple PRIO_CFG states must be programmed to generate a cascade of delays (4 PRIO_CFG state*16us=64us maximum possible delay)."]
    #[inline(always)]
    pub fn count_val(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,PrioCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SAR ready"]
    #[inline(always)]
    pub fn sar_ready(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 ready"]
    #[inline(always)]
    pub fn dac0_ready(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 ready"]
    #[inline(always)]
    pub fn dac1_ready(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC comparator 0 ready"]
    #[inline(always)]
    pub fn ptc_cmp0_ready(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC comparator 1 ready"]
    #[inline(always)]
    pub fn ptc_cmp1_ready(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL0 opamp0 ready"]
    #[inline(always)]
    pub fn ctbl0_oa0_ready(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL0 opamp1 ready"]
    #[inline(always)]
    pub fn ctbl0_oa1_ready(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 opamp0 ready"]
    #[inline(always)]
    pub fn ctbl1_oa0_ready(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 opamp1 ready"]
    #[inline(always)]
    pub fn ctbl1_oa1_ready(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, PrioCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, PrioCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for PrioCfg {
    #[inline(always)]
    fn default() -> PrioCfg {
        <crate::RegValueT<PrioCfg_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc = "LPOSC configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Lposc;

#[doc = "LPOSC configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Lposc = &'static _Lposc;

unsafe impl ::core::marker::Sync for _Lposc {}
impl _Lposc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Low Power Oscillator configuration register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<lposc::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lposc::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "LPOSC Trim Register"]
    #[inline(always)]
    pub const fn trim(&self) -> &'static crate::common::Reg<lposc::Trim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lposc::Trim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(240usize),
            )
        }
    }
}

unsafe impl AsPtr for _Lposc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod lposc {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg_SPEC;
    impl crate::sealed::RegSpec for Cfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Low Power Oscillator configuration register"]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "LPOSC functionality"]
        #[inline(always)]
        pub fn mode(
            self,
        ) -> crate::common::RegisterField<
            30,
            0x1,
            1,
            0,
            cfg::Mode,
            cfg::Mode,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                30,
                0x1,
                1,
                0,
                cfg::Mode,
                cfg::Mode,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Master enable for LPOSC oscillator.  This bit must be high at all times for all functions to work properly.  Hardware will automatically disable the LPOSC during HIBERNATE and XRES."]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Cfg {
        #[inline(always)]
        fn default() -> Cfg {
            <crate::RegValueT<Cfg_SPEC> as RegisterValue<_>>::new(2147483648)
        }
    }
    pub mod cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Mode_SPEC;
        pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
        impl Mode {
            #[doc = "LPOSC always ON"]
            pub const ALWAYS_ON: Self = Self::new(0);

            #[doc = "LPOSC duty cycled based on AC Wakeup Signal"]
            pub const DUTY_CYCLED: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trim_SPEC;
    impl crate::sealed::RegSpec for Trim_SPEC {
        type DataType = u32;
    }

    #[doc = "LPOSC Trim Register"]
    pub type Trim = crate::RegValueT<Trim_SPEC>;

    impl Trim {
        #[doc = "LPOSC frequency trim"]
        #[inline(always)]
        pub fn lposc_ctrl_ftrim(
            self,
        ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, Trim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,Trim_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LPOSC temperature compensation trim"]
        #[inline(always)]
        pub fn lposc_ctrl_tctrim(
            self,
        ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, Trim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x1f,1,0,u8,u8,Trim_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LPOSC reference trims"]
        #[inline(always)]
        pub fn lposc_ctrl_reftrim(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Trim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,Trim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Trim {
        #[inline(always)]
        fn default() -> Trim {
            <crate::RegValueT<Trim_SPEC> as RegisterValue<_>>::new(1048875)
        }
    }
}

#[doc = "AREF configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Aref;

#[doc = "AREF configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Aref = &'static _Aref;

unsafe impl ::core::marker::Sync for _Aref {}
impl _Aref {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "AREF control"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<aref::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim0(
        &self,
    ) -> &'static crate::common::Reg<aref::VrefTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::VrefTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(208usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim1(
        &self,
    ) -> &'static crate::common::Reg<aref::VrefTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::VrefTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(212usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim2(
        &self,
    ) -> &'static crate::common::Reg<aref::VrefTrim2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::VrefTrim2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(216usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim3(
        &self,
    ) -> &'static crate::common::Reg<aref::VrefTrim3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::VrefTrim3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(220usize),
            )
        }
    }

    #[doc = "IZTAT Trim bits"]
    #[inline(always)]
    pub const fn iztat_trim0(
        &self,
    ) -> &'static crate::common::Reg<aref::IztatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::IztatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(224usize),
            )
        }
    }

    #[doc = "IPTAT Trim bits"]
    #[inline(always)]
    pub const fn iptat_trim0(
        &self,
    ) -> &'static crate::common::Reg<aref::IptatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::IptatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(228usize),
            )
        }
    }

    #[doc = "IPTAT Trim bits"]
    #[inline(always)]
    pub const fn iptat_trim1(
        &self,
    ) -> &'static crate::common::Reg<aref::IptatTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::IptatTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(232usize),
            )
        }
    }

    #[doc = "ICTAT Trim bits"]
    #[inline(always)]
    pub const fn ictat_trim0(
        &self,
    ) -> &'static crate::common::Reg<aref::IctatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::IctatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(236usize),
            )
        }
    }

    #[doc = "ICTAT Trim bits"]
    #[inline(always)]
    pub const fn ictat_trim1(
        &self,
    ) -> &'static crate::common::Reg<aref::IctatTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::IctatTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(240usize),
            )
        }
    }

    #[doc = "ICTAT Trim bits"]
    #[inline(always)]
    pub const fn ictat_trim2(
        &self,
    ) -> &'static crate::common::Reg<aref::IctatTrim2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<aref::IctatTrim2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(244usize),
            )
        }
    }
}

unsafe impl AsPtr for _Aref {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod aref {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "AREF control"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "bandgap voltage select control"]
        #[inline(always)]
        pub fn vref_sel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x1,
            1,
            0,
            ctrl::VrefSel,
            ctrl::VrefSel,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x1,
                1,
                0,
                ctrl::VrefSel,
                ctrl::VrefSel,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Ctrl {
        #[inline(always)]
        fn default() -> Ctrl {
            <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod ctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct VrefSel_SPEC;
        pub type VrefSel = crate::EnumBitfieldStruct<u8, VrefSel_SPEC>;
        impl VrefSel {
            #[doc = "Use locally generated Vref"]
            pub const LOCAL: Self = Self::new(0);

            #[doc = "Use externally supplied Vref (aref_ext_vref)"]
            pub const EXTERNAL: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VrefTrim0_SPEC;
    impl crate::sealed::RegSpec for VrefTrim0_SPEC {
        type DataType = u32;
    }

    #[doc = "VREF Trim bits"]
    pub type VrefTrim0 = crate::RegValueT<VrefTrim0_SPEC>;

    impl VrefTrim0 {
        #[doc = "bandgap absolute voltage output trim (in signed magnitude format)\nMSB is not in use, selection from 0x00 - 0x0F\n0x00 : No Voltage Trim Adjustment\n0x0F : Maximum Positive Trim Adjustment (+20mV)"]
        #[inline(always)]
        pub fn vref_abs_trim(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, VrefTrim0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,VrefTrim0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for VrefTrim0 {
        #[inline(always)]
        fn default() -> VrefTrim0 {
            <crate::RegValueT<VrefTrim0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VrefTrim1_SPEC;
    impl crate::sealed::RegSpec for VrefTrim1_SPEC {
        type DataType = u32;
    }

    #[doc = "VREF Trim bits"]
    pub type VrefTrim1 = crate::RegValueT<VrefTrim1_SPEC>;

    impl VrefTrim1 {
        #[doc = "bandgap voltage temperature correction trim\n0x00 : Minimum temperature correction (smallest PTAT voltage)\n0x3F : Maximum temperature correction (largest PTAT voltage)"]
        #[inline(always)]
        pub fn vref_tempco_trim(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, VrefTrim1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,VrefTrim1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for VrefTrim1 {
        #[inline(always)]
        fn default() -> VrefTrim1 {
            <crate::RegValueT<VrefTrim1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VrefTrim2_SPEC;
    impl crate::sealed::RegSpec for VrefTrim2_SPEC {
        type DataType = u32;
    }

    #[doc = "VREF Trim bits"]
    pub type VrefTrim2 = crate::RegValueT<VrefTrim2_SPEC>;

    impl VrefTrim2 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_iptat2_ictat_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, VrefTrim2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,VrefTrim2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for VrefTrim2 {
        #[inline(always)]
        fn default() -> VrefTrim2 {
            <crate::RegValueT<VrefTrim2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VrefTrim3_SPEC;
    impl crate::sealed::RegSpec for VrefTrim3_SPEC {
        type DataType = u32;
    }

    #[doc = "VREF Trim bits"]
    pub type VrefTrim3 = crate::RegValueT<VrefTrim3_SPEC>;

    impl VrefTrim3 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_iptat2_dac_trim(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, VrefTrim3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,VrefTrim3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for VrefTrim3 {
        #[inline(always)]
        fn default() -> VrefTrim3 {
            <crate::RegValueT<VrefTrim3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IztatTrim0_SPEC;
    impl crate::sealed::RegSpec for IztatTrim0_SPEC {
        type DataType = u32;
    }

    #[doc = "IZTAT Trim bits"]
    pub type IztatTrim0 = crate::RegValueT<IztatTrim0_SPEC>;

    impl IztatTrim0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn iztat_coarse_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, IztatTrim0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,IztatTrim0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IZTAT temperature correction trim (RMB)\n0x00 : No IZTAT temperature correction\n0xFF : Maximum IZTAT temperature correction\n\nAs this is a Risk Mitigation Register, it should be loaded with 0x08."]
        #[inline(always)]
        pub fn iztat_fine_trim(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, IztatTrim0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,IztatTrim0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IztatTrim0 {
        #[inline(always)]
        fn default() -> IztatTrim0 {
            <crate::RegValueT<IztatTrim0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IptatTrim0_SPEC;
    impl crate::sealed::RegSpec for IptatTrim0_SPEC {
        type DataType = u32;
    }

    #[doc = "IPTAT Trim bits"]
    pub type IptatTrim0 = crate::RegValueT<IptatTrim0_SPEC>;

    impl IptatTrim0 {
        #[doc = "IPTAT coarse trim\n0x0 : Minimum IPTAT current (~150nA at room)\n0xF : Maximum IPTAT current (~350nA at room)"]
        #[inline(always)]
        pub fn iptat_coarse_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, IptatTrim0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,IptatTrim0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IPTAT fine trim\n0x0 : Minimum CTMB IPTAT Current (~875nA)\n0xF : Maximum CTMB IPTAT Current (~1.1uA)"]
        #[inline(always)]
        pub fn iptat_fine_trim(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, IptatTrim0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,IptatTrim0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IptatTrim0 {
        #[inline(always)]
        fn default() -> IptatTrim0 {
            <crate::RegValueT<IptatTrim0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IptatTrim1_SPEC;
    impl crate::sealed::RegSpec for IptatTrim1_SPEC {
        type DataType = u32;
    }

    #[doc = "IPTAT Trim bits"]
    pub type IptatTrim1 = crate::RegValueT<IptatTrim1_SPEC>;

    impl IptatTrim1 {
        #[doc = "IPTAT DAC trim\n0x0 : Minimum IPTAT current (~150nA at room)\n0xF : Maximum IPTAT current (~350nA at room)"]
        #[inline(always)]
        pub fn iptat_dac_trim(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, IptatTrim1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,IptatTrim1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IptatTrim1 {
        #[inline(always)]
        fn default() -> IptatTrim1 {
            <crate::RegValueT<IptatTrim1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IctatTrim0_SPEC;
    impl crate::sealed::RegSpec for IctatTrim0_SPEC {
        type DataType = u32;
    }

    #[doc = "ICTAT Trim bits"]
    pub type IctatTrim0 = crate::RegValueT<IctatTrim0_SPEC>;

    impl IctatTrim0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, IctatTrim0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,IctatTrim0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IctatTrim0 {
        #[inline(always)]
        fn default() -> IctatTrim0 {
            <crate::RegValueT<IctatTrim0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IctatTrim1_SPEC;
    impl crate::sealed::RegSpec for IctatTrim1_SPEC {
        type DataType = u32;
    }

    #[doc = "ICTAT Trim bits"]
    pub type IctatTrim1 = crate::RegValueT<IctatTrim1_SPEC>;

    impl IctatTrim1 {
        #[doc = "ICTAT coarse trim\n0x0 : Minimum IPTAT current (~150nA at room)\n0xF : Maximum IPTAT current (~350nA at room)"]
        #[inline(always)]
        pub fn ictat_coarse_trim(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, IctatTrim1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,IctatTrim1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IctatTrim1 {
        #[inline(always)]
        fn default() -> IctatTrim1 {
            <crate::RegValueT<IctatTrim1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IctatTrim2_SPEC;
    impl crate::sealed::RegSpec for IctatTrim2_SPEC {
        type DataType = u32;
    }

    #[doc = "ICTAT Trim bits"]
    pub type IctatTrim2 = crate::RegValueT<IctatTrim2_SPEC>;

    impl IctatTrim2 {
        #[doc = "ICTAT fine trim\n0x0 : Minimum CTMB IPTAT Current (~875nA)\n0xF : Maximum CTMB IPTAT Current (~1.1uA)"]
        #[inline(always)]
        pub fn ictat_fine_trim(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, IctatTrim2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,IctatTrim2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IctatTrim2 {
        #[inline(always)]
        fn default() -> IctatTrim2 {
            <crate::RegValueT<IctatTrim2_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "PRB configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Prb;

#[doc = "PRB configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Prb = &'static _Prb;

unsafe impl ::core::marker::Sync for _Prb {}
impl _Prb {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "PRB VREF Control"]
    #[inline(always)]
    pub const fn vref_ctrl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<prb::VrefCtrl_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _Prb {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod prb {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VrefCtrl_SPEC;
    impl crate::sealed::RegSpec for VrefCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "PRB VREF Control"]
    pub type VrefCtrl = crate::RegValueT<VrefCtrl_SPEC>;

    impl VrefCtrl {
        #[doc = "PRB VREF reference configuration"]
        #[inline(always)]
        pub fn cfg(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1,
            1,
            0,
            vref_ctrl::Cfg,
            vref_ctrl::Cfg,
            VrefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1,
                1,
                0,
                vref_ctrl::Cfg,
                vref_ctrl::Cfg,
                VrefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "TAP location for PRB VREF"]
        #[inline(always)]
        pub fn val(
            self,
        ) -> crate::common::RegisterField<
            4,
            0xf,
            1,
            0,
            vref_ctrl::Val,
            vref_ctrl::Val,
            VrefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0xf,
                1,
                0,
                vref_ctrl::Val,
                vref_ctrl::Val,
                VrefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "PRB VREF enable control"]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterField<
            31,
            0x1,
            1,
            0,
            vref_ctrl::En,
            vref_ctrl::En,
            VrefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                31,
                0x1,
                1,
                0,
                vref_ctrl::En,
                vref_ctrl::En,
                VrefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for VrefCtrl {
        #[inline(always)]
        fn default() -> VrefCtrl {
            <crate::RegValueT<VrefCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod vref_ctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Cfg_SPEC;
        pub type Cfg = crate::EnumBitfieldStruct<u8, Cfg_SPEC>;
        impl Cfg {
            #[doc = "reference derived from VBG"]
            pub const VBG: Self = Self::new(0);

            #[doc = "reference derived from VDDA"]
            pub const VDDA: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Val_SPEC;
        pub type Val = crate::EnumBitfieldStruct<u8, Val_SPEC>;
        impl Val {
            #[doc = "N/A"]
            pub const TAP_0: Self = Self::new(0);

            #[doc = "N/A"]
            pub const TAP_1: Self = Self::new(1);

            #[doc = "N/A"]
            pub const TAP_2: Self = Self::new(2);

            #[doc = "N/A"]
            pub const TAP_3: Self = Self::new(3);

            #[doc = "N/A"]
            pub const TAP_4: Self = Self::new(4);

            #[doc = "N/A"]
            pub const TAP_5: Self = Self::new(5);

            #[doc = "N/A"]
            pub const TAP_6: Self = Self::new(6);

            #[doc = "N/A"]
            pub const TAP_7: Self = Self::new(7);

            #[doc = "N/A"]
            pub const TAP_8: Self = Self::new(8);

            #[doc = "N/A"]
            pub const TAP_9: Self = Self::new(9);

            #[doc = "N/A"]
            pub const TAP_10: Self = Self::new(10);

            #[doc = "N/A"]
            pub const TAP_11: Self = Self::new(11);

            #[doc = "N/A"]
            pub const TAP_12: Self = Self::new(12);

            #[doc = "N/A"]
            pub const TAP_13: Self = Self::new(13);

            #[doc = "N/A"]
            pub const TAP_14: Self = Self::new(14);

            #[doc = "N/A"]
            pub const TAP_15: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct En_SPEC;
        pub type En = crate::EnumBitfieldStruct<u8, En_SPEC>;
        impl En {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const ENABLED: Self = Self::new(1);
        }
    }
}

#[doc = "Wakeup Timer configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Timer;

#[doc = "Wakeup Timer configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Timer = &'static _Timer;

unsafe impl ::core::marker::Sync for _Timer {}
impl _Timer {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Timer trigger control register"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<timer::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<timer::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Timer trigger configuration register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<timer::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<timer::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Timer trigger period register"]
    #[inline(always)]
    pub const fn period(
        &self,
    ) -> &'static crate::common::Reg<timer::Period_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<timer::Period_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }
}

unsafe impl AsPtr for _Timer {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod timer {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Timer trigger control register"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "0=disabled, 1=enabled\n\nThis timer (downcounter) is used by the Autonomous Controller (AC) as a wakeup source ( Autonomous Controller Action (ACT) = WAIT_FOR and Condition (COND) = TIMER_DONE_WAKE).\n\nEven if CTRL.ENABLED is set, the Timer is held in Reset until the Autonomous Controller is running (ACTRLR.STATUS.STATUS= RUNNING).  The Timer automatically resets whenenever the Autonomous Controller transitions between HS and LP modes, is paused, or disabled. The timer will generate a wakeup signal to the AC whenever it reaches Terminal Count (0)."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Ctrl {
        #[inline(always)]
        fn default() -> Ctrl {
            <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg_SPEC;
    impl crate::sealed::RegSpec for Cfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Timer trigger configuration register"]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "Select Clock source of the Timer"]
        #[inline(always)]
        pub fn clock_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            cfg::ClockSel,
            cfg::ClockSel,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                cfg::ClockSel,
                cfg::ClockSel,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cfg {
        #[inline(always)]
        fn default() -> Cfg {
            <crate::RegValueT<Cfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct ClockSel_SPEC;
        pub type ClockSel = crate::EnumBitfieldStruct<u8, ClockSel_SPEC>;
        impl ClockSel {
            #[doc = "Timer clocked from CLK_LPOSC (nominally 4.096MHz)"]
            pub const CLK_LPOSC: Self = Self::new(0);

            #[doc = "Timer clocked from CLK_LF (nominally 32kHz)"]
            pub const CLK_LF: Self = Self::new(1);

            #[doc = "N/A"]
            pub const TBD_0: Self = Self::new(2);

            #[doc = "N/A"]
            pub const TBD_1: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Period_SPEC;
    impl crate::sealed::RegSpec for Period_SPEC {
        type DataType = u32;
    }

    #[doc = "Timer trigger period register"]
    pub type Period = crate::RegValueT<Period_SPEC>;

    impl Period {
        #[doc = "Actual timer period is PER_VAL+1 (1 to 65536)."]
        #[inline(always)]
        pub fn per_val(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Period_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Period_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Period {
        #[inline(always)]
        fn default() -> Period {
            <crate::RegValueT<Period_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
