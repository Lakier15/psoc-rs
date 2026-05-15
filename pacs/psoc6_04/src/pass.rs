/*
(c) 2016-2026, Infineon Technologies AG or an affiliate of Infineon Technologies AG.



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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:50 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"PASS top-level MMIO (AREF, LPOSC, FIFO, INTR, Trigger)"]
unsafe impl ::core::marker::Send for super::Pass {}
unsafe impl ::core::marker::Sync for super::Pass {}
impl super::Pass {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Interrupt cause register"]
    #[inline(always)]
    pub const fn intr_cause(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Deepsleep clock select"]
    #[inline(always)]
    pub const fn dpslp_clock_sel(
        &self,
    ) -> &'static crate::common::Reg<self::DpslpClockSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DpslpClockSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Analog power configuration"]
    #[inline(always)]
    pub const fn ana_pwr_cfg(
        &self,
    ) -> &'static crate::common::Reg<self::AnaPwrCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AnaPwrCfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Clock select for CTBm"]
    #[inline(always)]
    pub const fn ctbm_clock_sel(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::CtbmClockSel_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x20usize))
        }
    }

    #[doc = "Deepsleep control for SARv3"]
    #[inline(always)]
    pub const fn sar_dpslp_ctrl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::SarDpslpCtrl_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x30usize))
        }
    }

    #[doc = "Clock select for SARv3"]
    #[inline(always)]
    pub const fn sar_clock_sel(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::SarClockSel_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x40usize))
        }
    }

    #[doc = "SAR trigger scan control status"]
    #[inline(always)]
    pub const fn sar_tr_scan_cnt_status(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::SarTrScanCntStatus_SPEC, crate::common::R>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x50usize))
        }
    }

    #[doc = "SAR trigger scan control"]
    #[inline(always)]
    pub const fn sar_tr_scan_cnt(
        &self,
    ) -> &'static crate::common::Reg<self::SarTrScanCnt_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SarTrScanCnt_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "SAR HW trigger override"]
    #[inline(always)]
    pub const fn sar_ovr_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SarOvrCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SarOvrCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "SAR simultaneous trigger control"]
    #[inline(always)]
    pub const fn sar_simult_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SarSimultCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SarSimultCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "SAR simultaneous start control"]
    #[inline(always)]
    pub const fn sar_simult_fw_start_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SarSimultFwStartCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SarSimultFwStartCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "SAR trigger out control"]
    #[inline(always)]
    pub const fn sar_tr_out_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SarTrOutCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SarTrOutCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim0(
        &self,
    ) -> &'static crate::common::Reg<self::VrefTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VrefTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3840usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim1(
        &self,
    ) -> &'static crate::common::Reg<self::VrefTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VrefTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3844usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim2(
        &self,
    ) -> &'static crate::common::Reg<self::VrefTrim2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VrefTrim2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3848usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim3(
        &self,
    ) -> &'static crate::common::Reg<self::VrefTrim3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VrefTrim3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3852usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn iztat_trim0(
        &self,
    ) -> &'static crate::common::Reg<self::IztatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IztatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3856usize),
            )
        }
    }

    #[doc = "IZTAT Trim bits"]
    #[inline(always)]
    pub const fn iztat_trim1(
        &self,
    ) -> &'static crate::common::Reg<self::IztatTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IztatTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3860usize),
            )
        }
    }

    #[doc = "IPTAT Trim bits"]
    #[inline(always)]
    pub const fn iptat_trim0(
        &self,
    ) -> &'static crate::common::Reg<self::IptatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IptatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3864usize),
            )
        }
    }

    #[doc = "ICTAT Trim bits"]
    #[inline(always)]
    pub const fn ictat_trim0(
        &self,
    ) -> &'static crate::common::Reg<self::IctatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IctatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3868usize),
            )
        }
    }

    #[doc = "Programmable Analog Subsystem"]
    #[inline(always)]
    pub const fn timer(self) -> crate::pass::Timer {
        unsafe { crate::pass::_Timer::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(256usize)) }
    }

    #[doc = "LPOSC configuration"]
    #[inline(always)]
    pub const fn lposc(self) -> crate::pass::Lposc {
        unsafe { crate::pass::_Lposc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(512usize)) }
    }

    #[doc = "FIFO configuration"]
    #[inline(always)]
    pub fn fifo(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::pass::_Fifo, 2, 0x100> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x300usize))
        }
    }

    #[doc = "AREF configuration"]
    #[inline(always)]
    pub const fn arefv2(self) -> crate::pass::Arefv2 {
        unsafe { crate::pass::_Arefv2::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3584usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrCause_SPEC;
impl crate::sealed::RegSpec for IntrCause_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt cause register"]
pub type IntrCause = crate::RegValueT<IntrCause_SPEC>;

impl IntrCause {
    #[doc = "CTB0 interrupt pending"]
    #[inline(always)]
    pub fn ctb0_int(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTB1 interrupt pending"]
    #[inline(always)]
    pub fn ctb1_int(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTB2 interrupt pending"]
    #[inline(always)]
    pub fn ctb2_int(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTB3 interrupt pending"]
    #[inline(always)]
    pub fn ctb3_int(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTDAC0 interrupt pending"]
    #[inline(always)]
    pub fn ctdac0_int(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTDAC1 interrupt pending"]
    #[inline(always)]
    pub fn ctdac1_int(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTDAC2 interrupt pending"]
    #[inline(always)]
    pub fn ctdac2_int(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTDAC3 interrupt pending"]
    #[inline(always)]
    pub fn ctdac3_int(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR0 interrupt pending"]
    #[inline(always)]
    pub fn sar0_int(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR1 interrupt pending"]
    #[inline(always)]
    pub fn sar1_int(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR2 interrupt pending"]
    #[inline(always)]
    pub fn sar2_int(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR3 interrupt pending"]
    #[inline(always)]
    pub fn sar3_int(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO0 interrupt pending"]
    #[inline(always)]
    pub fn fifo0_int(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO1 interrupt pending"]
    #[inline(always)]
    pub fn fifo1_int(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO2 interrupt pending"]
    #[inline(always)]
    pub fn fifo2_int(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO3 interrupt pending"]
    #[inline(always)]
    pub fn fifo3_int(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrCause {
    #[inline(always)]
    fn default() -> IntrCause {
        <crate::RegValueT<IntrCause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DpslpClockSel_SPEC;
impl crate::sealed::RegSpec for DpslpClockSel_SPEC {
    type DataType = u32;
}

#[doc = "Deepsleep clock select"]
pub type DpslpClockSel = crate::RegValueT<DpslpClockSel_SPEC>;

impl DpslpClockSel {
    #[doc = "Select source for PASS DPSLP Clock"]
    #[inline(always)]
    pub fn dpslp_clock_sel(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1,
        1,
        0,
        dpslp_clock_sel::DpslpClockSel,
        dpslp_clock_sel::DpslpClockSel,
        DpslpClockSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1,
            1,
            0,
            dpslp_clock_sel::DpslpClockSel,
            dpslp_clock_sel::DpslpClockSel,
            DpslpClockSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "CLK_DPSLP divider"]
    #[inline(always)]
    pub fn dpslp_clock_div(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        dpslp_clock_sel::DpslpClockDiv,
        dpslp_clock_sel::DpslpClockDiv,
        DpslpClockSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            dpslp_clock_sel::DpslpClockDiv,
            dpslp_clock_sel::DpslpClockDiv,
            DpslpClockSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DpslpClockSel {
    #[inline(always)]
    fn default() -> DpslpClockSel {
        <crate::RegValueT<DpslpClockSel_SPEC> as RegisterValue<_>>::new(32)
    }
}
pub mod dpslp_clock_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct DpslpClockSel_SPEC;
    pub type DpslpClockSel = crate::EnumBitfieldStruct<u8, DpslpClockSel_SPEC>;
    impl DpslpClockSel {
        #[doc = "CLK_DPSLP is set to CLK_LPOSC"]
        pub const CLK_LPOSC: Self = Self::new(0);

        #[doc = "CLK_DPSLP is set to CLK_MF"]
        pub const CLK_MF: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct DpslpClockDiv_SPEC;
    pub type DpslpClockDiv = crate::EnumBitfieldStruct<u8, DpslpClockDiv_SPEC>;
    impl DpslpClockDiv {
        #[doc = "Transparent mode, feed through selected clock source w/o dividing."]
        pub const NO_DIV: Self = Self::new(0);

        #[doc = "Divide selected clock source by 2"]
        pub const DIV_BY_2: Self = Self::new(1);

        #[doc = "Divide selected clock source by 4"]
        pub const DIV_BY_4: Self = Self::new(2);

        #[doc = "Divide selected clock source by 8"]
        pub const DIV_BY_8: Self = Self::new(3);

        #[doc = "Divide selected clock source by 16"]
        pub const DIV_BY_16: Self = Self::new(4);

        #[doc = "N/A"]
        pub const RSVD_0: Self = Self::new(5);

        #[doc = "N/A"]
        pub const RSVD_1: Self = Self::new(6);

        #[doc = "N/A"]
        pub const RSVD_2: Self = Self::new(7);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AnaPwrCfg_SPEC;
impl crate::sealed::RegSpec for AnaPwrCfg_SPEC {
    type DataType = u32;
}

#[doc = "Analog power configuration"]
pub type AnaPwrCfg = crate::RegValueT<AnaPwrCfg_SPEC>;

impl AnaPwrCfg {
    #[doc = "Power up time for analog blocks.  Fastest power up time is achieved with a setting of 0.  Additional time can be added to allow for analog settling.  The power up time is in CLK_DPSLP cycles. This field is only applicable when CLK_DPSLP is selected using  SAR_CLOCK_SEL register."]
    #[inline(always)]
    pub fn pwr_up_delay(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, AnaPwrCfg_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,AnaPwrCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable duty cycling the SAR resulting in power reduction. This feature works irrespective of the device power mode. To use this feature, the SAR must be configured for deepsleep clocking (SAR_CLOCK_SEL.CLOCK_SEL must be set to CLK_DPSLP), and the SAR must use Timer-based hardware triggering (either by following the guidlines in SAR_OVR_CTRL.HW_TR_TIMER_SEL or SAR_SIMULT_CTRL.SIMULT_HW_TIMER_SEL).\n\nNon-timer based hardware triggers cannot be used nor can the firmware based triggers (FW,Continuous).  Furthermore, trigger collision functionality will be limited to interrupt generation only.\n\n-0: Legacy (SAR not duty cycled)\n-1: SAR duty cycled\n\n<0>: Duty Cycle enable for SAR0\n<1>: Duty Cycle enable for SAR1 (if available)\n<2>: Duty Cycle enable for SAR2 (if available)\n<3>: Duty Cycle enable for SAR3 (if available)"]
    #[inline(always)]
    pub fn duty_cycle_sar_act_en(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, AnaPwrCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,AnaPwrCfg_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for AnaPwrCfg {
    #[inline(always)]
    fn default() -> AnaPwrCfg {
        <crate::RegValueT<AnaPwrCfg_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CtbmClockSel_SPEC;
impl crate::sealed::RegSpec for CtbmClockSel_SPEC {
    type DataType = u32;
}

#[doc = "Clock select for CTBm"]
pub type CtbmClockSel = crate::RegValueT<CtbmClockSel_SPEC>;

impl CtbmClockSel {
    #[doc = "Select source for CTBm Pump Clock."]
    #[inline(always)]
    pub fn pump_clock_sel(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1,
        1,
        0,
        ctbm_clock_sel::PumpClockSel,
        ctbm_clock_sel::PumpClockSel,
        CtbmClockSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1,
            1,
            0,
            ctbm_clock_sel::PumpClockSel,
            ctbm_clock_sel::PumpClockSel,
            CtbmClockSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CtbmClockSel {
    #[inline(always)]
    fn default() -> CtbmClockSel {
        <crate::RegValueT<CtbmClockSel_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod ctbm_clock_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PumpClockSel_SPEC;
    pub type PumpClockSel = crate::EnumBitfieldStruct<u8, PumpClockSel_SPEC>;
    impl PumpClockSel {
        #[doc = "CTBm pump clock set by AREF.CTRL.CLOCK_PUMP_PERI_SEL (Legacy).\n\nWhen configured for legacy operation, the CTBm deeplseep functionality is determined solely by the CTRL.DEEPSLEEP_ON bit."]
        pub const LEGACY: Self = Self::new(0);

        #[doc = "CTBm pump clock sourced from CLK_DPSLP\n\nWhen configured for CLK_DPSLP operation, the CTBm deepsleep functionality is determined by the CTRL.DEEPSLEEP_ON bit AND SAR(s) operation (i.e. CTBm is duty cycled with the SAR(s)).  In this mode, the CTBm should only be used as a buffer/gain stage for the SAR(s)."]
        pub const CLK_DPSLP: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarDpslpCtrl_SPEC;
impl crate::sealed::RegSpec for SarDpslpCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Deepsleep control for SARv3"]
pub type SarDpslpCtrl = crate::RegValueT<SarDpslpCtrl_SPEC>;

impl SarDpslpCtrl {
    #[doc = "enable for SAR deepsleep operation.  SAR_CLOCK_SEL.CLOCK_SEL must be set to 1 for this field to affect SAR operation.\n\n- 0: SAR deeepsleep operation disabled\n- 1: SAR deepsleep operation enabled."]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SarDpslpCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SarDpslpCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SarDpslpCtrl {
    #[inline(always)]
    fn default() -> SarDpslpCtrl {
        <crate::RegValueT<SarDpslpCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarClockSel_SPEC;
impl crate::sealed::RegSpec for SarClockSel_SPEC {
    type DataType = u32;
}

#[doc = "Clock select for SARv3"]
pub type SarClockSel = crate::RegValueT<SarClockSel_SPEC>;

impl SarClockSel {
    #[doc = "SAR clock select"]
    #[inline(always)]
    pub fn clock_sel(
        self,
    ) -> crate::common::RegisterField<
        30,
        0x1,
        1,
        0,
        sar_clock_sel::ClockSel,
        sar_clock_sel::ClockSel,
        SarClockSel_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            30,
            0x1,
            1,
            0,
            sar_clock_sel::ClockSel,
            sar_clock_sel::ClockSel,
            SarClockSel_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SarClockSel {
    #[inline(always)]
    fn default() -> SarClockSel {
        <crate::RegValueT<SarClockSel_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod sar_clock_sel {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct ClockSel_SPEC;
    pub type ClockSel = crate::EnumBitfieldStruct<u8, ClockSel_SPEC>;
    impl ClockSel {
        #[doc = "- 0: legacy: SAR clock source is CLK_PERI (SAR is only operational in chip ACTIVE mode)"]
        pub const LEGACY: Self = Self::new(0);

        #[doc = "- 1: SAR clock source is CLK_DPSLP (SAR can be operational in both chip ACTIVE and DEEPSLEEP modes)"]
        pub const CLK_DPSLP: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarTrScanCntStatus_SPEC;
impl crate::sealed::RegSpec for SarTrScanCntStatus_SPEC {
    type DataType = u32;
}

#[doc = "SAR trigger scan control status"]
pub type SarTrScanCntStatus = crate::RegValueT<SarTrScanCntStatus_SPEC>;

impl SarTrScanCntStatus {
    #[doc = "A read from this register returns the current sample count (possible values are 1 through SCAN_TR_SCAN_CNT.SCAN_CNT+1). This field cannot be read if SAR_CLOCK_SEL.CLOCK_SEL =1."]
    #[inline(always)]
    pub fn scan_cnt_status(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xff,
        1,
        0,
        u8,
        u8,
        SarTrScanCntStatus_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            SarTrScanCntStatus_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SarTrScanCntStatus {
    #[inline(always)]
    fn default() -> SarTrScanCntStatus {
        <crate::RegValueT<SarTrScanCntStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarTrScanCnt_SPEC;
impl crate::sealed::RegSpec for SarTrScanCnt_SPEC {
    type DataType = u32;
}

#[doc = "SAR trigger scan control"]
pub type SarTrScanCnt = crate::RegValueT<SarTrScanCnt_SPEC>;

impl SarTrScanCnt {
    #[doc = "SAR trigger sample counter. This field determines the number of samples a SAR will take when triggered.  The number of samples is SCAN_COUNT+1.\n\nThis feature can be enabled for individual SARs by setting the appropriate bit of SAR_TR_CTRL.TR_SCAN_CNT_SEL.\n\nThis feature can be enabled for simultaneously sampled SARs by setting SAR_SIMULT_TR_CTRL.SIMULT_TR_SCAN_CNT_SEL.\n\nIf SAR.SAMPLE_CTRL.AVG_MODE is set to INTERLEAVED, the SCAN_CNT must be set an integer multiple of  (1<<AVG_CNTR+1)."]
    #[inline(always)]
    pub fn scan_cnt(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, SarTrScanCnt_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,SarTrScanCnt_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SarTrScanCnt {
    #[inline(always)]
    fn default() -> SarTrScanCnt {
        <crate::RegValueT<SarTrScanCnt_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarOvrCtrl_SPEC;
impl crate::sealed::RegSpec for SarOvrCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SAR HW trigger override"]
pub type SarOvrCtrl = crate::RegValueT<SarOvrCtrl_SPEC>;

impl SarOvrCtrl {
    #[doc = "SAR hardware trigger source select (one bit per SAR). SAR must be configured for hardware triggering (SAR.SAMPLE_CTRL.DSI_TRIGGER_EN must be set to 1).\n\n-0: Legacy (tr_sar_in_<N>)\n-1: Timer trigger\n\n<0>: HW Trigger source for SAR0\n<1>: HW Trigger source for SAR1\n<2>: HW Trigger source for SAR2\n<3>: HW Trigger source for SAR3"]
    #[inline(always)]
    pub fn hw_tr_timer_sel(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, SarOvrCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,SarOvrCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SAR trigger sample select (one bit per SAR).\n\n-0: Disabled\n-1: Enabled, SAR takes SAR_TR_SCAN_CNT per trigger (valid for both Firmware and Edge Senstive Hardware triggering, but ignored for Level Sensitive Hardware triggering and CONTINUOUS triggering).  This feature cannot be enabled if the SAR is configured for Non-Tailgating Injection (SAR.INJ_CHAN_CONFIG.INJ_TAILGATING=0 while SAR.INJ_CHAN_CONFIG.INJ_START_EN=1)\n\n<0>: trigger sample select for SAR0\n<1>: trigger sample select for SAR1\n<2>: trigger sample select for SAR2\n<3>: trigger sample select for SAR3"]
    #[inline(always)]
    pub fn tr_scan_cnt_sel(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, SarOvrCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,SarOvrCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SAR EOS interrupt source select (one bit per SAR).  This feature is not available for FW or Continuous triggering.\n\n-0: Legacy (SAR EOS is the source of the SAR EOS interrupt)\n-1: Enabled, SAR EOS interrupt only occurs for the EOS when sample=SAR_TR_SCAN_CNT.SCAN_CNT.\n\n<0>: EOS interrupt sample count select for SAR0\n<1>: EOS interrupt sample count select for SAR1\n<2>: EOS interrupt sample count select for SAR2\n<3>: EOS interrupt sample count select for SAR3"]
    #[inline(always)]
    pub fn eos_intr_scan_cnt_sel(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, SarOvrCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,SarOvrCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SarOvrCtrl {
    #[inline(always)]
    fn default() -> SarOvrCtrl {
        <crate::RegValueT<SarOvrCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarSimultCtrl_SPEC;
impl crate::sealed::RegSpec for SarSimultCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SAR simultaneous trigger control"]
pub type SarSimultCtrl = crate::RegValueT<SarSimultCtrl_SPEC>;

impl SarSimultCtrl {
    #[doc = "SAR simultaneous hardware triggering enable (one bit per SAR)\n-0: disabled\n-1: SAR trigger override enabled (SAR trigger set by SAR_OVR_CTRL register)\n\n<0>: Simultaneuous sampling enable for SAR0\n<1>: Simultaneuous sampling enable for SAR1\n<2>: Simultaneuous sampling enable for SAR2\n<3>: Simultaneuous sampling enable for SAR3\n\nSimultaneous sampling requires at least two bits in this field to be set.\nIf less than two bits are set, this register will not affect SAR operation."]
    #[inline(always)]
    pub fn simult_hw_tr_en(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, SarSimultCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,SarSimultCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Source for Simult Hardware trigger"]
    #[inline(always)]
    pub fn simult_hw_tr_src(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x3,
        1,
        0,
        sar_simult_ctrl::SimultHwTrSrc,
        sar_simult_ctrl::SimultHwTrSrc,
        SarSimultCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x3,
            1,
            0,
            sar_simult_ctrl::SimultHwTrSrc,
            sar_simult_ctrl::SimultHwTrSrc,
            SarSimultCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "SAR hardware trigger source select\n-0: SIMULT_HW_TR_SRC\n-1: Timer trigger"]
    #[inline(always)]
    pub fn simult_hw_tr_timer_sel(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SarSimultCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,SarSimultCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "- 0: trigger signal is a pulse input, a positive edge detected on the trigger signal triggers a new scan.\n- 1: trigger signal is a level input, as long as the trigger signal remains high the SAR will do continuous scans. This field cannot be set when SAR_CLOCK_SEL.CLOCK_SEL =1."]
    #[inline(always)]
    pub fn simult_hw_tr_level(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, SarSimultCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,SarSimultCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "- 0: bypass clock domain synchronization of the Simult trigger signal.\n- 1: synchronize the Simult trigger signal to the SAR clock domain, if needed an edge detect is done in the peripheral clock domain."]
    #[inline(always)]
    pub fn simult_hw_sync_tr(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, SarSimultCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,SarSimultCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Simultaneous trigger sample select\n-0: Disabled\n-1: Enabled, SAR takes SAR_TR_SCAN_CNT per trigger (valid for both Firmware and Edge Senstive Hardware triggering, but ignored for Level Sensitive Hardware triggering and CONTINUOUS triggering) This feature cannot be enabled if either SAR is configured for Non-Tailgating Injection (SAR.INJ_CHAN_CONFIG.INJ_TAILGATING=0 while SAR.INJ_CHAN_CONFIG.INJ_START_EN=1)"]
    #[inline(always)]
    pub fn simult_tr_scan_cnt_sel(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, SarSimultCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,SarSimultCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Simultaneous SAR EOS interrupt source select.  This feature is not available for FW or Continuous triggering.\n\n-0: Legacy (SAR EOS is the source of the SAR EOS interrupt)\n-1: Enabled, SAR EOS interrupt only occurs for the EOS when sample=SAR_TR_SCAN_CNT.SCAN_CNT."]
    #[inline(always)]
    pub fn simult_eos_intr_scan_cnt_sel(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, SarSimultCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,SarSimultCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SarSimultCtrl {
    #[inline(always)]
    fn default() -> SarSimultCtrl {
        <crate::RegValueT<SarSimultCtrl_SPEC> as RegisterValue<_>>::new(524288)
    }
}
pub mod sar_simult_ctrl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct SimultHwTrSrc_SPEC;
    pub type SimultHwTrSrc = crate::EnumBitfieldStruct<u8, SimultHwTrSrc_SPEC>;
    impl SimultHwTrSrc {
        #[doc = "SAR 0 HW Trigger Input"]
        pub const SAR_TR_IN_0: Self = Self::new(0);

        #[doc = "SAR 1 HW Trigger Input"]
        pub const SAR_TR_IN_1: Self = Self::new(1);

        #[doc = "SAR 2 HW Trigger Input"]
        pub const SAR_TR_IN_2: Self = Self::new(2);

        #[doc = "SAR 3 HW Trigger Input"]
        pub const SAR_TR_IN_3: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarSimultFwStartCtrl_SPEC;
impl crate::sealed::RegSpec for SarSimultFwStartCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SAR simultaneous start control"]
pub type SarSimultFwStartCtrl = crate::RegValueT<SarSimultFwStartCtrl_SPEC>;

impl SarSimultFwStartCtrl {
    #[doc = "This field is used to simultaneously FW trigger two or more SARs.\n\n<0>: Firmware trigger for SAR0\n<1>: Firmware trigger for SAR1\n<2>: Firmware trigger for SAR2\n<3>: Firmware trigger for SAR3\n\nIf less than two bits are set, this field has no effect.\n\nWhen firmware writes to this field it will trigger the next scan of enabled channels, hardware clears this bit when the scan started with this trigger is completed. If scanning continuously the trigger is ignored and hardware clears this bit after the next scan is done. This bit is also cleared when the SAR is disabled.  This field cannot be set when SAR_CLOCK_SEL.CLOCK_SEL =1."]
    #[inline(always)]
    pub fn fw_trigger(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        SarSimultFwStartCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            SarSimultFwStartCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "This field is used to configure two or more SARs for continuous operation.\n\n-0: Continuous mode disabled\n-1: Continuously scan enabled channels, ignore triggers.\n\n<0>: Continuous Mode for SAR0\n<1>: Continuous Mode for SAR1\n<2>: Continuous Mode for SAR2\n<3>: Continuous Mode for SAR3\n\nIf less than two bits are set, this field has no effect. This field cannot be set when SAR_CLOCK_SEL.CLOCK_SEL =1."]
    #[inline(always)]
    pub fn continuous(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xf,
        1,
        0,
        u8,
        u8,
        SarSimultFwStartCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xf,
            1,
            0,
            u8,
            u8,
            SarSimultFwStartCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SarSimultFwStartCtrl {
    #[inline(always)]
    fn default() -> SarSimultFwStartCtrl {
        <crate::RegValueT<SarSimultFwStartCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SarTrOutCtrl_SPEC;
impl crate::sealed::RegSpec for SarTrOutCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SAR trigger out control"]
pub type SarTrOutCtrl = crate::RegValueT<SarTrOutCtrl_SPEC>;

impl SarTrOutCtrl {
    #[doc = "SAR0 Trigger Out Source Select"]
    #[inline(always)]
    pub fn sar0_tr_out_sel(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x1,
        1,
        0,
        sar_tr_out_ctrl::Sar0TrOutSel,
        sar_tr_out_ctrl::Sar0TrOutSel,
        SarTrOutCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x1,
            1,
            0,
            sar_tr_out_ctrl::Sar0TrOutSel,
            sar_tr_out_ctrl::Sar0TrOutSel,
            SarTrOutCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "SAR1 Trigger Out Source Select"]
    #[inline(always)]
    pub fn sar1_tr_out_sel(
        self,
    ) -> crate::common::RegisterField<
        1,
        0x1,
        1,
        0,
        sar_tr_out_ctrl::Sar1TrOutSel,
        sar_tr_out_ctrl::Sar1TrOutSel,
        SarTrOutCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            1,
            0x1,
            1,
            0,
            sar_tr_out_ctrl::Sar1TrOutSel,
            sar_tr_out_ctrl::Sar1TrOutSel,
            SarTrOutCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "SAR2 Trigger Out Source Select"]
    #[inline(always)]
    pub fn sar2_tr_out_sel(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x1,
        1,
        0,
        sar_tr_out_ctrl::Sar2TrOutSel,
        sar_tr_out_ctrl::Sar2TrOutSel,
        SarTrOutCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x1,
            1,
            0,
            sar_tr_out_ctrl::Sar2TrOutSel,
            sar_tr_out_ctrl::Sar2TrOutSel,
            SarTrOutCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "SAR3 Trigger Out Source Select"]
    #[inline(always)]
    pub fn sar3_tr_out_sel(
        self,
    ) -> crate::common::RegisterField<
        3,
        0x1,
        1,
        0,
        sar_tr_out_ctrl::Sar3TrOutSel,
        sar_tr_out_ctrl::Sar3TrOutSel,
        SarTrOutCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            3,
            0x1,
            1,
            0,
            sar_tr_out_ctrl::Sar3TrOutSel,
            sar_tr_out_ctrl::Sar3TrOutSel,
            SarTrOutCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SarTrOutCtrl {
    #[inline(always)]
    fn default() -> SarTrOutCtrl {
        <crate::RegValueT<SarTrOutCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod sar_tr_out_ctrl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Sar0TrOutSel_SPEC;
    pub type Sar0TrOutSel = crate::EnumBitfieldStruct<u8, Sar0TrOutSel_SPEC>;
    impl Sar0TrOutSel {
        #[doc = "sar output trigger is set by SAR.SAMPLE_CTRL.EOS_DSI_OUT_EN condition"]
        pub const LEGACY: Self = Self::new(0);

        #[doc = "sar output trigger is set by FIFO.CTRL.FIFO_LEVEL condition"]
        pub const BUFFER_TRIGGER_LEVEL: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Sar1TrOutSel_SPEC;
    pub type Sar1TrOutSel = crate::EnumBitfieldStruct<u8, Sar1TrOutSel_SPEC>;
    impl Sar1TrOutSel {
        #[doc = "sar output trigger is set by SAR.SAMPLE_CTRL.EOS_DSI_OUT_EN condition"]
        pub const LEGACY: Self = Self::new(0);

        #[doc = "sar output trigger is set by FIFO.CTRL.FIFO_LEVEL condition"]
        pub const BUFFER_TRIGGER_LEVEL: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Sar2TrOutSel_SPEC;
    pub type Sar2TrOutSel = crate::EnumBitfieldStruct<u8, Sar2TrOutSel_SPEC>;
    impl Sar2TrOutSel {
        #[doc = "sar output trigger is set by SAR.SAMPLE_CTRL.EOS_DSI_OUT_EN condition"]
        pub const LEGACY: Self = Self::new(0);

        #[doc = "sar output trigger is set by FIFO.CTRL.FIFO_LEVEL condition"]
        pub const BUFFER_TRIGGER_LEVEL: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Sar3TrOutSel_SPEC;
    pub type Sar3TrOutSel = crate::EnumBitfieldStruct<u8, Sar3TrOutSel_SPEC>;
    impl Sar3TrOutSel {
        #[doc = "sar output trigger is set by SAR.SAMPLE_CTRL.EOS_DSI_OUT_EN condition"]
        pub const LEGACY: Self = Self::new(0);

        #[doc = "sar output trigger is set by FIFO.CTRL.FIFO_LEVEL condition"]
        pub const BUFFER_TRIGGER_LEVEL: Self = Self::new(1);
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
    #[doc = "N/A"]
    #[inline(always)]
    pub fn vref_abs_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, VrefTrim0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,VrefTrim0_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "N/A"]
    #[inline(always)]
    pub fn vref_tempco_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, VrefTrim1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,VrefTrim1_SPEC,crate::common::RW>::from_register(self,0)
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
    pub fn vref_curv_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, VrefTrim2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,VrefTrim2_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Obsolete"]
    #[inline(always)]
    pub fn vref_atten_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, VrefTrim3_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,VrefTrim3_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "VREF Trim bits"]
pub type IztatTrim0 = crate::RegValueT<IztatTrim0_SPEC>;

impl IztatTrim0 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn iztat_abs_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, IztatTrim0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,IztatTrim0_SPEC,crate::common::RW>::from_register(self,0)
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
pub struct IztatTrim1_SPEC;
impl crate::sealed::RegSpec for IztatTrim1_SPEC {
    type DataType = u32;
}

#[doc = "IZTAT Trim bits"]
pub type IztatTrim1 = crate::RegValueT<IztatTrim1_SPEC>;

impl IztatTrim1 {
    #[doc = "IZTAT temperature correction trim (RMB)\n0x00 : No IZTAT temperature correction\n0xFF : Maximum IZTAT temperature correction\n\nAs this is a Risk Mitigation Register, it should be loaded with 0x08."]
    #[inline(always)]
    pub fn iztat_tc_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, IztatTrim1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,IztatTrim1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IztatTrim1 {
    #[inline(always)]
    fn default() -> IztatTrim1 {
        <crate::RegValueT<IztatTrim1_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "IPTAT trim\n0x0 : Minimum IPTAT current (~150nA at room)\n0xF : Maximum IPTAT current (~350nA at room)"]
    #[inline(always)]
    pub fn iptat_core_trim(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, IptatTrim0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,IptatTrim0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "CTMB PTAT Current Trim\n0x0 : Minimum CTMB IPTAT Current (~875nA)\n0xF : Maximum CTMB IPTAT Current (~1.1uA)"]
    #[inline(always)]
    pub fn iptat_ctbm_trim(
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
pub struct IctatTrim0_SPEC;
impl crate::sealed::RegSpec for IctatTrim0_SPEC {
    type DataType = u32;
}

#[doc = "ICTAT Trim bits"]
pub type IctatTrim0 = crate::RegValueT<IctatTrim0_SPEC>;

impl IctatTrim0 {
    #[doc = "ICTAT trim\n0x00 : Minimum ICTAT current (~150nA at room)\n0x0F : Maximum ICTAT current (~350nA at room)"]
    #[inline(always)]
    pub fn ictat_trim(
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

#[doc = "Programmable Analog Subsystem"]
#[non_exhaustive]
pub struct _Timer;

#[doc = "Programmable Analog Subsystem"]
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
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<timer::Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<timer::Config_SPEC, crate::common::RW>::from_ptr(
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
        #[doc = "0=disabled, 1=enabled\n\nUpon enable, the timer will immediately generate a trigger pulse (lasting for one clock cycle of the selected CONFIG.CLOCK_SEL) and will generate subsequent trigger pulses (again lasting one clock cycle) whenever the timer reaches terminal count. If PERIOD.PER_VAL is set to 0, the timer trigger output will remain high as long as the timer is enabled."]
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
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "Timer trigger configuration register"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "Select Clock source of the Timer"]
        #[inline(always)]
        pub fn clock_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            config::ClockSel,
            config::ClockSel,
            Config_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                config::ClockSel,
                config::ClockSel,
                Config_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Config {
        #[inline(always)]
        fn default() -> Config {
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod config {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct ClockSel_SPEC;
        pub type ClockSel = crate::EnumBitfieldStruct<u8, ClockSel_SPEC>;
        impl ClockSel {
            #[doc = "Timer clocked from CLK_PERI"]
            pub const CLK_PERI: Self = Self::new(0);

            #[doc = "Timer clocked from CLK_DPSLP"]
            pub const CLK_DPSLP: Self = Self::new(1);

            #[doc = "Timer clocked from CLK_LF"]
            pub const CLK_LF: Self = Self::new(2);

            #[doc = "N/A"]
            pub const TBD: Self = Self::new(3);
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
        #[doc = "Actual timer period is PER_VAL+1 (1 to 65536).\n\nOnly non-zero PER_VAL are supported.  (i.e. PER_VAL=0 is considered invalid)."]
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

#[doc = "LPOSC configuration"]
#[non_exhaustive]
pub struct _Lposc;

#[doc = "LPOSC configuration"]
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

    #[doc = "Low Power Oscillator control"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<lposc::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lposc::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Low Power Oscillator configuration register"]
    #[inline(always)]
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<lposc::Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lposc::Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Retention, Hidden"]
    #[inline(always)]
    pub const fn adft(&self) -> &'static crate::common::Reg<lposc::Adft_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lposc::Adft_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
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
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Low Power Oscillator control"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "Master enable for LPOSC oscillator.  This bit must be high at all times for all functions to work properly.  Hardware will automatically disable the LPOSC during System Deep Sleep (unless DEEPSLEEP_MODE is set)"]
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
            <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(2147483648)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "Low Power Oscillator configuration register"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "LPOSC functionality while in System Deep Sleep"]
        #[inline(always)]
        pub fn deepsleep_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1,
            1,
            0,
            config::DeepsleepMode,
            config::DeepsleepMode,
            Config_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1,
                1,
                0,
                config::DeepsleepMode,
                config::DeepsleepMode,
                Config_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Config {
        #[inline(always)]
        fn default() -> Config {
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod config {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DeepsleepMode_SPEC;
        pub type DeepsleepMode = crate::EnumBitfieldStruct<u8, DeepsleepMode_SPEC>;
        impl DeepsleepMode {
            #[doc = "LPOSC enabled by TIMER trigger"]
            pub const DUTYCYCLED: Self = Self::new(0);

            #[doc = "LPOSC always on in deepsleep"]
            pub const ALWAYS_ON: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adft_SPEC;
    impl crate::sealed::RegSpec for Adft_SPEC {
        type DataType = u32;
    }

    #[doc = "Retention, Hidden"]
    pub type Adft = crate::RegValueT<Adft_SPEC>;

    impl Adft {
        #[doc = "ADFT selection for LPOSC.\n0: DFT disabled\n1: Measure Vdo; expect ~0.8V\n2: Measure Ibias_ptat; expect ~250nA\n3: Measure Ibias_ctat; expect ~550nA"]
        #[inline(always)]
        pub fn adft_sel(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Adft_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Adft_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Adft {
        #[inline(always)]
        fn default() -> Adft {
            <crate::RegValueT<Adft_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "FIFO configuration"]
#[non_exhaustive]
pub struct _Fifo;

#[doc = "FIFO configuration"]
pub type Fifo = &'static _Fifo;

unsafe impl ::core::marker::Sync for _Fifo {}
impl _Fifo {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "FIFO control register"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<fifo::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "FIFO configuration register"]
    #[inline(always)]
    pub const fn config(
        &self,
    ) -> &'static crate::common::Reg<fifo::Config_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::Config_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "FIFO clear register"]
    #[inline(always)]
    pub const fn clear(&self) -> &'static crate::common::Reg<fifo::Clear_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::Clear_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "FIFO level register"]
    #[inline(always)]
    pub const fn level(&self) -> &'static crate::common::Reg<fifo::Level_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::Level_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "FIFO used register"]
    #[inline(always)]
    pub const fn used(&self) -> &'static crate::common::Reg<fifo::Used_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fifo::Used_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "FIFO status register"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<fifo::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fifo::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "FIFO read data register"]
    #[inline(always)]
    pub const fn rd_data(
        &self,
    ) -> &'static crate::common::Reg<fifo::RdData_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fifo::RdData_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Interrupt register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<fifo::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Interrupt set register"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<fifo::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Interrupt mask register"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<fifo::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fifo::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Interrupt masked register"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<fifo::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fifo::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }
}

unsafe impl AsPtr for _Fifo {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod fifo {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO control register"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "Enable for SAR FIFO functionality.  If CONFIG.CHAIN_TO_NXT is set, the ENABLED bit of the NEXT FIFO is set when FIFO\\[0\\] is enabled.\n- 0: FIFO disabled\n- 1: FIFO enabled"]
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
    pub struct Config_SPEC;
    impl crate::sealed::RegSpec for Config_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO configuration register"]
    pub type Config = crate::RegValueT<Config_SPEC>;

    impl Config {
        #[doc = "channel number (ID) enable bit\n\n-0: CHAN_ID field in RD_DATA is disabled.  A read from RD_DATA will result in (4\'b0,16\'b RESULT)\n\n-1: CHAN_ID field in RD_DATA is enabled. A read from RD_DATA will result in (4\'b CHAN_ID, 16\'b RESULT)\n\n\nIf CHAIN_EN is enabled, only FIFO\\[0\\].config.chan_id_en should be configured and the other FIFOs in the chain will inherit the FIFO\\[0\\] config."]
        #[inline(always)]
        pub fn chan_id_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Chain FIFO to next FIFO (i.e. chain FIFO0 and FIFO1).\n- 0: FIFO not chained . FIFO operates independently (FIFO depth of 64) and only operates on result data from  its associated SAR.\n- 1: FIFO chained to next FIFO.  FIFO is part of a chain of FIFOs (effectively extending the FIFO depth beyond 64) and only operates on result data from SAR0."]
        #[inline(always)]
        pub fn chain_to_nxt(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable for FIFO read clearing the FIFO level trigger and level interrupt.\n- 0: Disabled, FIFO level trigger and level interrupt generation follows LEVEL.LEVEL.\n- 1: Enabled, after initial FIFO level trigger and level interrupt generation, subsequent FIFO level triggers and level interrupts are blocked until at least FIFO.LEVEL+1 reads have occurred.\n\nIf CHAIN_TO_NXT is enabled, only FIFO\\[0\\].CONFIG. TR_CLR_RD_EN should be configured."]
        #[inline(always)]
        pub fn tr_intr_clr_rd_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Config_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Config_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Config {
        #[inline(always)]
        fn default() -> Config {
            <crate::RegValueT<Config_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clear_SPEC;
    impl crate::sealed::RegSpec for Clear_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO clear register"]
    pub type Clear = crate::RegValueT<Clear_SPEC>;

    impl Clear {
        #[doc = "When firmware writes a 1 here it will trigger and clearing of the FIFO status registers (excluding interrupts), hardware clears this bit."]
        #[inline(always)]
        pub fn clear(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Clear_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Clear_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Clear {
        #[inline(always)]
        fn default() -> Clear {
            <crate::RegValueT<Clear_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Level_SPEC;
    impl crate::sealed::RegSpec for Level_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO level register"]
    pub type Level = crate::RegValueT<Level_SPEC>;

    impl Level {
        #[doc = "FIFO level set.  A trigger (and optional interrupt) event occurs when USED.USED = LEVEL+1.  (Trigger generation is also affect by CONFIG.TR_CLR_RD_EN). \n\nIf CHAIN_TO_NXT is disabled, the Max LEVEL is limited to 63.  \n\nIf CHAIN_TO_NXT is enabled, only FIFO\\[0\\].config.level should be configured and the Max LEVEL is set by the number of FIFOs in the chain."]
        #[inline(always)]
        pub fn level(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Level_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Level_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Level {
        #[inline(always)]
        fn default() -> Level {
            <crate::RegValueT<Level_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Used_SPEC;
    impl crate::sealed::RegSpec for Used_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO used register"]
    pub type Used = crate::RegValueT<Used_SPEC>;

    impl Used {
        #[doc = "Number of used/occupied entries in the FIFO. \n\nIf CONFIG.CHAIN_EN is disabled, the field value is in the range \\[0, 64\\]. When \'0\', the FIFO is empty. When \'64\', the FIFO is full.  \n\nIf CONFIG.CHAIN_EN is enabled, only FIFO\\[0\\].USED.USED should be read to detemine the used status."]
        #[inline(always)]
        pub fn used(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Used_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Used_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Used {
        #[inline(always)]
        fn default() -> Used {
            <crate::RegValueT<Used_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO status register"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "FIFO read pointer: FIFO location from which a data is read.\n\nNote: This functionality is intended for debugging purposes.\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].STATUS.RD_PTR should be read to detemine the read pointer location of the chained FIFO."]
        #[inline(always)]
        pub fn rd_ptr(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "FIFO write pointer: FIFO location at which a new data is written by the hardware.\n\nNote: This functionality is intended for debugging purposes.\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].STATUS.WR_PTR should be read to detemine the write pointer location of the chained FIFO."]
        #[inline(always)]
        pub fn wr_ptr(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RdData_SPEC;
    impl crate::sealed::RegSpec for RdData_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO read data register"]
    pub type RdData = crate::RegValueT<RdData_SPEC>;

    impl RdData {
        #[doc = "SAR result.  Results from all enabled channels are stored in the buffer. \n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].RD_DATA.RESULT should be read."]
        #[inline(always)]
        pub fn result(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, RdData_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,RdData_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Channel number for a given SAR result. Requires CTRL.CHAN_ID_EN to be set. \n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].RD_DATA.CHAN_ID should be read."]
        #[inline(always)]
        pub fn chan_id(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, RdData_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,RdData_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RdData {
        #[inline(always)]
        fn default() -> RdData {
            <crate::RegValueT<RdData_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Intr_SPEC;
    impl crate::sealed::RegSpec for Intr_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt register"]
    pub type Intr = crate::RegValueT<Intr_SPEC>;

    impl Intr {
        #[doc = "HW sets this field to \'1\', when USED.USED >= LEVEL.LEVEL+1\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].INTR.FIFO_LEVEL is updated by hardware. Write with \'1\' to clear bit."]
        #[inline(always)]
        pub fn fifo_level(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "HW sets this field to \'1\', when writing to a full FIFO (FIFO_USED.USED is \'64\').\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].INTR.FIFO_OVERFLOW is updated by hardware. Write with \'1\' to clear bit."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "HW sets this field to \'1\', when reading from an empty FIFO. HW tracks underflow after FIFO is being written to and FIFO_CTRL.ENABLE==1.\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].INTR.FIFO_UNDERFLOW is updated by hardware. Write with \'1\' to clear bit."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Intr {
        #[inline(always)]
        fn default() -> Intr {
            <crate::RegValueT<Intr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrSet_SPEC;
    impl crate::sealed::RegSpec for IntrSet_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt set register"]
    pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

    impl IntrSet {
        #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_level(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrSet {
        #[inline(always)]
        fn default() -> IntrSet {
            <crate::RegValueT<IntrSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrMask_SPEC;
    impl crate::sealed::RegSpec for IntrMask_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt mask register"]
    pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

    impl IntrMask {
        #[doc = "Mask for corresponding field in INTR register.\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].INTR_MASK.FIFO_LEVEL should be set."]
        #[inline(always)]
        pub fn fifo_level(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for corresponding field in INTR register.\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].INTR_MASK.FIFO_OVERFLOW should be set."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for corresponding field in INTR register.\n\nIf CONFIG.CHAIN_TO_NXT is enabled, only FIFO\\[0\\].INTR_MASK.FIFO_UNDERFLOW should be set."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrMask {
        #[inline(always)]
        fn default() -> IntrMask {
            <crate::RegValueT<IntrMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrMasked_SPEC;
    impl crate::sealed::RegSpec for IntrMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt masked register"]
    pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

    impl IntrMasked {
        #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
        #[inline(always)]
        pub fn fifo_level(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrMasked {
        #[inline(always)]
        fn default() -> IntrMasked {
            <crate::RegValueT<IntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "AREF configuration"]
#[non_exhaustive]
pub struct _Arefv2;

#[doc = "AREF configuration"]
pub type Arefv2 = &'static _Arefv2;

unsafe impl ::core::marker::Sync for _Arefv2 {}
impl _Arefv2 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "global AREF control"]
    #[inline(always)]
    pub const fn aref_ctrl(
        &self,
    ) -> &'static crate::common::Reg<arefv2::ArefCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<arefv2::ArefCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }
}

unsafe impl AsPtr for _Arefv2 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod arefv2 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ArefCtrl_SPEC;
    impl crate::sealed::RegSpec for ArefCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "global AREF control"]
    pub type ArefCtrl = crate::RegValueT<ArefCtrl_SPEC>;

    impl ArefCtrl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn aref_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1,
            1,
            0,
            aref_ctrl::ArefMode,
            aref_ctrl::ArefMode,
            ArefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1,
                1,
                0,
                aref_ctrl::ArefMode,
                aref_ctrl::ArefMode,
                ArefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn aref_bias_scale(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, ArefCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn aref_rmb(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, ArefCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CTBm IPTAT current scaler.  This bit must be set in order to operate the CTBm opamps in the lowest power mode.  This bit is chip-wide (controls all CTBm opamps).\n0: 1uA\n1: 100nA"]
        #[inline(always)]
        pub fn ctb_iptat_scale(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, ArefCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Re-direct the CTBm IPTAT output current. This can be used to reduce amplifier bias glitches during power mode transitions.\n0: Opamp<n>.IPTAT = AREF.IPTAT and Opamp<n>.IZTAT= AREF.IZTAT\n1: Opamp<n>.IPTAT = HiZ and Opamp<n>.IZTAT= AREF.IPTAT\n\nNote that in System Deep Sleep, the AREF IZTAT and/or IPTAT currents can be disabled and therefore the corresponding Opamp<n>.IZTAT/IPTAT will be HiZ."]
        #[inline(always)]
        pub fn ctb_iptat_redirect(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, ArefCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn iztat_sel(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x1,
            1,
            0,
            aref_ctrl::IztatSel,
            aref_ctrl::IztatSel,
            ArefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x1,
                1,
                0,
                aref_ctrl::IztatSel,
                aref_ctrl::IztatSel,
                ArefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "CTBm charge pump clock source select. \n0: Use the dedicated pump clock from SRSS (default)\n1: Use one of the CLK_PERI dividers"]
        #[inline(always)]
        pub fn clock_pump_peri_sel(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, ArefCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_sel(
            self,
        ) -> crate::common::RegisterField<
            20,
            0x3,
            1,
            0,
            aref_ctrl::VrefSel,
            aref_ctrl::VrefSel,
            ArefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                20,
                0x3,
                1,
                0,
                aref_ctrl::VrefSel,
                aref_ctrl::VrefSel,
                ArefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "AREF System Deep Sleep Operation Modes (only applies if DEEPSLEEP_ON = 1)"]
        #[inline(always)]
        pub fn deepsleep_mode(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x3,
            1,
            0,
            aref_ctrl::DeepsleepMode,
            aref_ctrl::DeepsleepMode,
            ArefCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x3,
                1,
                0,
                aref_ctrl::DeepsleepMode,
                aref_ctrl::DeepsleepMode,
                ArefCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "- 0: AREF disabled/off during System Deep Sleep power mode\n- 1: AREF remains enabled during System Deep Sleep power mode (if ENABLED=1)"]
        #[inline(always)]
        pub fn deepsleep_on(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, ArefCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "- 0: AREF disabled\n- 1: AREF enabled"]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, ArefCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ArefCtrl {
        #[inline(always)]
        fn default() -> ArefCtrl {
            <crate::RegValueT<ArefCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod aref_ctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct ArefMode_SPEC;
        pub type ArefMode = crate::EnumBitfieldStruct<u8, ArefMode_SPEC>;
        impl ArefMode {
            #[doc = "Nominal noise normal startup mode (meets normal mode settling and noise specifications)"]
            pub const NORMAL: Self = Self::new(0);

            #[doc = "High noise fast startup mode (meets fast mode settling and noise specifications)"]
            pub const FAST_START: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct IztatSel_SPEC;
        pub type IztatSel = crate::EnumBitfieldStruct<u8, IztatSel_SPEC>;
        impl IztatSel {
            #[doc = "Use 250nA IZTAT from SRSS"]
            pub const SRSS: Self = Self::new(0);

            #[doc = "Use locally generated 250nA"]
            pub const LOCAL: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct VrefSel_SPEC;
        pub type VrefSel = crate::EnumBitfieldStruct<u8, VrefSel_SPEC>;
        impl VrefSel {
            #[doc = "Use 0.8V Vref from SRSS"]
            pub const SRSS: Self = Self::new(0);

            #[doc = "Use locally generated Vref"]
            pub const LOCAL: Self = Self::new(1);

            #[doc = "Use externally supplied Vref (aref_ext_vref)"]
            pub const EXTERNAL: Self = Self::new(2);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DeepsleepMode_SPEC;
        pub type DeepsleepMode = crate::EnumBitfieldStruct<u8, DeepsleepMode_SPEC>;
        impl DeepsleepMode {
            #[doc = "All blocks \'OFF\' in DeepSleep"]
            pub const OFF: Self = Self::new(0);

            #[doc = "IPTAT bias generator \'ON\' in DeepSleep (used for fast AREF wakeup only: IPTAT outputs not available)"]
            pub const IPTAT: Self = Self::new(1);

            #[doc = "IPTAT bias generator and outputs \'ON\' in DeepSleep (used for biasing the CTBm with a PTAT current only in deep sleep)\n\n*Note that this mode also requires that the CTB_IPTAT_REDIRECT be set if the CTBm opamp is to operate in DeepSleep"]
            pub const IPTAT_IZTAT: Self = Self::new(2);

            #[doc = "IPTAT, VREF, and IZTAT generators \'ON\' in DeepSleep. This mode provides identical AREF functionality in DeepSleep as in the Active mode."]
            pub const IPTAT_IZTAT_VREF: Self = Self::new(3);
        }
    }
}
