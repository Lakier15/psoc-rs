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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:50 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"S40 Timer/Counter/PWM"]
unsafe impl ::core::marker::Send for super::Tcpwm {}
unsafe impl ::core::marker::Sync for super::Tcpwm {}
impl super::Tcpwm {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "Group of counters"]
    #[inline(always)]
    pub fn grp(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::tcpwm::_Grp, 3, 0x10000> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }

    #[doc = "Glitch filter module for group trigger"]
    #[inline(always)]
    pub const fn tr_all_gf(self) -> crate::tcpwm::TrAllGf {
        unsafe {
            crate::tcpwm::_TrAllGf::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(524288usize))
        }
    }

    #[doc = "Glitch filter module for group trigger"]
    #[inline(always)]
    pub const fn tr_all_sync_bypass(self) -> crate::tcpwm::TrAllSyncBypass {
        unsafe {
            crate::tcpwm::_TrAllSyncBypass::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(589824usize),
            )
        }
    }

    #[doc = "Trigger Sync bypass for group trigger"]
    #[inline(always)]
    pub fn motif_grp(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::tcpwm::_MotifGrp, 3, 0x4000> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xa0000usize))
        }
    }
}

#[doc = "Group of counters"]
#[non_exhaustive]
pub struct _Grp;

#[doc = "Group of counters"]
pub type Grp = &'static _Grp;

unsafe impl ::core::marker::Sync for _Grp {}
impl _Grp {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Timer/Counter/PWM Counter Module"]
    #[inline(always)]
    pub fn cnt(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::tcpwm::grp::_Cnt, 8, 0x100> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _Grp {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod grp {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "Timer/Counter/PWM Counter Module"]
    #[non_exhaustive]
    pub struct _Cnt;

    #[doc = "Timer/Counter/PWM Counter Module"]
    pub type Cnt = &'static _Cnt;

    unsafe impl ::core::marker::Sync for _Cnt {}
    impl _Cnt {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Counter control register"]
        #[inline(always)]
        pub const fn ctrl(&self) -> &'static crate::common::Reg<cnt::Ctrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Ctrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Counter status register"]
        #[inline(always)]
        pub const fn status(
            &self,
        ) -> &'static crate::common::Reg<cnt::Status_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<cnt::Status_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Counter count register"]
        #[inline(always)]
        pub const fn counter(
            &self,
        ) -> &'static crate::common::Reg<cnt::Counter_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Counter_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "Counter compare/capture 0 register"]
        #[inline(always)]
        pub const fn cc0(&self) -> &'static crate::common::Reg<cnt::Cc0_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Cc0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "Counter buffered compare/capture 0 register"]
        #[inline(always)]
        pub const fn cc0_buff(
            &self,
        ) -> &'static crate::common::Reg<cnt::Cc0Buff_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Cc0Buff_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "Counter compare/capture 1 register"]
        #[inline(always)]
        pub const fn cc1(&self) -> &'static crate::common::Reg<cnt::Cc1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Cc1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(24usize),
                )
            }
        }

        #[doc = "Counter buffered compare/capture 1 register"]
        #[inline(always)]
        pub const fn cc1_buff(
            &self,
        ) -> &'static crate::common::Reg<cnt::Cc1Buff_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Cc1Buff_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(28usize),
                )
            }
        }

        #[doc = "Counter period register"]
        #[inline(always)]
        pub const fn period(
            &self,
        ) -> &'static crate::common::Reg<cnt::Period_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Period_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "Counter buffered period register"]
        #[inline(always)]
        pub const fn period_buff(
            &self,
        ) -> &'static crate::common::Reg<cnt::PeriodBuff_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::PeriodBuff_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Counter line selection register"]
        #[inline(always)]
        pub const fn line_sel(
            &self,
        ) -> &'static crate::common::Reg<cnt::LineSel_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::LineSel_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Counter buffered line selection register"]
        #[inline(always)]
        pub const fn line_sel_buff(
            &self,
        ) -> &'static crate::common::Reg<cnt::LineSelBuff_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::LineSelBuff_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(44usize),
                )
            }
        }

        #[doc = "Counter PWM dead time register"]
        #[inline(always)]
        pub const fn dt(&self) -> &'static crate::common::Reg<cnt::Dt_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Dt_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(48usize),
                )
            }
        }

        #[doc = "Counter buffered PWM dead time register"]
        #[inline(always)]
        pub const fn dt_buff(
            &self,
        ) -> &'static crate::common::Reg<cnt::DtBuff_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::DtBuff_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(52usize),
                )
            }
        }

        #[doc = "Counter prescalar register"]
        #[inline(always)]
        pub const fn ps(&self) -> &'static crate::common::Reg<cnt::Ps_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Ps_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(56usize),
                )
            }
        }

        #[doc = "Counter trigger command register"]
        #[inline(always)]
        pub const fn tr_cmd(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrCmd_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrCmd_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
            }
        }

        #[doc = "Counter input trigger selection register 0"]
        #[inline(always)]
        pub const fn tr_in_sel0(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrInSel0_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrInSel0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(68usize),
                )
            }
        }

        #[doc = "Counter input trigger selection register 1"]
        #[inline(always)]
        pub const fn tr_in_sel1(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrInSel1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrInSel1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(72usize),
                )
            }
        }

        #[doc = "Counter input trigger edge selection register"]
        #[inline(always)]
        pub const fn tr_in_edge_sel(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrInEdgeSel_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrInEdgeSel_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(76usize),
                )
            }
        }

        #[doc = "Counter trigger PWM control register"]
        #[inline(always)]
        pub const fn tr_pwm_ctrl(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrPwmCtrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrPwmCtrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(80usize),
                )
            }
        }

        #[doc = "Counter output trigger selection register"]
        #[inline(always)]
        pub const fn tr_out_sel(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrOutSel_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrOutSel_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(84usize),
                )
            }
        }

        #[doc = "Interrupt request register"]
        #[inline(always)]
        pub const fn intr(&self) -> &'static crate::common::Reg<cnt::Intr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Intr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(112usize),
                )
            }
        }

        #[doc = "Interrupt set request register"]
        #[inline(always)]
        pub const fn intr_set(
            &self,
        ) -> &'static crate::common::Reg<cnt::IntrSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::IntrSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(116usize),
                )
            }
        }

        #[doc = "Interrupt mask register"]
        #[inline(always)]
        pub const fn intr_mask(
            &self,
        ) -> &'static crate::common::Reg<cnt::IntrMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::IntrMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(120usize),
                )
            }
        }

        #[doc = "Interrupt masked request register"]
        #[inline(always)]
        pub const fn intr_masked(
            &self,
        ) -> &'static crate::common::Reg<cnt::IntrMasked_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<cnt::IntrMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(124usize),
                )
            }
        }

        #[doc = "LFSR register"]
        #[inline(always)]
        pub const fn lfsr(&self) -> &'static crate::common::Reg<cnt::Lfsr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::Lfsr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(128usize),
                )
            }
        }

        #[doc = "Glitch filter register for one to one trigger"]
        #[inline(always)]
        pub const fn one_gf(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cnt::OneGf_SPEC, crate::common::RW>,
            8,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x84usize))
            }
        }

        #[doc = "Sync bypass register for one to one trigger"]
        #[inline(always)]
        pub const fn tr_one_sync_bypass(
            &self,
        ) -> &'static crate::common::Reg<cnt::TrOneSyncBypass_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::TrOneSyncBypass_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(164usize),
                )
            }
        }

        #[doc = "Counter control register for HRPWM feature"]
        #[inline(always)]
        pub const fn hrpwm_ctrl(
            &self,
        ) -> &'static crate::common::Reg<cnt::HrpwmCtrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cnt::HrpwmCtrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(176usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Cnt {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod cnt {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ctrl_SPEC;
        impl crate::sealed::RegSpec for Ctrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter control register"]
        pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

        impl Ctrl {
            #[doc = "Specifies switching of the CC0 and buffered CC0 values. This field has a function in TIMER, QUAD (QUAD_RANGE0_CMP, QUAD_RANGE1_CMP range modes), SR, PWM, PWM_DT and PWM_PR modes.\nTimer, QUAD, SR modes:\n\'0\': never switch.\n\'1\': switch on a compare match 0 event.\nPWM, PWM_DT, PWM_PR modes:\n\'0: never switch.\n\'1\': switch on a terminal count event with an actively pending switch event."]
            #[inline(always)]
            pub fn auto_reload_cc0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies switching of the CC1 and buffered CC1 values. This field has a function in TIMER, QUAD (QUAD_RANGE0_CMP, QUAD_RANGE1_CMP range modes), SR, PWM, PWM_DT and PWM_PR modes.\nTimer, QUAD, SR modes:\n\'0\': never switch.\n\'1\': switch on a compare match 1 event.\nPWM, PWM_DT, PWM_PR modes:\n\'0: never switch.\n\'1\': switch on a terminal count event with an actively pending switch event."]
            #[inline(always)]
            pub fn auto_reload_cc1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies switching of the PERIOD and buffered PERIOD values. This field has a function in PWM and PWM_DT modes.\n\'0\': never switch.\n\'1\': switch on a terminal count event with and actively pending switch event.\n\nIn QUAD mode, QUAD_RANGE0_CMP range mode this field is used to select the index / wrap-around capture function.\n\'0\': Captures on index (reload) event. The counter value is copied to the PERIOD register on an index (reload) event.\n\'1\': Captures when COUNTER equals 0 or 0xffff. The counter value is copied to the PERIOD register when COUNTER equals 0 or 0xffff."]
            #[inline(always)]
            pub fn auto_reload_period(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies switching of the LINE_SEL and LINE_BUFF_SEL values. This field has a function in PWM and PWM_PR modes.\n\'0\': never switch.\n\'1\': switch on a terminal count event with and actively pending switch event."]
            #[inline(always)]
            pub fn auto_reload_line_sel(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables / disables the compare match 0 event generation (COUNTER equals CC0 register) when counting up (STATUS.DOWN = 0) in CNT_UPDN1/2 mode.\n\'0\': compare match 0 event generation disabled when counting up\n\'1\': compare match 0 event generation enabled when counting up\n\nThis field has a function in PWM and PWM_DT modes only."]
            #[inline(always)]
            pub fn cc0_match_up_en(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables / disables the compare match 0 event generation (COUNTER equals CC0 register) when counting down (STATUS.DOWN = 1) in CNT_UPDN1/2 mode.\n\'0\': compare match 0 event generation disabled when counting down\n\'1\': compare match 0 event generation enabled when counting down\n\nThis field has a function in PWM and PWM_DT modes only."]
            #[inline(always)]
            pub fn cc0_match_down_en(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables / disables the compare match 1 event generation (COUNTER equals CC0 register) when counting up (STATUS.DOWN = 0) in CNT_UPDN1/2 mode.\n\'0\': compare match 1 event generation disabled when counting up\n\'1\': compare match 1 event generation enabled when counting up\n\nThis field has a function in PWM and PWM_DT modes only."]
            #[inline(always)]
            pub fn cc1_match_up_en(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enables / disables the compare match 1 event generation (COUNTER equals CC0 register) when counting down (STATUS.DOWN = 1) in CNT_UPDN1/2 mode.\n\'0\': compare match 1 event generation disabled when counting down\n\'1\': compare match 1 event generation enabled when counting down\n\nThis field has a function in PWM and PWM_DT modes only."]
            #[inline(always)]
            pub fn cc1_match_down_en(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies whether the kill event immediately deactivates the \'line_out\' and \'line_compl_out\' signals or with the next module clock (\'active count\' pre-scaled \'clk_counter\').\n\'0\': synchronous kill activation. Deactivates the \'line_out\' and \'line_compl_out\' signals with the next module clock (\'active count\' pre-scaled \'clk_counter\').\n\'1\': immediate kill activation. Immediately deactivates the \'dt_line_out\' and \'dt_line_compl_out\' signals.\n\nThis field has a function in PWM, PWM_DT and PWM_PR modes only."]
            #[inline(always)]
            pub fn pwm_imm_kill(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies whether the counter stops on a kill events:\n\'0\': kill event does NOT stop counter.\n\'1\': kill event stops counter.\n\nThis field has a function in PWM, PWM_DT and PWM_PR modes only."]
            #[inline(always)]
            pub fn pwm_stop_on_kill(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies asynchronous/synchronous kill behavior:\n\'1\': synchronous kill mode: the kill event disables the \'line_out\' and \'line_compl_out\' signals immediately. \'Line_out\' and \'Line_compl_out\' will be enable at the next terminal count event (synchronous kill) after kill event is inactive. In synchronous kill mode, STOP_EDGE should  be RISING_EDGE.\n\'0\': asynchronous kill mode: the kill event only disables the \'dt_line_out\' and \'dt_line_compl_out\' signals when present. In asynchronous kill mode, STOP_EDGE should be NO_EDGE_DET.\n\nThis field has a function in PWM and PWM_DT modes only. This field is only used when PWM_STOP_ON_KILL is \'0\'."]
            #[inline(always)]
            pub fn pwm_sync_kill(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies whether swapping mechanism between CC0 and buffered CC0, CC1 and buffered CC1, PERIOD and buffered PERIOD, DT and buffered DT are disabled\n\'0\': swap is disable\n\'1\': swap is enable"]
            #[inline(always)]
            pub fn swap_enable(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies the behavior of the PWM outputs \'line_out\' and \'line_compl_out\' while the TCPWM counter is disabled (CTRL.ENABLED=\'0\') or stopped.\n\nNote: The output signal of this selection can be further modified by the immediate kill logic and line_out polarity settings (CTRL.QUAL_ENCODING_MODE)."]
            #[inline(always)]
            pub fn pwm_disable_mode(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3,
                1,
                0,
                ctrl::PwmDisableMode,
                ctrl::PwmDisableMode,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3,
                    1,
                    0,
                    ctrl::PwmDisableMode,
                    ctrl::PwmDisableMode,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies TC synchronour DT kill behavior:\n\'1\': TC synchronous DT kill mode: the kill event disables the \'line_out\' and \'line_compl_out\' signals at the next terminal count event and till the next terminal count event (synchronous 3 kill). If dead time is enabled, output get disables after the tc event + dead time. \'Line_out\' and \'line_comp_out\' get enable at next tc event after input input is inactive\nIn synchronous kill mode, STOP_EDGE should  be RISING_EDGE.\n\n\'0\': TC synchronous DT kill mode: Disable\n\nThis field has a function in PWM_DT modes only. This field is only used when PWM_STOP_ON_KILL is \'0\'."]
            #[inline(always)]
            pub fn pwm_tc_sync_kill_dt(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies synchronous DT kill behavior:\n\'1\': synchronous DT kill mode: the kill event disables the \'line_out\' immediately whereas \'line_compl_out\' signals will be disable after dead time till the next terminal count event (synchronous DT kill). \'Line_out\' and \'line_compl_out\' get enable at next tc event after kill input is inactive.\nIn synchronous DT kill mode, STOP_EDGE should  be RISING_EDGE.\n\n\'0\': synchronous DT kill mode: Disable\n\nThis field has a function in PWM_DT modes only. This field is only used when PWM_STOP_ON_KILL is \'0\'."]
            #[inline(always)]
            pub fn pwm_sync_kill_dt(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Determines counter direction.\n\nIn QUAD mode this field acts as QUAD_RANGE_MODE field selecting between different counter range, reload value and compare / capture behavior."]
            #[inline(always)]
            pub fn up_down_mode(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                ctrl::UpDownMode,
                ctrl::UpDownMode,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    ctrl::UpDownMode,
                    ctrl::UpDownMode,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "When \'0\', counter runs continuous. When \'1\', counter is turned off by hardware when a terminal count event is generated."]
            #[inline(always)]
            pub fn one_shot(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "In QUAD mode this field selects the quadrature encoding mode (X1/X2/X4) or the Up / Down rotary counting mode.\nIn PWM, PWM_DT and PWM_PR modes, these two bits can be used to invert \'line_out\' and \'line_compl_out\'.  Inversion is the last step in generation of \'line_out\' and \'line_compl_out\'; i.e. a disabled output line \'line_out\' has the value QUAD_ENCODING_MODE\\[0\\] and a disabled output line \'line_compl_out\' has the value QUAD_ENCODING_MODE\\[1\\].\nIn TIMER mode, QUAD_ENCODING_MODE\\[1:0\\] is used to enable count up/down based on falling edges, rising edge or level of external capture0 event."]
            #[inline(always)]
            pub fn quad_encoding_mode(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x3,
                1,
                0,
                ctrl::QuadEncodingMode,
                ctrl::QuadEncodingMode,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x3,
                    1,
                    0,
                    ctrl::QuadEncodingMode,
                    ctrl::QuadEncodingMode,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "When \'0\', dithering is disabled"]
            #[inline(always)]
            pub fn ditheren(
                self,
            ) -> crate::common::RegisterField<
                22,
                0x3,
                1,
                0,
                ctrl::Ditheren,
                ctrl::Ditheren,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    22,
                    0x3,
                    1,
                    0,
                    ctrl::Ditheren,
                    ctrl::Ditheren,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Counter mode."]
            #[inline(always)]
            pub fn mode(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x7,
                1,
                0,
                ctrl::Mode,
                ctrl::Mode,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x7,
                    1,
                    0,
                    ctrl::Mode,
                    ctrl::Mode,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "In PWM and  PWM_DT modes, these two bits can be used to invert \'line_out\' and \'line_compl_out\' during kill mode"]
            #[inline(always)]
            pub fn kill_line_polarity(
                self,
            ) -> crate::common::RegisterField<
                27,
                0x3,
                1,
                0,
                ctrl::KillLinePolarity,
                ctrl::KillLinePolarity,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    27,
                    0x3,
                    1,
                    0,
                    ctrl::KillLinePolarity,
                    ctrl::KillLinePolarity,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies the counter behavior in debug mode when suspend is enabled\n\'0\': The counter operation continues in debug mode as given by bit DBG_FREEZE_EN\n\'1\': The counter operation freezes in debug mode  depending on DBG_FREEZE_EN value; when = \'0\', Counter Freeze after roll over (tc event) and enters safe state; when =\'1\', Counter Freeze immediately  and enters safe state and running bit to be made =\'0\'.\n\nSafet state values are defined on line_out and line_compl_out by the corressponding kill_line_out_polarity and kill_line_compl_out_polarity"]
            #[inline(always)]
            pub fn dbg_sus_en(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<29,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies the counter behavior in debug mode.\n\'0\': The counter operation depends on DBG_SUS_EN value, when =\'0\', counter operation continues; when =\'1\', Counter Freeze after roll over (tc event) and enters safe state.\n\'1\': The counter operation freezes in debug mode depending on DBG_SUS_EN value; when=\'0\', Counter Freeze; when =\'1\', Counter Freeze immediately  and enters safe state and running bit to be made =\'0\'.\n\nSafet state values are defined on line_out and line_compl_out by the corressponding kill_line_out_polarity and kill_line_compl_out_polarity"]
            #[inline(always)]
            pub fn dbg_freeze_en(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Counter enable.\n\'0\': counter disabled.\n\'1\': counter enabled.\nCounter static configuration information (e.g. CTRL.MODE, all TR_IN_SEL, TR_IN_EDGE_SEL, TR_PWM_CTRL and TR_OUT_SEL register fields) should only be modified when the counter is disabled. When a counter is disabled, command and status information associated to the counter is cleared by HW, this includes:\n- the associated counter triggers in the CMD register are set to \'0\'.\n- the counter\'s interrupt cause fields in counter\'s INTR register.\n- the counter\'s status fields in counter\'s STATUS register..\n- the counter\'s trigger outputs (\'tr_out0\' and tr_out1\').\n- the counter\'s line outputs (\'line_out\' and \'line_compl_out\')."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ctrl {
            #[inline(always)]
            fn default() -> Ctrl {
                <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(240)
            }
        }
        pub mod ctrl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct PwmDisableMode_SPEC;
            pub type PwmDisableMode = crate::EnumBitfieldStruct<u8, PwmDisableMode_SPEC>;
            impl PwmDisableMode {
                #[doc = "The behavior is the same is in previous mxtcpwm (version 1).\n\nWhen the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are NOT driven by the TCPWM. Instead the port default level configuration applies, e.g. \'Z\' (high impedance).\nNote: This is realized by driving the TCPWM output \'line_out_en\' to 0.\n\nWhen the counter is stopped upon a stop event the PWM outputs are deactivated (to the polarity defined by CTRL.KILL_LINE_POLARITY)."]
                pub const Z: Self = Self::new(0);

                #[doc = "When the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are driven by the TCPWM.\nWhen the counter is disabled or stopped upon a stop event the PWM outputs are retained (keep their previous levels).\nWhile the counter is disabled or stopped the PWM outputs can be changed via LINE_SEL (when parameter GRP_SMC_PRESENT = 1)."]
                pub const RETAIN: Self = Self::new(1);

                #[doc = "When the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are driven by the TCPWM.\nWhen the counter is disabled or stopped upon a stop event the PWM output \'line_out\' is driven as a fixed \'0\' and the PWM output \'line_compl_out\' is driven as a fixed \'1\'."]
                pub const L: Self = Self::new(2);

                #[doc = "When the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are driven by the TCPWM.\nWhen the counter is disabled or stopped upon a stop event the PWM output \'line_out\' is driven as a fixed \'1\' and the PWM output \'line_compl_out\' is driven as a fixed \'0\'."]
                pub const H: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct UpDownMode_SPEC;
            pub type UpDownMode = crate::EnumBitfieldStruct<u8, UpDownMode_SPEC>;
            impl UpDownMode {
                #[doc = "Count up (to PERIOD). An overflow event is generated when the counter changes from a state in which COUNTER equals PERIOD. A terminal count event is generated when the counter changes from a state in which COUNTER equals PERIOD."]
                pub const COUNT_UP: Self = Self::new(0);

                #[doc = "Count down (to \'0\'). An underflow event is generated when  the counter changes from a state in which COUNTER equals \'0\'. A terminal count event is generated when the counter changes from a state in which COUNTER equals \'0\'."]
                pub const COUNT_DOWN: Self = Self::new(1);

                #[doc = "Count up (to PERIOD), then count down (to \'0\'). An overflow event is generated when the counter changes from a state in which COUNTER equals PERIOD. An underflow event is generated when the counter changes from a state in which COUNTER equals \'0\'. A terminal count event is generated when the counter changes from a state in which COUNTER equals \'0\'."]
                pub const COUNT_UPDN_1: Self = Self::new(2);

                #[doc = "Count up (to PERIOD), then count down (to \'0\'). An overflow event is generated when the counter changes from a state in which COUNTER equals PERIOD. An underflow event is generated when the counter changes from a state in which COUNTER equals \'0\'. A terminal count event is generated when the counter changes from a state in which COUNTER equals \'0\' AND when the counter changes from a state in which COUNTER equals PERIOD (this counter direction can be used for PWM functionality with asymmetrical updates)."]
                pub const COUNT_UPDN_2: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct QuadEncodingMode_SPEC;
            pub type QuadEncodingMode = crate::EnumBitfieldStruct<u8, QuadEncodingMode_SPEC>;
            impl QuadEncodingMode {
                #[doc = "X1 encoding (QUAD mode)\nThis encoding is identical with an up / down counting functionality of the following way: Rising edges of input phiA increment or decrement the counter depending on the state of input phiB (direction input)."]
                pub const X_1: Self = Self::new(0);

                #[doc = "X2 encoding (QUAD mode)"]
                pub const X_2: Self = Self::new(1);

                #[doc = "X4 encoding (QUAD mode)"]
                pub const X_4: Self = Self::new(2);

                #[doc = "Up / Down rotary counting mode. Input phiA increments the counter, input phiB decrements the counter. The trigger edge detection settings apply."]
                pub const UP_DOWN: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ditheren_SPEC;
            pub type Ditheren = crate::EnumBitfieldStruct<u8, Ditheren_SPEC>;
            impl Ditheren {
                #[doc = "Period dithering is enabled"]
                pub const PERIOD_DITHEN: Self = Self::new(1);

                #[doc = "Duty dithering is enabled"]
                pub const DUTY_DITHEN: Self = Self::new(2);

                #[doc = "Period and Duty dithering is enabled"]
                pub const PER_DUTY_DITHEN: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Mode_SPEC;
            pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
            impl Mode {
                #[doc = "Timer mode"]
                pub const TIMER: Self = Self::new(0);

                #[doc = "N/A"]
                pub const RSVD_1: Self = Self::new(1);

                #[doc = "Capture mode"]
                pub const CAPTURE: Self = Self::new(2);

                #[doc = "Quadrature mode\n\nDifferent encoding modes can be selected by QUAD_ENCODING_MODE including up/down count functionality.\nDifferent counter range, reload value and capture behavior can be selected by QUAD_RANGE_MODE (overloaded field UP_DOWN_MODE)."]
                pub const QUAD: Self = Self::new(3);

                #[doc = "Pulse width modulation (PWM) mode. HRPWM feature is supported in this mode through HRPWM_CTRL register."]
                pub const PWM: Self = Self::new(4);

                #[doc = "PWM with deadtime insertion mode. HRPWM feature is supported in this mode through HRPWM_CTRL register."]
                pub const PWM_DT: Self = Self::new(5);

                #[doc = "Pseudo random pulse width modulation"]
                pub const PWM_PR: Self = Self::new(6);

                #[doc = "Shift register mode."]
                pub const SR: Self = Self::new(7);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct KillLinePolarity_SPEC;
            pub type KillLinePolarity = crate::EnumBitfieldStruct<u8, KillLinePolarity_SPEC>;
            impl KillLinePolarity {
                #[doc = "When bit 0 is \'1\', inverts the suppressed \'line_out\' during KILL (PWM/PWM_DT/PWM_DISABLE modes).\nIn the debug mode the safe state of the line_out is defined by this bit value.\n 1 - line_out will be high\n 0 - line_out will be low"]
                pub const KILL_LINE_OUT_POLARITY: Self = Self::new(1);

                #[doc = "When bit 1 is \'1\', inverts the suppressed \'line_comp_out\' during KILL (PWM/PWM_DT/PWM_DISABLE modes).\nIn the debug mode the safe state of the line_compl_out is defined by this bit value.\n 1 - line_compl_out will be high\n 0 - line_compl_out will be low"]
                pub const KILL_LINE_COMPL_OUT_POLARITY: Self = Self::new(2);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Status_SPEC;
        impl crate::sealed::RegSpec for Status_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter status register"]
        pub type Status = crate::RegValueT<Status_SPEC>;

        impl Status {
            #[doc = "When \'0\', counter is counting up. When \'1\', counter is counting down. In QUAD mode, this field indicates the direction of the latest counter change: \'0\' when last incremented and \'1\' when last decremented."]
            #[inline(always)]
            pub fn down(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When \'0\', CPU did not miss reading capture0 event information\nWhen \'1\', CPU miss reading past capture0 event information"]
            #[inline(always)]
            pub fn cc0_read_miss(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When \'0\', CPU did not miss reading capture1 event information\nWhen \'1\', CPU miss reading past capture1 event information"]
            #[inline(always)]
            pub fn cc1_read_miss(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When \'0\', There is no kill event in pwm, pwm_dt ,pwm_pr ,sr operation\nWhen \'1\', There is kill event currently active in  pwm, pwm_dt ,pwm_pr ,sr operation"]
            #[inline(always)]
            pub fn kill_status(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the selected capture 0 trigger."]
            #[inline(always)]
            pub fn tr_capture0(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the selected count trigger."]
            #[inline(always)]
            pub fn tr_count(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the selected reload trigger."]
            #[inline(always)]
            pub fn tr_reload(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the selected stop trigger."]
            #[inline(always)]
            pub fn tr_stop(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the selected start trigger."]
            #[inline(always)]
            pub fn tr_start(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the selected capture 1 trigger."]
            #[inline(always)]
            pub fn tr_capture1(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the PWM line output signal."]
            #[inline(always)]
            pub fn line_out(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Indicates the actual level of the complementary PWM line output signal."]
            #[inline(always)]
            pub fn line_compl_out(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "When \'0\', the counter is NOT running. When \'1\', the counter is running.\n\nThis field is used to indicate that the counter is running after a start/reload event and that the counter is stopped after a stop event.\nWhen a running counter operation is paused in debug state (see CTRL.DBG_PAUSE) then the RUNNING bit is still \'1\'."]
            #[inline(always)]
            pub fn running(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Generic 8-bit counter field. In PWM_DT mode, this counter is used for dead time insertion (8bit dead time counter or low byte of 16-bit dead time counter)."]
            #[inline(always)]
            pub fn dt_cnt_l(
                self,
            ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "High byte of 16-bit dead time counter. In PWM_DT mode, this counter is used for dead time insertion.\nIn all other modes, this field has no effect.\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8bit wide and the only the field DT_CNT_L is used as dead time counter."]
            #[inline(always)]
            pub fn dt_cnt_h(
                self,
            ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<24,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Status {
            #[inline(always)]
            fn default() -> Status {
                <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(32)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Counter_SPEC;
        impl crate::sealed::RegSpec for Counter_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter count register"]
        pub type Counter = crate::RegValueT<Counter_SPEC>;

        impl Counter {
            #[doc = "16-bit / 32-bit counter value. It is advised to not write to this field when the counter is running."]
            #[inline(always)]
            pub fn counter(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Counter_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Counter_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Counter {
            #[inline(always)]
            fn default() -> Counter {
                <crate::RegValueT<Counter_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Cc0_SPEC;
        impl crate::sealed::RegSpec for Cc0_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter compare/capture 0 register"]
        pub type Cc0 = crate::RegValueT<Cc0_SPEC>;

        impl Cc0 {
            #[doc = "In CAPTURE mode, captures the counter value. In other modes, compared to counter value.  In compare mode 6 LSBs  is used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn cc(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cc0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Cc0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Cc0 {
            #[inline(always)]
            fn default() -> Cc0 {
                <crate::RegValueT<Cc0_SPEC> as RegisterValue<_>>::new(4294967295)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Cc0Buff_SPEC;
        impl crate::sealed::RegSpec for Cc0Buff_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter buffered compare/capture 0 register"]
        pub type Cc0Buff = crate::RegValueT<Cc0Buff_SPEC>;

        impl Cc0Buff {
            #[doc = "Additional buffer for counter CC register. In compare mode 6 LSBs  is used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn cc(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cc0Buff_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Cc0Buff_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Cc0Buff {
            #[inline(always)]
            fn default() -> Cc0Buff {
                <crate::RegValueT<Cc0Buff_SPEC> as RegisterValue<_>>::new(4294967295)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Cc1_SPEC;
        impl crate::sealed::RegSpec for Cc1_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter compare/capture 1 register"]
        pub type Cc1 = crate::RegValueT<Cc1_SPEC>;

        impl Cc1 {
            #[doc = "In CAPTURE mode, captures the counter value. In other modes, compared to counter value.  In compare mode 6 LSBs  is used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn cc(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cc1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Cc1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Cc1 {
            #[inline(always)]
            fn default() -> Cc1 {
                <crate::RegValueT<Cc1_SPEC> as RegisterValue<_>>::new(4294967295)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Cc1Buff_SPEC;
        impl crate::sealed::RegSpec for Cc1Buff_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter buffered compare/capture 1 register"]
        pub type Cc1Buff = crate::RegValueT<Cc1Buff_SPEC>;

        impl Cc1Buff {
            #[doc = "Additional buffer for counter CC1 register.  In compare mode 6 LSBs  is used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn cc(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cc1Buff_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Cc1Buff_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Cc1Buff {
            #[inline(always)]
            fn default() -> Cc1Buff {
                <crate::RegValueT<Cc1Buff_SPEC> as RegisterValue<_>>::new(4294967295)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Period_SPEC;
        impl crate::sealed::RegSpec for Period_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter period register"]
        pub type Period = crate::RegValueT<Period_SPEC>;

        impl Period {
            #[doc = "Period value: upper value of the counter. When the counter should count for n cycles, this field should be set to n-1.  In PWM and PWM_DT mode 6 LSBs given by are used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn period(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Period_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Period_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Period {
            #[inline(always)]
            fn default() -> Period {
                <crate::RegValueT<Period_SPEC> as RegisterValue<_>>::new(4294967295)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PeriodBuff_SPEC;
        impl crate::sealed::RegSpec for PeriodBuff_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter buffered period register"]
        pub type PeriodBuff = crate::RegValueT<PeriodBuff_SPEC>;

        impl PeriodBuff {
            #[doc = "Additional buffer for counter PERIOD register.\n\nIn PWM_PR mode PEROD_BUFF defines the LFSR polynomial. Each bit represents a tap of the shift register which can be feed back to the MSB via an XOR tree.\nExamples for GRP_CNT_WIDTH = 16:\n- Maximum length 16bit LFSR\n  - polynomial x^16 + x^14 + x^13 + x^11 + 1\n  - taps 0,2,3,5 -> PERIOD = 0x002d\n  - period is 2^16-1 = 65535 cycles\n- Maximum length 8bit LFSR:\n  - polynomial x^8 + x^6 + x^5 + x^4 + 1\n  - taps 8,10,11,12 (realized in 8 MSBs of 16bit LFSR)\n  - period is 2^8-1 = 255 cycles\n\nIn SR mode PERIOD_BUFF defines which tap of the shift register generates the PWM output signals. For a delay of n cycles (from capture event to PWM output) the bit CNT_WIDTH-n should be set to \'1\'. For a shift register function only one tap should be use, i.e. a one-hot value must be written to PERIOD_BUFF. If multiple bits in PERIOD_BUFF are set then the taps are XOR combined.  In PWM and PWM_DT mode 6 LSBs given by are used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn period(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                PeriodBuff_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    PeriodBuff_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for PeriodBuff {
            #[inline(always)]
            fn default() -> PeriodBuff {
                <crate::RegValueT<PeriodBuff_SPEC> as RegisterValue<_>>::new(4294967295)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LineSel_SPEC;
        impl crate::sealed::RegSpec for LineSel_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter line selection register"]
        pub type LineSel = crate::RegValueT<LineSel_SPEC>;

        impl LineSel {
            #[doc = "Selects the source for the output signal \'line_out\'. Default setting is the PWM signal \'line\'. Other settings are useful for Stepper Motor Control.\nThis field has a function in PWM, PWM_PR, and PWM_DT modes only.\n\nNote: The output signal of this selection can be further modified by the stop / kill logic and line_out polarity setting (CTRL.KILL_LINE_OUT_POLARITY)."]
            #[inline(always)]
            pub fn out_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                line_sel::OutSel,
                line_sel::OutSel,
                LineSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    line_sel::OutSel,
                    line_sel::OutSel,
                    LineSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Selects the source for the output signal \'line_compl_out\'. Default setting is the inverted PWM signal \'line\'. Other settings are useful for Stepper Motor Control.\nThis field has a function in PWM, PWM_PR and PWM_DT modes only.\n\nNote: The output signal of this selection can be further modified by the stop / kill logic and line_compl_out polarity setting (CTRL.KILL_LINE_COMPL_OUT_POLARITY)."]
            #[inline(always)]
            pub fn compl_out_sel(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x7,
                1,
                0,
                line_sel::ComplOutSel,
                line_sel::ComplOutSel,
                LineSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x7,
                    1,
                    0,
                    line_sel::ComplOutSel,
                    line_sel::ComplOutSel,
                    LineSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LineSel {
            #[inline(always)]
            fn default() -> LineSel {
                <crate::RegValueT<LineSel_SPEC> as RegisterValue<_>>::new(50)
            }
        }
        pub mod line_sel {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct OutSel_SPEC;
            pub type OutSel = crate::EnumBitfieldStruct<u8, OutSel_SPEC>;
            impl OutSel {
                #[doc = "fixed \'0\'"]
                pub const L: Self = Self::new(0);

                #[doc = "fixed \'1\'"]
                pub const H: Self = Self::new(1);

                #[doc = "PWM signal \'line\'"]
                pub const PWM: Self = Self::new(2);

                #[doc = "inverted PWM signal \'line\'"]
                pub const PWM_INV: Self = Self::new(3);

                #[doc = "The output \'line_out\' is not driven by the TCPWM. Instead the port default level configuration applies, e.g. \'Z\' (high impedance).\n\nNote: This is realized by driving the output \'line_out_en\' to 0."]
                pub const Z: Self = Self::new(4);

                #[doc = "The source for PWM signal conditioning comes from MOTIF modulation output control signals. \'line_out\' can be set to \'0\' , \'1\' or PWM."]
                pub const MOTIF: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RSVD_6: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RSVD_7: Self = Self::new(7);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ComplOutSel_SPEC;
            pub type ComplOutSel = crate::EnumBitfieldStruct<u8, ComplOutSel_SPEC>;
            impl ComplOutSel {
                #[doc = "fixed \'0\'"]
                pub const L: Self = Self::new(0);

                #[doc = "fixed \'1\'"]
                pub const H: Self = Self::new(1);

                #[doc = "PWM signal \'line\'"]
                pub const PWM: Self = Self::new(2);

                #[doc = "inverted PWM signal \'line\'"]
                pub const PWM_INV: Self = Self::new(3);

                #[doc = "The output \'line_compl_out\' is not driven by the TCPWM. Instead the port default level configuration applies, e.g. \'Z\' (high impedance).\n\nNote: This is realized by driving the output \'line_compl_out_en\' to 0."]
                pub const Z: Self = Self::new(4);

                #[doc = "The source for PWM signal conditioning comes from MOTIF modulation output control signals. \'line_compl_out\' can be set to \'0\' , \'1\' or PWM."]
                pub const MOTIF: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RSVD_6: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RSVD_7: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LineSelBuff_SPEC;
        impl crate::sealed::RegSpec for LineSelBuff_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter buffered line selection register"]
        pub type LineSelBuff = crate::RegValueT<LineSelBuff_SPEC>;

        impl LineSelBuff {
            #[doc = "Buffer for LINE_SEL.OUT_SEL.\nCan be exchanged with LINE_SEL.LINE_OUT_SEL on a terminal count event with an actively pending switch event.\n\nThis field has a function in PWM, PWM_PR and PWM_DT modes only."]
            #[inline(always)]
            pub fn out_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                u8,
                u8,
                LineSelBuff_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    LineSelBuff_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Buffer for LINE_SEL.COMPL.OUT_SEL.\nCan be exchanged with LINE_SEL.LINE_COMPL_OUT_SEL on a terminal count event with an actively pending switch event.\n\nThis field has a function in PWM, PWM_PR and PWM_DT modes only."]
            #[inline(always)]
            pub fn compl_out_sel(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x7,
                1,
                0,
                u8,
                u8,
                LineSelBuff_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    LineSelBuff_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LineSelBuff {
            #[inline(always)]
            fn default() -> LineSelBuff {
                <crate::RegValueT<LineSelBuff_SPEC> as RegisterValue<_>>::new(50)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Dt_SPEC;
        impl crate::sealed::RegSpec for Dt_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter PWM dead time register"]
        pub type Dt = crate::RegValueT<Dt_SPEC>;

        impl Dt {
            #[doc = "In PWM_DT mode, this field is used to determine the low byte of the dead time before activating the PWM line output signal \'line_out\': amount of dead time cycles in the counter clock domain.\n\nNote: This field determines the low byte of the 16-bit dead time before activating \'line_out\' when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8 bit wide and the same dead time specified by this DT_LINE_OUT_L field is used before activating \'line_out\' and \'line_compl_out\'."]
            #[inline(always)]
            pub fn dt_line_out_l(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dt_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,Dt_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "In PWM_DT mode, this field is used to determine the high byte of the dead time before activating the PWM line output signal \'line_out\': amount of dead time cycles in the counter clock domain.\nIn all other modes, this field  has no effect.   In PWM_DT mode 6 LSBs given by are used  for HRPWM generation when HRPWM is enabled.\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8 bit wide and the same dead time specified by field DT_LINE_OUT_L is used before activating \'line_out\' and \'line_compl_out\'."]
            #[inline(always)]
            pub fn dt_line_out_h(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Dt_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Dt_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "In PWM_DT mode, this field is used to determine the dead time before activating the complementary PWM line output signal \'line_compl_out\': amount of dead time cycles in the counter clock domain.\nIn all other modes, this field  has no effect.   In PWM_DT mode 6 LSBs given by are used  for HRPWM generation when HRPWM is enabled.\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8 bit wide and the same dead time specified by field DT_LINE_OUT_L is used before activating \'line_out\' and \'line_compl_out\'."]
            #[inline(always)]
            pub fn dt_line_compl_out(
                self,
            ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Dt_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Dt_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Dt {
            #[inline(always)]
            fn default() -> Dt {
                <crate::RegValueT<Dt_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DtBuff_SPEC;
        impl crate::sealed::RegSpec for DtBuff_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter buffered PWM dead time register"]
        pub type DtBuff = crate::RegValueT<DtBuff_SPEC>;

        impl DtBuff {
            #[doc = "Buffer for DT.DT_LINE_OUT_L register\nData will shadow transfer to DT.DT_LINE_OUT_L on a terminal count event with an actively pending switch event when CTRL.SWAP_ENABLE is set to 0.\n\nIn PWM_DT mode, the data in this field will be shadow transfer to DT.DT_LINE_OUT_L to determine the low byte of the dead time\n\nNote: This field determines the low byte of the 16-bit dead time buffer when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time buffer is only 8 bit wide."]
            #[inline(always)]
            pub fn dt_line_out_l(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DtBuff_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,DtBuff_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Buffer for DT.DT_LINE_OUT_H register\nData will shadow transfer to DT.DT_LINE_OUT_H on a terminal count event with an actively pending switch event when CTRL.SWAP_ENABLE is set to 0.\n\nIn PWM_DT mode, the data in this field will be shadow transfer to DT.DT_LINE_OUT_H to determine the high byte of the dead time. In PWM_DT mode 6 LSBs given by are used  for HRPWM generation when HRPWM is enabled.\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise, the dead time buffer is only 8 bit wide"]
            #[inline(always)]
            pub fn dt_line_out_h(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, DtBuff_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,DtBuff_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Buffer for DT.DT_LINE_COMPL_OUT register\nData will shadow transfer to DT.DT_LINE_COMPL_OUT on a terminal count event with an actively pending switch when CTRL.SWAP_ENABLE is set to 0.\n\nIn PWM_DT mode, the data in this field will be shadow transfer to DT.DT_LINE_COMPL_OUT\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise, the dead time is only 8 bit wide and the same dead time specified by field DT_LINE_OUT_L is used.   In PWM_DT mode 6 LSBs given by are used  for HRPWM generation when HRPWM is enabled."]
            #[inline(always)]
            pub fn dt_line_compl_out(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                DtBuff_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    DtBuff_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DtBuff {
            #[inline(always)]
            fn default() -> DtBuff {
                <crate::RegValueT<DtBuff_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ps_SPEC;
        impl crate::sealed::RegSpec for Ps_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter prescalar register"]
        pub type Ps = crate::RegValueT<Ps_SPEC>;

        impl Ps {
            #[doc = "Select the pre-scaling of the selected counter clock. If HRPWM is intended to be used for the counter output, this value shall be set to default \'0\' else the HRPWM feature will not work."]
            #[inline(always)]
            pub fn ps_div(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                ps::PsDiv,
                ps::PsDiv,
                Ps_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    ps::PsDiv,
                    ps::PsDiv,
                    Ps_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Ps {
            #[inline(always)]
            fn default() -> Ps {
                <crate::RegValueT<Ps_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod ps {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct PsDiv_SPEC;
            pub type PsDiv = crate::EnumBitfieldStruct<u8, PsDiv_SPEC>;
            impl PsDiv {
                #[doc = "Pre-scaling of the selected counter clock. Divide by 1"]
                pub const DIVBY_1: Self = Self::new(0);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 2"]
                pub const DIVBY_2: Self = Self::new(1);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 4"]
                pub const DIVBY_4: Self = Self::new(2);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 8"]
                pub const DIVBY_8: Self = Self::new(3);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 16"]
                pub const DIVBY_16: Self = Self::new(4);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 32"]
                pub const DIVBY_32: Self = Self::new(5);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 64"]
                pub const DIVBY_64: Self = Self::new(6);

                #[doc = "Pre-scaling of the selected counter clock. Divide by 128"]
                pub const DIVBY_128: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrCmd_SPEC;
        impl crate::sealed::RegSpec for TrCmd_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter trigger command register"]
        pub type TrCmd = crate::RegValueT<TrCmd_SPEC>;

        impl TrCmd {
            #[doc = "SW capture 0 trigger. When written with \'1\', a capture 0 trigger is generated and the HW sets the field to \'0\' when the SW trigger has taken effect. It should be noted that the HW operates on the counter frequency. If the counter is disabled through CTRL.ENABLED, the field is immediately set to \'0\'."]
            #[inline(always)]
            pub fn capture0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, TrCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SW reload trigger. For HW behavior, see COUNTER_CAPTURE0 field."]
            #[inline(always)]
            pub fn reload(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, TrCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SW stop trigger. For HW behavior, see COUNTER_CAPTURE0 field."]
            #[inline(always)]
            pub fn stop(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, TrCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SW start trigger. For HW behavior, see COUNTER_CAPTURE0 field."]
            #[inline(always)]
            pub fn start(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, TrCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SW capture 1 trigger. For HW behavior, see COUNTER_CAPTURE0 field."]
            #[inline(always)]
            pub fn capture1(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, TrCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for TrCmd {
            #[inline(always)]
            fn default() -> TrCmd {
                <crate::RegValueT<TrCmd_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrInSel0_SPEC;
        impl crate::sealed::RegSpec for TrInSel0_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter input trigger selection register 0"]
        pub type TrInSel0 = crate::RegValueT<TrInSel0_SPEC>;

        impl TrInSel0 {
            #[doc = "Selects one of the up to 256 input triggers as a capture0 trigger. Input trigger 0 is always \'0\' and input trigger 1 is always \'1\'. If existing, the one-to-one trigger inputs \'tr_one_cnt_in\' (different to each counter) are selected by setting 2 and above. The settings above are used for the general purpose trigger inputs \'tr_all_cnt_in\' connected to all counters selected.\nIn the PWM, PWM_DT and PWM_PR modes this trigger is used to switch the values if the compare and period registers with their buffer counterparts."]
            #[inline(always)]
            pub fn capture0_sel(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrInSel0_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrInSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Selects one of the 256 input triggers as a count trigger.\nIn QUAD mode, this is the first phase (phi A). Default setting selects input trigger 1, which is always \'1\'.\n\nNote: In the modes: TIMER, CAPTURE, PWM, PWM_DT, and SR, If the counter is externally triggered ( COUNT_SEL > 1), an external trigger will be required for each TR_CMD to execute. For example, a write to TR_CMD.START will not start the counter until the trigger selected by COUNT_SEL asserts. The next trigger will increment the counter since the counter is now running. This goes for all TR_CMD fields."]
            #[inline(always)]
            pub fn count_sel(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TrInSel0_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrInSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Selects one of the 256 input triggers as a reload trigger.\nIn QUAD mode, this is the index or revolution pulse. In these modes, it will update the counter with 0x8000 (counter midpoint) or 0x0000 depending on the QUAD_RANGE_MODE."]
            #[inline(always)]
            pub fn reload_sel(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                TrInSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrInSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Selects one of the 256 input triggers as a stop trigger.\nIn PWM, PWM_DT and PWM_PR modes, this is the kill trigger. In these modes, the kill trigger is used to either temporarily block the PWM outputs (PWM_STOP_ON_KILL is \'0\') or stop the functionality (PWM_STOP_ON_KILL is \'1\'). For the PWM and PWM_DT modes, the blocking of the output signals can be  asynchronous (STOP_EDGE should be NO_EDGE_DET) in which case the blocking is as long as the trigger is \'1\' or synchronous (STOP_EDGE should be RISING_EDGE) in which case it extends till the next terminal count event."]
            #[inline(always)]
            pub fn stop_sel(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                TrInSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrInSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TrInSel0 {
            #[inline(always)]
            fn default() -> TrInSel0 {
                <crate::RegValueT<TrInSel0_SPEC> as RegisterValue<_>>::new(256)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrInSel1_SPEC;
        impl crate::sealed::RegSpec for TrInSel1_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter input trigger selection register 1"]
        pub type TrInSel1 = crate::RegValueT<TrInSel1_SPEC>;

        impl TrInSel1 {
            #[doc = "Selects one of the 256 input triggers as a start trigger. In QUAD mode, this is the second phase (phi B)."]
            #[inline(always)]
            pub fn start_sel(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrInSel1_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrInSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Selects one of the 256 input triggers as a capture 1 trigger."]
            #[inline(always)]
            pub fn capture1_sel(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TrInSel1_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrInSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TrInSel1 {
            #[inline(always)]
            fn default() -> TrInSel1 {
                <crate::RegValueT<TrInSel1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrInEdgeSel_SPEC;
        impl crate::sealed::RegSpec for TrInEdgeSel_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter input trigger edge selection register"]
        pub type TrInEdgeSel = crate::RegValueT<TrInEdgeSel_SPEC>;

        impl TrInEdgeSel {
            #[doc = "A capture 0 event will copy the counter value into the CC0 register."]
            #[inline(always)]
            pub fn capture0_edge(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                tr_in_edge_sel::Capture0Edge,
                tr_in_edge_sel::Capture0Edge,
                TrInEdgeSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    tr_in_edge_sel::Capture0Edge,
                    tr_in_edge_sel::Capture0Edge,
                    TrInEdgeSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "A counter event will increase or decrease the counter by \'1\'."]
            #[inline(always)]
            pub fn count_edge(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3,
                1,
                0,
                tr_in_edge_sel::CountEdge,
                tr_in_edge_sel::CountEdge,
                TrInEdgeSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3,
                    1,
                    0,
                    tr_in_edge_sel::CountEdge,
                    tr_in_edge_sel::CountEdge,
                    TrInEdgeSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "A reload event will initialize the counter. When counting up, the counter is initialized to \'0\'. When counting down, the counter is initialized with PERIOD."]
            #[inline(always)]
            pub fn reload_edge(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                tr_in_edge_sel::ReloadEdge,
                tr_in_edge_sel::ReloadEdge,
                TrInEdgeSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    tr_in_edge_sel::ReloadEdge,
                    tr_in_edge_sel::ReloadEdge,
                    TrInEdgeSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "A stop event, will stop the counter; i.e. it will no longer be running. Stopping will NOT disable the counter."]
            #[inline(always)]
            pub fn stop_edge(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                tr_in_edge_sel::StopEdge,
                tr_in_edge_sel::StopEdge,
                TrInEdgeSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    tr_in_edge_sel::StopEdge,
                    tr_in_edge_sel::StopEdge,
                    TrInEdgeSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "A start event will start the counter; i.e. the counter will become running. Starting does NOT enable the counter. A start event will not initialize the counter whereas the reload event does."]
            #[inline(always)]
            pub fn start_edge(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x3,
                1,
                0,
                tr_in_edge_sel::StartEdge,
                tr_in_edge_sel::StartEdge,
                TrInEdgeSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x3,
                    1,
                    0,
                    tr_in_edge_sel::StartEdge,
                    tr_in_edge_sel::StartEdge,
                    TrInEdgeSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "A capture 1 event will copy the counter value into the CC1 register."]
            #[inline(always)]
            pub fn capture1_edge(
                self,
            ) -> crate::common::RegisterField<
                10,
                0x3,
                1,
                0,
                tr_in_edge_sel::Capture1Edge,
                tr_in_edge_sel::Capture1Edge,
                TrInEdgeSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    10,
                    0x3,
                    1,
                    0,
                    tr_in_edge_sel::Capture1Edge,
                    tr_in_edge_sel::Capture1Edge,
                    TrInEdgeSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TrInEdgeSel {
            #[inline(always)]
            fn default() -> TrInEdgeSel {
                <crate::RegValueT<TrInEdgeSel_SPEC> as RegisterValue<_>>::new(4095)
            }
        }
        pub mod tr_in_edge_sel {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Capture0Edge_SPEC;
            pub type Capture0Edge = crate::EnumBitfieldStruct<u8, Capture0Edge_SPEC>;
            impl Capture0Edge {
                #[doc = "Rising edge. Any rising edge generates an event."]
                pub const RISING_EDGE: Self = Self::new(0);

                #[doc = "Falling edge. Any falling edge generates an event."]
                pub const FALLING_EDGE: Self = Self::new(1);

                #[doc = "Rising AND falling edge. Any odd amount of edges generates an event."]
                pub const ANY_EDGE: Self = Self::new(2);

                #[doc = "No edge detection, use trigger as is."]
                pub const NO_EDGE_DET: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CountEdge_SPEC;
            pub type CountEdge = crate::EnumBitfieldStruct<u8, CountEdge_SPEC>;
            impl CountEdge {
                #[doc = "Rising edge. Any rising edge generates an event."]
                pub const RISING_EDGE: Self = Self::new(0);

                #[doc = "Falling edge. Any falling edge generates an event."]
                pub const FALLING_EDGE: Self = Self::new(1);

                #[doc = "Rising AND falling edge. Any odd amount of edges generates an event."]
                pub const ANY_EDGE: Self = Self::new(2);

                #[doc = "No edge detection, use trigger as is."]
                pub const NO_EDGE_DET: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ReloadEdge_SPEC;
            pub type ReloadEdge = crate::EnumBitfieldStruct<u8, ReloadEdge_SPEC>;
            impl ReloadEdge {
                #[doc = "Rising edge. Any rising edge generates an event."]
                pub const RISING_EDGE: Self = Self::new(0);

                #[doc = "Falling edge. Any falling edge generates an event."]
                pub const FALLING_EDGE: Self = Self::new(1);

                #[doc = "Rising AND falling edge. Any odd amount of edges generates an event."]
                pub const ANY_EDGE: Self = Self::new(2);

                #[doc = "No edge detection, use trigger as is."]
                pub const NO_EDGE_DET: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct StopEdge_SPEC;
            pub type StopEdge = crate::EnumBitfieldStruct<u8, StopEdge_SPEC>;
            impl StopEdge {
                #[doc = "Rising edge. Any rising edge generates an event."]
                pub const RISING_EDGE: Self = Self::new(0);

                #[doc = "Falling edge. Any falling edge generates an event."]
                pub const FALLING_EDGE: Self = Self::new(1);

                #[doc = "Rising AND falling edge. Any odd amount of edges generates an event."]
                pub const ANY_EDGE: Self = Self::new(2);

                #[doc = "No edge detection, use trigger as is."]
                pub const NO_EDGE_DET: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct StartEdge_SPEC;
            pub type StartEdge = crate::EnumBitfieldStruct<u8, StartEdge_SPEC>;
            impl StartEdge {
                #[doc = "Rising edge. Any rising edge generates an event."]
                pub const RISING_EDGE: Self = Self::new(0);

                #[doc = "Falling edge. Any falling edge generates an event."]
                pub const FALLING_EDGE: Self = Self::new(1);

                #[doc = "Rising AND falling edge. Any odd amount of edges generates an event."]
                pub const ANY_EDGE: Self = Self::new(2);

                #[doc = "No edge detection, use trigger as is."]
                pub const NO_EDGE_DET: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Capture1Edge_SPEC;
            pub type Capture1Edge = crate::EnumBitfieldStruct<u8, Capture1Edge_SPEC>;
            impl Capture1Edge {
                #[doc = "Rising edge. Any rising edge generates an event."]
                pub const RISING_EDGE: Self = Self::new(0);

                #[doc = "Falling edge. Any falling edge generates an event."]
                pub const FALLING_EDGE: Self = Self::new(1);

                #[doc = "Rising AND falling edge. Any odd amount of edges generates an event."]
                pub const ANY_EDGE: Self = Self::new(2);

                #[doc = "No edge detection, use trigger as is."]
                pub const NO_EDGE_DET: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrPwmCtrl_SPEC;
        impl crate::sealed::RegSpec for TrPwmCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter trigger PWM control register"]
        pub type TrPwmCtrl = crate::RegValueT<TrPwmCtrl_SPEC>;

        impl TrPwmCtrl {
            #[doc = "Determines the effect of a compare match 0 event (COUNTER equals CC0 register) on the \'line_out\' output signals.  Note that INVERT is especially useful for center aligned pulse width modulation.\nTo generate a duty cycle of 0 percent, the counter CC0 register should be set to \'0\'. For a 100 percent duty cycle, the counter CC0 register should be set to larger than the counter PERIOD register."]
            #[inline(always)]
            pub fn cc0_match_mode(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                tr_pwm_ctrl::Cc0MatchMode,
                tr_pwm_ctrl::Cc0MatchMode,
                TrPwmCtrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    tr_pwm_ctrl::Cc0MatchMode,
                    tr_pwm_ctrl::Cc0MatchMode,
                    TrPwmCtrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the effect of a counter overflow event (COUNTER reaches PERIOD) on the \'line_out\' output signals."]
            #[inline(always)]
            pub fn overflow_mode(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3,
                1,
                0,
                tr_pwm_ctrl::OverflowMode,
                tr_pwm_ctrl::OverflowMode,
                TrPwmCtrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3,
                    1,
                    0,
                    tr_pwm_ctrl::OverflowMode,
                    tr_pwm_ctrl::OverflowMode,
                    TrPwmCtrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the effect of a counter underflow event (COUNTER reaches \'0\') on the \'line_out\' output signals."]
            #[inline(always)]
            pub fn underflow_mode(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                tr_pwm_ctrl::UnderflowMode,
                tr_pwm_ctrl::UnderflowMode,
                TrPwmCtrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    tr_pwm_ctrl::UnderflowMode,
                    tr_pwm_ctrl::UnderflowMode,
                    TrPwmCtrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the effect of a compare match 1 event (COUNTER equals CC1 register) on the \'line_out\' output signals."]
            #[inline(always)]
            pub fn cc1_match_mode(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                tr_pwm_ctrl::Cc1MatchMode,
                tr_pwm_ctrl::Cc1MatchMode,
                TrPwmCtrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    tr_pwm_ctrl::Cc1MatchMode,
                    tr_pwm_ctrl::Cc1MatchMode,
                    TrPwmCtrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TrPwmCtrl {
            #[inline(always)]
            fn default() -> TrPwmCtrl {
                <crate::RegValueT<TrPwmCtrl_SPEC> as RegisterValue<_>>::new(255)
            }
        }
        pub mod tr_pwm_ctrl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Cc0MatchMode_SPEC;
            pub type Cc0MatchMode = crate::EnumBitfieldStruct<u8, Cc0MatchMode_SPEC>;
            impl Cc0MatchMode {
                #[doc = "Set to \'1\'"]
                pub const SET: Self = Self::new(0);

                #[doc = "Set to \'0\'"]
                pub const CLEAR: Self = Self::new(1);

                #[doc = "Invert"]
                pub const INVERT: Self = Self::new(2);

                #[doc = "No Change"]
                pub const NO_CHANGE: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct OverflowMode_SPEC;
            pub type OverflowMode = crate::EnumBitfieldStruct<u8, OverflowMode_SPEC>;
            impl OverflowMode {
                #[doc = "Set to \'1\'"]
                pub const SET: Self = Self::new(0);

                #[doc = "Set to \'0\'"]
                pub const CLEAR: Self = Self::new(1);

                #[doc = "Invert"]
                pub const INVERT: Self = Self::new(2);

                #[doc = "No Change"]
                pub const NO_CHANGE: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct UnderflowMode_SPEC;
            pub type UnderflowMode = crate::EnumBitfieldStruct<u8, UnderflowMode_SPEC>;
            impl UnderflowMode {
                #[doc = "Set to \'1\'"]
                pub const SET: Self = Self::new(0);

                #[doc = "Set to \'0\'"]
                pub const CLEAR: Self = Self::new(1);

                #[doc = "Invert"]
                pub const INVERT: Self = Self::new(2);

                #[doc = "No Change"]
                pub const NO_CHANGE: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Cc1MatchMode_SPEC;
            pub type Cc1MatchMode = crate::EnumBitfieldStruct<u8, Cc1MatchMode_SPEC>;
            impl Cc1MatchMode {
                #[doc = "Set to \'1\'"]
                pub const SET: Self = Self::new(0);

                #[doc = "Set to \'0\'"]
                pub const CLEAR: Self = Self::new(1);

                #[doc = "Invert"]
                pub const INVERT: Self = Self::new(2);

                #[doc = "No Change"]
                pub const NO_CHANGE: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrOutSel_SPEC;
        impl crate::sealed::RegSpec for TrOutSel_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter output trigger selection register"]
        pub type TrOutSel = crate::RegValueT<TrOutSel_SPEC>;

        impl TrOutSel {
            #[doc = "Selects one of the internal events to generate the output trigger 0. Default setting selects the terminal count event."]
            #[inline(always)]
            pub fn out0(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                tr_out_sel::Out0,
                tr_out_sel::Out0,
                TrOutSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    tr_out_sel::Out0,
                    tr_out_sel::Out0,
                    TrOutSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Selects one of the internal events to generate the output trigger 1. Default setting selects the compare match 0 event."]
            #[inline(always)]
            pub fn out1(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x7,
                1,
                0,
                tr_out_sel::Out1,
                tr_out_sel::Out1,
                TrOutSel_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x7,
                    1,
                    0,
                    tr_out_sel::Out1,
                    tr_out_sel::Out1,
                    TrOutSel_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TrOutSel {
            #[inline(always)]
            fn default() -> TrOutSel {
                <crate::RegValueT<TrOutSel_SPEC> as RegisterValue<_>>::new(50)
            }
        }
        pub mod tr_out_sel {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Out0_SPEC;
            pub type Out0 = crate::EnumBitfieldStruct<u8, Out0_SPEC>;
            impl Out0 {
                #[doc = "Overflow event"]
                pub const OVERFLOW: Self = Self::new(0);

                #[doc = "Underflow event"]
                pub const UNDERFLOW: Self = Self::new(1);

                #[doc = "Terminal count event (default selection)"]
                pub const TC: Self = Self::new(2);

                #[doc = "Compare match 0 event"]
                pub const CC_0_MATCH: Self = Self::new(3);

                #[doc = "Compare match 1 event"]
                pub const CC_1_MATCH: Self = Self::new(4);

                #[doc = "PWM output signal \'line_out\'"]
                pub const LINE_OUT: Self = Self::new(5);

                #[doc = "Compare match 0 event or Compare match 1 event"]
                pub const CC_0_CC_1_MATCH: Self = Self::new(6);

                #[doc = "Output trigger disabled."]
                pub const DISABLED: Self = Self::new(7);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Out1_SPEC;
            pub type Out1 = crate::EnumBitfieldStruct<u8, Out1_SPEC>;
            impl Out1 {
                #[doc = "Overflow event"]
                pub const OVERFLOW: Self = Self::new(0);

                #[doc = "Underflow event"]
                pub const UNDERFLOW: Self = Self::new(1);

                #[doc = "Terminal count event"]
                pub const TC: Self = Self::new(2);

                #[doc = "Compare match 0 event (default selection)"]
                pub const CC_0_MATCH: Self = Self::new(3);

                #[doc = "Compare match 1 event"]
                pub const CC_1_MATCH: Self = Self::new(4);

                #[doc = "PWM output signal \'line_out\'"]
                pub const LINE_OUT: Self = Self::new(5);

                #[doc = "Compare match 0 event or Compare match 1 event"]
                pub const CC_0_CC_1_MATCH: Self = Self::new(6);

                #[doc = "Output trigger disabled."]
                pub const DISABLED: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Intr_SPEC;
        impl crate::sealed::RegSpec for Intr_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt request register"]
        pub type Intr = crate::RegValueT<Intr_SPEC>;

        impl Intr {
            #[doc = "Terminal count event. Set to \'1\', when event is detected. Write with \'1\' to clear bit."]
            #[inline(always)]
            pub fn tc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Counter matches CC0 register event. Set to \'1\', when event is detected. Write with \'1\' to clear bit."]
            #[inline(always)]
            pub fn cc0_match(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Counter matches CC1 register event. Set to \'1\', when event is detected. Write with \'1\' to clear bit."]
            #[inline(always)]
            pub fn cc1_match(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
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

        #[doc = "Interrupt set request register"]
        pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

        impl IntrSet {
            #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn tc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn cc0_match(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn cc1_match(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW>
            {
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
            #[doc = "Mask bit for corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn tc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask bit for corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn cc0_match(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask bit for corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn cc1_match(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW>
            {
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

        #[doc = "Interrupt masked request register"]
        pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

        impl IntrMasked {
            #[doc = "Logical and of corresponding request and mask bits."]
            #[inline(always)]
            pub fn tc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical and of corresponding request and mask bits."]
            #[inline(always)]
            pub fn cc0_match(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical and of corresponding request and mask bits."]
            #[inline(always)]
            pub fn cc1_match(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrMasked {
            #[inline(always)]
            fn default() -> IntrMasked {
                <crate::RegValueT<IntrMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Lfsr_SPEC;
        impl crate::sealed::RegSpec for Lfsr_SPEC {
            type DataType = u32;
        }

        #[doc = "LFSR register"]
        pub type Lfsr = crate::RegValueT<Lfsr_SPEC>;

        impl Lfsr {
            #[doc = "PLFSR register.\nPLFSR defines pseudo-random value for period.\nSW need to be initialized to non 0 (seed value) before dithering is enabled\nMSB of PLFSR will be the sign polarity. The magnitude of the randomness to be added to period is in the range of -2^(N-1) to 2^(N-1)-1 where N is the width of the PLFSR register"]
            #[inline(always)]
            pub fn plfsr(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Lfsr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,Lfsr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "DLFSR register.\nDLFSR defines pseudo-random value for CC0/CC1.\nSW need to be initialized to non 0 (seed value) before dithering is enabled\nMSB of DLFSR will be the sign polarity. The magnitude of the randomness to be added to CC0/CC1 is in the range of -2^(N-1) to 2^(N-1)-1 where N is the width of the DLFSR register."]
            #[inline(always)]
            pub fn dlfsr(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Lfsr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Lfsr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Limiter register.\nIt defines the magnitude of the pseudo-random value to be added to period/CC0/CC1.\nPLFSR\\[7\\]/DLFSR\\[7\\] is the sign polarity"]
            #[inline(always)]
            pub fn limiter(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x7,
                1,
                0,
                lfsr::Limiter,
                lfsr::Limiter,
                Lfsr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x7,
                    1,
                    0,
                    lfsr::Limiter,
                    lfsr::Limiter,
                    Lfsr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Lfsr {
            #[inline(always)]
            fn default() -> Lfsr {
                <crate::RegValueT<Lfsr_SPEC> as RegisterValue<_>>::new(524287)
            }
        }
        pub mod lfsr {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Limiter_SPEC;
            pub type Limiter = crate::EnumBitfieldStruct<u8, Limiter_SPEC>;
            impl Limiter {
                #[doc = "When Limit_1 is \'1\', the PLFSR\\[0\\]/DLFSR\\[0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_1: Self = Self::new(1);

                #[doc = "When Limit_2 is \'1\', the PLFSR\\[1:0\\]/DLFSR\\[1:0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_2: Self = Self::new(2);

                #[doc = "When Limit_3 is \'1\', the PLFSR\\[2:0\\]/DLFSR\\[2:0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_3: Self = Self::new(3);

                #[doc = "When Limit_4 is \'1\', the PLFSR\\[3:0\\]/DLFSR\\[3:0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_4: Self = Self::new(4);

                #[doc = "When Limit_5 is \'1\', the PLFSR\\[4:0\\]/DLFSR\\[4:0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_5: Self = Self::new(5);

                #[doc = "When Limit_6 is \'1\', the PLFSR\\[5:0\\]/DLFSR\\[5:0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_6: Self = Self::new(6);

                #[doc = "When Limit_7 is \'1\', the PLFSR\\[6:0\\]/DLFSR\\[6:0\\] is magnitude of the value to be added to period/CC0/CC1"]
                pub const LIMIT_7: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct OneGf_SPEC;
        impl crate::sealed::RegSpec for OneGf_SPEC {
            type DataType = u32;
        }

        #[doc = "Glitch filter register for one to one trigger"]
        pub type OneGf = crate::RegValueT<OneGf_SPEC>;

        impl OneGf {
            #[doc = "Select the glitch filter depth"]
            #[inline(always)]
            pub fn gf_depth(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                one_gf::GfDepth,
                one_gf::GfDepth,
                OneGf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    one_gf::GfDepth,
                    one_gf::GfDepth,
                    OneGf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Select the glitch filter pre-scaling of the selected counter clock"]
            #[inline(always)]
            pub fn gfps_div(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x3,
                1,
                0,
                one_gf::GfpsDiv,
                one_gf::GfpsDiv,
                OneGf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x3,
                    1,
                    0,
                    one_gf::GfpsDiv,
                    one_gf::GfpsDiv,
                    OneGf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for OneGf {
            #[inline(always)]
            fn default() -> OneGf {
                <crate::RegValueT<OneGf_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod one_gf {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GfDepth_SPEC;
            pub type GfDepth = crate::EnumBitfieldStruct<u8, GfDepth_SPEC>;
            impl GfDepth {
                #[doc = "Glitch filter is turned off"]
                pub const DEPTHX_0: Self = Self::new(0);

                #[doc = "Glitch filter depth is set to 1 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_1: Self = Self::new(1);

                #[doc = "Glitch filter depth is set to 2 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_2: Self = Self::new(2);

                #[doc = "Glitch filter depth is set to 4 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_4: Self = Self::new(3);

                #[doc = "Glitch filter depth is set to 8 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_8: Self = Self::new(4);

                #[doc = "Glitch filter depth is set to 16 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_16: Self = Self::new(5);

                #[doc = "Glitch filter depth is set to 32 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_32: Self = Self::new(6);

                #[doc = "Glitch filter depth is set to 64 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
                pub const DEPTHX_64: Self = Self::new(7);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct GfpsDiv_SPEC;
            pub type GfpsDiv = crate::EnumBitfieldStruct<u8, GfpsDiv_SPEC>;
            impl GfpsDiv {
                #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 1"]
                pub const GFPS_DIVBY_1: Self = Self::new(0);

                #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 2"]
                pub const GFPS_DIVBY_2: Self = Self::new(1);

                #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 4"]
                pub const GFPS_DIVBY_4: Self = Self::new(2);

                #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 8"]
                pub const GFPS_DIVBY_8: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TrOneSyncBypass_SPEC;
        impl crate::sealed::RegSpec for TrOneSyncBypass_SPEC {
            type DataType = u32;
        }

        #[doc = "Sync bypass register for one to one trigger"]
        pub type TrOneSyncBypass = crate::RegValueT<TrOneSyncBypass_SPEC>;

        impl TrOneSyncBypass {
            #[doc = "When set=\'1\', bypass the sync stage for the corresponding one to one trigger"]
            #[inline(always)]
            pub fn sync_bypass(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                TrOneSyncBypass_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TrOneSyncBypass_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TrOneSyncBypass {
            #[inline(always)]
            fn default() -> TrOneSyncBypass {
                <crate::RegValueT<TrOneSyncBypass_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct HrpwmCtrl_SPEC;
        impl crate::sealed::RegSpec for HrpwmCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Counter control register for HRPWM feature"]
        pub type HrpwmCtrl = crate::RegValueT<HrpwmCtrl_SPEC>;

        impl HrpwmCtrl {
            #[doc = "When \'0\' HRPWM feature is bypass, when \'1\' HRPWM feature is enabled. When enabled HRPWM feature is only available in PWM and PWM_DT mode. In other modes this bit will have no effect and HRPWM feature remain bypass"]
            #[inline(always)]
            pub fn hrpwm_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, HrpwmCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,HrpwmCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When \'1\' parallel data path to register CC0 is active and bypass CC0 and CC0_BUFF register.\nWhen this is set to 1, the data from data_in_cc0 get transfered immediately to the cc0 register."]
            #[inline(always)]
            pub fn data_in_cc0_en(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, HrpwmCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,HrpwmCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "When \'1\' parallel data path to register CC1 is active and bypass CC1 and CC1_BUFF register.\nWhen this is set to 1, the data from data_in_cc1 get transfered immediately to the cc1 register."]
            #[inline(always)]
            pub fn data_in_cc1_en(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, HrpwmCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,HrpwmCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Selects the frequency of operation of HRPWM feature. Microtick is adjusted based on this information. These bits specifies the frequency of CLK_OUT from TCPWM counter. CLK_OUT = CLK_PERI = CLK_HF3"]
            #[inline(always)]
            pub fn freq_sel(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x3,
                1,
                0,
                hrpwm_ctrl::FreqSel,
                hrpwm_ctrl::FreqSel,
                HrpwmCtrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x3,
                    1,
                    0,
                    hrpwm_ctrl::FreqSel,
                    hrpwm_ctrl::FreqSel,
                    HrpwmCtrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for HrpwmCtrl {
            #[inline(always)]
            fn default() -> HrpwmCtrl {
                <crate::RegValueT<HrpwmCtrl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod hrpwm_ctrl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct FreqSel_SPEC;
            pub type FreqSel = crate::EnumBitfieldStruct<u8, FreqSel_SPEC>;
            impl FreqSel {
                #[doc = "CLK_OUT = 160MHz"]
                pub const FREQ_SELX_0: Self = Self::new(0);

                #[doc = "CLK_OUT = 200 MHz"]
                pub const FREQ_SELX_1: Self = Self::new(1);

                #[doc = "CLK_OUT = 240 MHz"]
                pub const FREQ_SELX_2: Self = Self::new(2);

                #[doc = "N/A"]
                pub const FREQ_SELX_3: Self = Self::new(3);
            }
        }
    }
}

#[doc = "Glitch filter module for group trigger"]
#[non_exhaustive]
pub struct _TrAllGf;

#[doc = "Glitch filter module for group trigger"]
pub type TrAllGf = &'static _TrAllGf;

unsafe impl ::core::marker::Sync for _TrAllGf {}
impl _TrAllGf {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Glitch filter register for All Group Triggers"]
    #[inline(always)]
    pub const fn all_gf(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<tr_all_gf::AllGf_SPEC, crate::common::RW>,
        254,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _TrAllGf {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod tr_all_gf {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AllGf_SPEC;
    impl crate::sealed::RegSpec for AllGf_SPEC {
        type DataType = u32;
    }

    #[doc = "Glitch filter register for All Group Triggers"]
    pub type AllGf = crate::RegValueT<AllGf_SPEC>;

    impl AllGf {
        #[doc = "Select the glitch filter depth"]
        #[inline(always)]
        pub fn gf_depth(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            all_gf::GfDepth,
            all_gf::GfDepth,
            AllGf_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                all_gf::GfDepth,
                all_gf::GfDepth,
                AllGf_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Select the glitch filter pre-scaling of the selected counter clock"]
        #[inline(always)]
        pub fn gfps_div(
            self,
        ) -> crate::common::RegisterField<
            3,
            0x3,
            1,
            0,
            all_gf::GfpsDiv,
            all_gf::GfpsDiv,
            AllGf_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                3,
                0x3,
                1,
                0,
                all_gf::GfpsDiv,
                all_gf::GfpsDiv,
                AllGf_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for AllGf {
        #[inline(always)]
        fn default() -> AllGf {
            <crate::RegValueT<AllGf_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod all_gf {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct GfDepth_SPEC;
        pub type GfDepth = crate::EnumBitfieldStruct<u8, GfDepth_SPEC>;
        impl GfDepth {
            #[doc = "Glitch filter is turned off"]
            pub const DEPTHX_0: Self = Self::new(0);

            #[doc = "Glitch filter depth is set to 1 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_1: Self = Self::new(1);

            #[doc = "Glitch filter depth is set to 2 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_2: Self = Self::new(2);

            #[doc = "Glitch filter depth is set to 4 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_4: Self = Self::new(3);

            #[doc = "Glitch filter depth is set to 8 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_8: Self = Self::new(4);

            #[doc = "Glitch filter depth is set to 16 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_16: Self = Self::new(5);

            #[doc = "Glitch filter depth is set to 32 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_32: Self = Self::new(6);

            #[doc = "Glitch filter depth is set to 64 x GFPS_DIVBYx of prescalar, where x is 1, 2, 4, 8"]
            pub const DEPTHX_64: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct GfpsDiv_SPEC;
        pub type GfpsDiv = crate::EnumBitfieldStruct<u8, GfpsDiv_SPEC>;
        impl GfpsDiv {
            #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 1"]
            pub const GFPS_DIVBY_1: Self = Self::new(0);

            #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 2"]
            pub const GFPS_DIVBY_2: Self = Self::new(1);

            #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 4"]
            pub const GFPS_DIVBY_4: Self = Self::new(2);

            #[doc = "Glitch filter pre-scaling of the selected counter clock. Divide by 8"]
            pub const GFPS_DIVBY_8: Self = Self::new(3);
        }
    }
}

#[doc = "Glitch filter module for group trigger"]
#[non_exhaustive]
pub struct _TrAllSyncBypass;

#[doc = "Glitch filter module for group trigger"]
pub type TrAllSyncBypass = &'static _TrAllSyncBypass;

unsafe impl ::core::marker::Sync for _TrAllSyncBypass {}
impl _TrAllSyncBypass {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Trigger Sync bypass for group trigger"]
    #[inline(always)]
    pub const fn tr_all_sync_bypass(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<tr_all_sync_bypass::TrAllSyncBypass_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _TrAllSyncBypass {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod tr_all_sync_bypass {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrAllSyncBypass_SPEC;
    impl crate::sealed::RegSpec for TrAllSyncBypass_SPEC {
        type DataType = u32;
    }

    #[doc = "Trigger Sync bypass for group trigger"]
    pub type TrAllSyncBypass = crate::RegValueT<TrAllSyncBypass_SPEC>;

    impl TrAllSyncBypass {
        #[doc = "When set=\'1\', bypass the sync stage for the corresponding group trigger"]
        #[inline(always)]
        pub fn sync_bypass(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrAllSyncBypass_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                TrAllSyncBypass_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TrAllSyncBypass {
        #[inline(always)]
        fn default() -> TrAllSyncBypass {
            <crate::RegValueT<TrAllSyncBypass_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Trigger Sync bypass for group trigger"]
#[non_exhaustive]
pub struct _MotifGrp;

#[doc = "Trigger Sync bypass for group trigger"]
pub type MotifGrp = &'static _MotifGrp;

unsafe impl ::core::marker::Sync for _MotifGrp {}
impl _MotifGrp {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "MOTIF Module"]
    #[inline(always)]
    pub const fn motif(self) -> crate::tcpwm::motif_grp::Motif {
        unsafe {
            crate::tcpwm::motif_grp::_Motif::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize))
        }
    }
}

unsafe impl AsPtr for _MotifGrp {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod motif_grp {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "MOTIF Module"]
    #[non_exhaustive]
    pub struct _Motif;

    #[doc = "MOTIF Module"]
    pub type Motif = &'static _Motif;

    unsafe impl ::core::marker::Sync for _Motif {}
    impl _Motif {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Global control register"]
        #[inline(always)]
        pub const fn pconf(
            &self,
        ) -> &'static crate::common::Reg<motif::Pconf_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Pconf_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Suspend Configuration"]
        #[inline(always)]
        pub const fn psus(
            &self,
        ) -> &'static crate::common::Reg<motif::Psus_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Psus_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "MOTIF run bit set"]
        #[inline(always)]
        pub const fn pruns(
            &self,
        ) -> &'static crate::common::Reg<motif::Pruns_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Pruns_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "MOTIF run bit status"]
        #[inline(always)]
        pub const fn prun(
            &self,
        ) -> &'static crate::common::Reg<motif::Prun_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Prun_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "Hall Inputs Sample Trigger"]
        #[inline(always)]
        pub const fn hist(
            &self,
        ) -> &'static crate::common::Reg<motif::Hist_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<motif::Hist_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Hall Mode Extra Config"]
        #[inline(always)]
        pub const fn hmec(
            &self,
        ) -> &'static crate::common::Reg<motif::Hmec_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Hmec_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Hall Current and Expected patterns"]
        #[inline(always)]
        pub const fn halp(
            &self,
        ) -> &'static crate::common::Reg<motif::Halp_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Halp_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(48usize),
                )
            }
        }

        #[doc = "Hall Current and Expected shadow patterns"]
        #[inline(always)]
        pub const fn halps(
            &self,
        ) -> &'static crate::common::Reg<motif::Halps_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Halps_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(52usize),
                )
            }
        }

        #[doc = "Hall Sensor Output Config"]
        #[inline(always)]
        pub const fn hosc(
            &self,
        ) -> &'static crate::common::Reg<motif::Hosc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Hosc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(56usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode Pattern"]
        #[inline(always)]
        pub const fn mcm(&self) -> &'static crate::common::Reg<motif::Mcm_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Mcm_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode shadow Pattern LUT0"]
        #[inline(always)]
        pub const fn mcsm(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcsm_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcsm_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(68usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode Control set"]
        #[inline(always)]
        pub const fn mcms(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcms_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<motif::Mcms_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(72usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode Control clear"]
        #[inline(always)]
        pub const fn mcmc(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcmc_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<motif::Mcmc_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(76usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode flag status"]
        #[inline(always)]
        pub const fn mcmf(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcmf_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Mcmf_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(80usize),
                )
            }
        }

        #[doc = "Multi-Channel Pattern Fault"]
        #[inline(always)]
        pub const fn mcpf(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcpf_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcpf_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(84usize),
                )
            }
        }

        #[doc = "Multi-Channel Output Config"]
        #[inline(always)]
        pub const fn mosc(
            &self,
        ) -> &'static crate::common::Reg<motif::Mosc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mosc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(88usize),
                )
            }
        }

        #[doc = "Quadrature Decoder Configuration"]
        #[inline(always)]
        pub const fn qdc(&self) -> &'static crate::common::Reg<motif::Qdc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Qdc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(96usize),
                )
            }
        }

        #[doc = "Quadrature Output Config"]
        #[inline(always)]
        pub const fn qosc(
            &self,
        ) -> &'static crate::common::Reg<motif::Qosc_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Qosc_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(100usize),
                )
            }
        }

        #[doc = "Multi-Channel Extra Config"]
        #[inline(always)]
        pub const fn mcmec(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcmec_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcmec_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(104usize),
                )
            }
        }

        #[doc = "MOTIF interrupt status"]
        #[inline(always)]
        pub const fn pflg(
            &self,
        ) -> &'static crate::common::Reg<motif::Pflg_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Pflg_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(112usize),
                )
            }
        }

        #[doc = "MOTIF interrupt enable"]
        #[inline(always)]
        pub const fn pflge(
            &self,
        ) -> &'static crate::common::Reg<motif::Pflge_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Pflge_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(116usize),
                )
            }
        }

        #[doc = "Interrupt set register"]
        #[inline(always)]
        pub const fn spflg(
            &self,
        ) -> &'static crate::common::Reg<motif::Spflg_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<motif::Spflg_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(120usize),
                )
            }
        }

        #[doc = "Interrupt clear register"]
        #[inline(always)]
        pub const fn rpflg(
            &self,
        ) -> &'static crate::common::Reg<motif::Rpflg_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<motif::Rpflg_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(124usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT1"]
        #[inline(always)]
        pub const fn mcsm1(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcsm1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcsm1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(128usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT2"]
        #[inline(always)]
        pub const fn mcsm2(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcsm2_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcsm2_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(132usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT3"]
        #[inline(always)]
        pub const fn mcsm3(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcsm3_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcsm3_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(136usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT4"]
        #[inline(always)]
        pub const fn mcsm4(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcsm4_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcsm4_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(140usize),
                )
            }
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT5"]
        #[inline(always)]
        pub const fn mcsm5(
            &self,
        ) -> &'static crate::common::Reg<motif::Mcsm5_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Mcsm5_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(144usize),
                )
            }
        }

        #[doc = "Hall Mode LUT config"]
        #[inline(always)]
        pub const fn clut(
            &self,
        ) -> &'static crate::common::Reg<motif::Clut_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<motif::Clut_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(148usize),
                )
            }
        }

        #[doc = "Hall Mode LUT status"]
        #[inline(always)]
        pub const fn slut(
            &self,
        ) -> &'static crate::common::Reg<motif::Slut_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Slut_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(152usize),
                )
            }
        }

        #[doc = "MOTIF Debug Register"]
        #[inline(always)]
        pub const fn pdbg(
            &self,
        ) -> &'static crate::common::Reg<motif::Pdbg_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Pdbg_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(256usize),
                )
            }
        }

        #[doc = "MOTIF Low Pass 0 Status"]
        #[inline(always)]
        pub const fn plp0s(
            &self,
        ) -> &'static crate::common::Reg<motif::Plp0S_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Plp0S_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(260usize),
                )
            }
        }

        #[doc = "MOTIF Low Pass 1 Status"]
        #[inline(always)]
        pub const fn plp1s(
            &self,
        ) -> &'static crate::common::Reg<motif::Plp1S_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Plp1S_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(264usize),
                )
            }
        }

        #[doc = "MOTIF Low Pass 2 Status"]
        #[inline(always)]
        pub const fn plp2s(
            &self,
        ) -> &'static crate::common::Reg<motif::Plp2S_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<motif::Plp2S_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(268usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Motif {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod motif {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Pconf_SPEC;
        impl crate::sealed::RegSpec for Pconf_SPEC {
            type DataType = u32;
        }

        #[doc = "Global control register"]
        pub type Pconf = crate::RegValueT<Pconf_SPEC>;

        impl Pconf {
            #[doc = "MOTIF enable\n0 - MOTIF disabled.\n1 - MOTIF enabled.\nEnable MOTIF shall have the following effect: MOTIF clock is enabled,MOTIF registers are out of reset.\nDisable MOTIF shall have the following effect:MOTIF clock is gated, MOTIF non-retention registers get reset to default value, MOTIF retention register do not get reset,\nOutput events get reset to default value, Interrupt output get reset to default value\nModulation output get reset to default value."]
            #[inline(always)]
            pub fn enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Function Selector"]
            #[inline(always)]
            pub fn fsel(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x3,
                1,
                0,
                pconf::Fsel,
                pconf::Fsel,
                Pconf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x3,
                    1,
                    0,
                    pconf::Fsel,
                    pconf::Fsel,
                    Pconf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Position Decoder Mode selection\nThis field selects if the Position Decoder block is in Quadrature Mode or Direction Count Mode. In Quadrature mode, the position encoder is providing the phase signals, while in Direction Count Mode is providing a clock and a direction signal.\n0 - Position encoder is in Quadrature Mode\n1 - Position encoder is in Direction Count Mode."]
            #[inline(always)]
            pub fn qdcm(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Idle generation enable\nSetting this field to 1 disables the generation of the IDLE signal that forces a clear on the Multi-Channel pattern and run bit."]
            #[inline(always)]
            pub fn hidg(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel Pattern SW update enable\n0 - Multi-Channel pattern update is controlled via HW\n1 - Multi-Channel pattern update is controlled via SW"]
            #[inline(always)]
            pub fn mcue(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Fault Hall event Selection"]
            #[inline(always)]
            pub fn fts(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                pconf::Fts,
                pconf::Fts,
                Pconf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    pconf::Fts,
                    pconf::Fts,
                    Pconf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Correct Hall Event Clear selection"]
            #[inline(always)]
            pub fn chec(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x3,
                1,
                0,
                pconf::Chec,
                pconf::Chec,
                Pconf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    14,
                    0x3,
                    1,
                    0,
                    pconf::Chec,
                    pconf::Chec,
                    Pconf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Edge selector for the sampling trigger\nThis field selects which edge is used of the selected MOTIFx.HSD signal to trigger a sample of the Hall inputs.\n0 - Rising edge\n1 - Falling edge"]
            #[inline(always)]
            pub fn spes(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel pattern update mset trigger edge\n0 - The signal used to enable a mset pattern update is active on the rising edge\n1 - The signal used to enable a mset pattern update is active on the falling edge"]
            #[inline(always)]
            pub fn mses(
                self,
            ) -> crate::common::RegisterFieldBool<21, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<21,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel pattern update msync trigger edge\n0 - The signal used to enable a msync pattern update is active on the rising edge\n1 - The signal used to enable a msync pattern update is active on the falling edge"]
            #[inline(always)]
            pub fn msyes(
                self,
            ) -> crate::common::RegisterFieldBool<22, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<22,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "External Wrong Hall Event enable\n0 - External wrong hall event emulation signal, MOTIFx.EWHE, is disabled\n1 - External wrong hall event emulation signal, MOTIFx.EWHE, is enabled."]
            #[inline(always)]
            pub fn ewie(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "External Wrong Hall Event active level\n0 - MOTIFx.EWHE signal is active HIGH\n1 - MOTIFx.EWHE signal is active LOW"]
            #[inline(always)]
            pub fn ewil(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, Pconf_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,Pconf_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Low Pass Filters Configuration"]
            #[inline(always)]
            pub fn lpc(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                pconf::Lpc,
                pconf::Lpc,
                Pconf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    pconf::Lpc,
                    pconf::Lpc,
                    Pconf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Pconf {
            #[inline(always)]
            fn default() -> Pconf {
                <crate::RegValueT<Pconf_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod pconf {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Fsel_SPEC;
            pub type Fsel = crate::EnumBitfieldStruct<u8, Fsel_SPEC>;
            impl Fsel {
                #[doc = "Hall Sensor Mode enabled"]
                pub const HALLEN: Self = Self::new(0);

                #[doc = "Quadrature Decoder Mode enabled"]
                pub const QUADEN: Self = Self::new(1);

                #[doc = "stand-alone Multi-Channel Mode enabled"]
                pub const STANDM: Self = Self::new(2);

                #[doc = "Quadrature Decoder and stand-alone Multi_x0002_Channel Mode enabled"]
                pub const QDSTAN: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Fts_SPEC;
            pub type Fts = crate::EnumBitfieldStruct<u8, Fts_SPEC>;
            impl Fts {
                #[doc = "OR between wrong hall event and module pin (MOTIFx.EWHE)"]
                pub const WHE_OR_MP: Self = Self::new(0);

                #[doc = "Wrong Hall Event"]
                pub const WHE: Self = Self::new(1);

                #[doc = "Module Pin - MOTIFx.EWHE"]
                pub const MODPIN: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RSVD_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Chec_SPEC;
            pub type Chec = crate::EnumBitfieldStruct<u8, Chec_SPEC>;
            impl Chec {
                #[doc = "OR between wrong hall event and module pin (MOTIFx.EWHE)"]
                pub const WHE_OR_MP: Self = Self::new(0);

                #[doc = "Wrong Hall Event"]
                pub const WHE: Self = Self::new(1);

                #[doc = "Module Pin - MOTIFx.EWHE"]
                pub const MODPIN: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RSVD_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Lpc_SPEC;
            pub type Lpc = crate::EnumBitfieldStruct<u8, Lpc_SPEC>;
            impl Lpc {
                #[doc = "Low pass filter disabled"]
                pub const LP_DISABLE: Self = Self::new(0);

                #[doc = "Low pass of 1 clock cycle"]
                pub const LP_1: Self = Self::new(1);

                #[doc = "Low pass of 2 clock cycle"]
                pub const LP_2: Self = Self::new(2);

                #[doc = "Low pass of 4 clock cycle"]
                pub const LP_4: Self = Self::new(3);

                #[doc = "Low pass of 8 clock cycle"]
                pub const LP_8: Self = Self::new(4);

                #[doc = "Low pass of 16 clock cycle"]
                pub const LP_16: Self = Self::new(5);

                #[doc = "Low pass of 32 clock cycle"]
                pub const LP_32: Self = Self::new(6);

                #[doc = "Low pass of 64 clock cycle"]
                pub const LP_64: Self = Self::new(7);

                #[doc = "Low pass of 128 clock cycle"]
                pub const LP_128: Self = Self::new(8);

                #[doc = "Low pass of 256 clock cycle"]
                pub const LP_256: Self = Self::new(9);

                #[doc = "Low pass of 512 clock cycle"]
                pub const LP_512: Self = Self::new(10);

                #[doc = "Low pass of 1024 clock cycle"]
                pub const LP_1024: Self = Self::new(11);

                #[doc = "N/A"]
                pub const RSVD_12: Self = Self::new(12);

                #[doc = "N/A"]
                pub const RSVD_13: Self = Self::new(13);

                #[doc = "N/A"]
                pub const RSVD_14: Self = Self::new(14);

                #[doc = "N/A"]
                pub const RSVD_15: Self = Self::new(15);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Psus_SPEC;
        impl crate::sealed::RegSpec for Psus_SPEC {
            type DataType = u32;
        }

        #[doc = "Suspend Configuration"]
        pub type Psus = crate::RegValueT<Psus_SPEC>;

        impl Psus {
            #[doc = "MOTIF Mode Suspend Config\nThis field controls the entering in suspend for the MOTIF module."]
            #[inline(always)]
            pub fn sus(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                psus::Sus,
                psus::Sus,
                Psus_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    psus::Sus,
                    psus::Sus,
                    Psus_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Psus {
            #[inline(always)]
            fn default() -> Psus {
                <crate::RegValueT<Psus_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod psus {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Sus_SPEC;
            pub type Sus = crate::EnumBitfieldStruct<u8, Sus_SPEC>;
            impl Sus {
                #[doc = "Suspend request ignored"]
                pub const REQ_IGN: Self = Self::new(0);

                #[doc = "Stop immediately"]
                pub const STOP: Self = Self::new(1);

                #[doc = "In quad mode and quad with stand-alone mode, suspend in the next index occurrence (QDCM =0).\nIn any other mode. Stop immediately. When QDCM =1, it is considered as in other mode."]
                pub const SUS_IDX: Self = Self::new(2);

                #[doc = "In quad mode and quad with stand-alone mode (QDCM =0), suspend in the next phase (PhaseA or PhaseB)\nIn any other mode. Stop immediately. When QDCM =1, it is considered as in other mode."]
                pub const SUS_PHA: Self = Self::new(3);

                #[doc = "Stop immediately. Multi-Channel pattern is set to the reset value."]
                pub const STOP_RST: Self = Self::new(4);

                #[doc = "Suspend with the synchronization of the PWM signal. Multi-Channel pattern is set to the reset value at the same time of the synchronization.\nIn quad mode, stop immediately."]
                pub const SUS_SYN: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RSVD_1: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RSVD_2: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Pruns_SPEC;
        impl crate::sealed::RegSpec for Pruns_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF run bit set"]
        pub type Pruns = crate::RegValueT<Pruns_SPEC>;

        impl Pruns {
            #[doc = "Set Run bit\n0- Stop MOTIF. Writing an 0 into this bit stop the MOTIF and bring the state machine back to idle.\n1- Start MOTIF. Writing an 1 into this bit sets the run bit of the module.A rising edge triggers the start machine.\n\nWhen a Fault event is detected, the Hardware can clear this bit to \'0\' and stop MOTIF as saftey mechanisim. The SW needs to re-configure MOTIF and start again MOTIF later.\n\nif LUT mode is enabled, LUTEN=1. The hardware can clear this bit to \'0\' and stop MOTIF as saftey mechanism when previous pattern is detected or when pattern mismatch is detetcted."]
            #[inline(always)]
            pub fn srb(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Pruns_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Pruns_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Pruns {
            #[inline(always)]
            fn default() -> Pruns {
                <crate::RegValueT<Pruns_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Prun_SPEC;
        impl crate::sealed::RegSpec for Prun_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF run bit status"]
        pub type Prun = crate::RegValueT<Prun_SPEC>;

        impl Prun {
            #[doc = "Run Bit\nThis field indicates if the module is in running or IDLE state.\n0 - IDLE\n1 - Running"]
            #[inline(always)]
            pub fn rb(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Prun_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Prun_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Prun {
            #[inline(always)]
            fn default() -> Prun {
                <crate::RegValueT<Prun_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Hist_SPEC;
        impl crate::sealed::RegSpec for Hist_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Inputs Sample Trigger"]
        pub type Hist = crate::RegValueT<Hist_SPEC>;

        impl Hist {
            #[doc = "Hall Inputs Sample\nWritting this bitfield with 1, will trigger a sample of the current hall inputs into the PDBG.HSP field. The hardware will automatically clear the HIS to 0. The sample of the hall inputs can be done even when the run bit of the module is not set. Requesting a sample when the module is running/normal operation, may incurr in wrong behavior.\nRead always returns 0."]
            #[inline(always)]
            pub fn his(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Hist_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<0,1,0,Hist_SPEC,crate::common::W>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Hist {
            #[inline(always)]
            fn default() -> Hist {
                <crate::RegValueT<Hist_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Hmec_SPEC;
        impl crate::sealed::RegSpec for Hmec_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Mode Extra Config"]
        pub type Hmec = crate::RegValueT<Hmec_SPEC>;

        impl Hmec {
            #[doc = "Hall Sensor Debounce Stage Bypass\nSetting this bitfield to 1, will disable the usage of the debounce delay pins, MOTIFx.HSD. This means that after the low pass filter, the hall inputs are immediately sampled and compared against the expected and current patterns.\n0 - The hall inputs are only sampled after a valid transition at the MOTIFx.HSD pin.\n1 - The hall inputs are sampled after the filtering stage and the MOTIFx.HSD pin usage is disabled."]
            #[inline(always)]
            pub fn hdbp(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Hmec_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Hmec_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Previous Pattern Compare Enable\nSetting this bitfield to 1, enables the compare logic between the sampled hall input values and the previous hall pattern - HALP.HPP. This will be used together with the comparison of the current and expected pattern to generate a wrong hall event.\n0 - Comparison between previous pattern and sampled pattern not used to generate a wrong hall event.\n1 - Comparison between previous pattern and sampled pattern used to generate a wrong hall event."]
            #[inline(always)]
            pub fn hppe(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Hmec_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Hmec_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Hmec {
            #[inline(always)]
            fn default() -> Hmec {
                <crate::RegValueT<Hmec_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Halp_SPEC;
        impl crate::sealed::RegSpec for Halp_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Current and Expected patterns"]
        pub type Halp = crate::RegValueT<Halp_SPEC>;

        impl Halp {
            #[doc = "Hall Current Pattern\nif LUTEN = 0, this field contains the Hall Current pattern. This field is updated with the HALPS.HCPS value every time that a correct hall event occurs.\n\nif LUTEN = 1, this field contains the Hall Current pattern. This field is updated with the Hall LUT value every time that a correct hall event occurs."]
            #[inline(always)]
            pub fn hcp(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Halp_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Halp_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Hall Expected Pattern\nif LUTEN = 0, this field contains the Hall Expected pattern. This field is updated with the HALPS.HEPS values every time that a correct hall event occurs.\n\nif LUTEN = 1, this field contains the Hall Expected pattern. This field is updated with the Hall LUT value every time that a correct hall event occurs."]
            #[inline(always)]
            pub fn hep(
                self,
            ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, Halp_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<3,0x7,1,0,u8,u8,Halp_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Hall Previous Pattern\nif LUTEN = 0, this field contains the Hall Previous pattern. This field is updated with the HALPS.HPPS values every time that a correct hall event occurs.\n\nif LUTEN = 1, this field contains the Hall Previous pattern. This field is updated with the Hall LUT value every time that a correct hall event occurs."]
            #[inline(always)]
            pub fn hpp(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Halp_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Halp_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Halp {
            #[inline(always)]
            fn default() -> Halp {
                <crate::RegValueT<Halp_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Halps_SPEC;
        impl crate::sealed::RegSpec for Halps_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Current and Expected shadow patterns"]
        pub type Halps = crate::RegValueT<Halps_SPEC>;

        impl Halps {
            #[doc = "Shadow Hall Current Pattern - HLUT0\nif LUTEN = 0, this field contains the next Hall Current pattern value. This field is set on the HALP.HCP field every time that a correct hall event occurs.\nHCPS\\[0\\] - Hall Input 1\nHCPS\\[1\\] - Hall Input 2\nHCPS\\[2\\] - Hall Input 3\n\nif HLUTEN = 1 bitfield works as LUT position 0"]
            #[inline(always)]
            pub fn hcps0(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Halps_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Halps_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Shadow Hall expected Pattern - HLUT1\nif LUTEN = 0, this field contains the next Hall Expected pattern. This field is set on the HALP.HEP field every time that a correct hall event occurs.\nHEPS\\[0\\] - Hall Input 1\nHEPS\\[1\\] - Hall Input 2\nHEPS\\[2\\] - Hall Input 3\n\nif LUTEN = 1 bitfield works as LUT position 1"]
            #[inline(always)]
            pub fn heps1(
                self,
            ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, Halps_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<3,0x7,1,0,u8,u8,Halps_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Shadow Hall Previous Pattern - HLUT2\nif LUTEN = 0, this field contains the next Hall Previous pattern. This field is set on the HALP.HPP field every time that a correct hall event occurs.\nHPPS\\[0\\] - Hall Input 1\nHPPS\\[1\\] - Hall Input 2\nHPPS\\[2\\] - Hall Input 3\n\nif LUTEN = 1 bitfield works as LUT position 2"]
            #[inline(always)]
            pub fn hpps2(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Halps_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Halps_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Hall LUT data position 3\nif LUTEN = 0 bitfield not used\nif LUTEN = 1 bitfield works as LUT position 3"]
            #[inline(always)]
            pub fn hlut3(
                self,
            ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Halps_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7,1,0,u8,u8,Halps_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Hall LUT data position 4\nif LUTEN = 0 bitfield not used\nif LUTEN = 1 bitfield works as LUT position 4"]
            #[inline(always)]
            pub fn hlut4(
                self,
            ) -> crate::common::RegisterField<19, 0x7, 1, 0, u8, u8, Halps_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<19,0x7,1,0,u8,u8,Halps_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Hall LUT data position 5\nif LUTEN = 0 bitfield not used\nif LUTEN = 1 bitfield works as LUT position 5"]
            #[inline(always)]
            pub fn hlut5(
                self,
            ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Halps_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0x7,1,0,u8,u8,Halps_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Halps {
            #[inline(always)]
            fn default() -> Halps {
                <crate::RegValueT<Halps_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Hosc_SPEC;
        impl crate::sealed::RegSpec for Hosc_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Sensor Output Config"]
        pub type Hosc = crate::RegValueT<Hosc_SPEC>;

        impl Hosc {
            #[doc = "Edge Detection Event Output Node\nThis field selects to which output the event signalizing that an modification on the Hall Inputs is forward."]
            #[inline(always)]
            pub fn edn(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                hosc::Edn,
                hosc::Edn,
                Hosc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    hosc::Edn,
                    hosc::Edn,
                    Hosc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Correct Hall Event Output Node\nThis field selects to which output the event signalizing that a correct hall event has been detected is forward.\nSame coding description as the EDN field."]
            #[inline(always)]
            pub fn chn(
                self,
            ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Hosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0x7,1,0,u8,u8,Hosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Idle/Wrong Hall Event Output Node\nThis field selects to which output the OR event between the external fault pins,\nMOTIFx.EWHE, and the Wrong Hall Event is forward.\nSame coding description as the EDN field."]
            #[inline(always)]
            pub fn idn(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Hosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Hosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start Event Output Node\nThis field selects to which output the event signalizing that the run bit was set is forward.\nSame coding description as the EDN field."]
            #[inline(always)]
            pub fn hstn(
                self,
            ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Hosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<12,0x7,1,0,u8,u8,Hosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Stop Counters/Pattern Mismatch Event Output Node\nThis field selects to which output the event signalizing that the Hall Sensor inputs do not match the current, the expected or the previous pattern is forward.\nSame coding description as the EDN field."]
            #[inline(always)]
            pub fn spn(
                self,
            ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Hosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7,1,0,u8,u8,Hosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Current Pattern Match Event Output Node\nThis field selects to which output the event signalizing that the Hall Sensor inputs match the current pattern is forward.\nSame coding description as the EDN field."]
            #[inline(always)]
            pub fn cpn(
                self,
            ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, Hosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<20,0x7,1,0,u8,u8,Hosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Previous Pattern Match Event Output Node\nThis field selects to which output the event signalizing that the Hall Sensor inputs match the previous pattern is forward.\nSame coding description as the EDN field."]
            #[inline(always)]
            pub fn ppn(
                self,
            ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Hosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0x7,1,0,u8,u8,Hosc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Hosc {
            #[inline(always)]
            fn default() -> Hosc {
                <crate::RegValueT<Hosc_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod hosc {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Edn_SPEC;
            pub type Edn = crate::EnumBitfieldStruct<u8, Edn_SPEC>;
            impl Edn {
                #[doc = "Signal is not forward to any output"]
                pub const NO_FWD: Self = Self::new(0);

                #[doc = "Forward to MOTIFx.OUT0"]
                pub const FWD_0: Self = Self::new(1);

                #[doc = "Forward to MOTIFx.OUT1"]
                pub const FWD_1: Self = Self::new(2);

                #[doc = "Forward to MOTIFx.OUT2"]
                pub const FWD_2: Self = Self::new(3);

                #[doc = "Forward to MOTIFx.OUT3"]
                pub const FWD_3: Self = Self::new(4);

                #[doc = "Forward to MOTIFx.OUT4"]
                pub const FWD_4: Self = Self::new(5);

                #[doc = "Forward to MOTIFx.OUT5"]
                pub const FWD_5: Self = Self::new(6);

                #[doc = "Forward to MOTIFx.OUT6"]
                pub const FWD_6: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcm_SPEC;
        impl crate::sealed::RegSpec for Mcm_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode Pattern"]
        pub type Mcm = crate::RegValueT<Mcm_SPEC>;

        impl Mcm {
            #[doc = "Multi-Channel Pattern\nThis field contains the Multi-Channel Pattern that is going to be applied to the Multi-Channel outputs, MOTIFx.MOUT\\[31:0\\].\n\nif MLUTEN=0, this field is updated with the value of the MCSM.MCMPS every time that a Multi-Channel pattern update is triggered.\n\nif MLUTEN=1, this bitfield is updated with the value select in MLUT0,1,2,3,4,5. These values get transferred to MOTIFx.MOUT\\[31:0\\]"]
            #[inline(always)]
            pub fn mcmp(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcm_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcm_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcm {
            #[inline(always)]
            fn default() -> Mcm {
                <crate::RegValueT<Mcm_SPEC> as RegisterValue<_>>::new(2863311530)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcsm_SPEC;
        impl crate::sealed::RegSpec for Mcsm_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode shadow Pattern LUT0"]
        pub type Mcsm = crate::RegValueT<Mcsm_SPEC>;

        impl Mcsm {
            #[doc = "Shadow Multi-Channel Pattern\nif MLUTEN=0,\nThis field contains the next Multi-Channel Pattern. Every time that a Multi-Channel pattern transfer is triggered, this value is passed into the field MCM.MCMP.\n\nif MLUTEN=1,\nThis field contains the Multi-Channel Pattern stored in Look-up table position 0. If Multi-Channel pattern transfer is triggered and MLUT0 is selected, this value is passed into field MCM.MCMP\\[31:0\\]"]
            #[inline(always)]
            pub fn mcmps(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcsm_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcsm_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcsm {
            #[inline(always)]
            fn default() -> Mcsm {
                <crate::RegValueT<Mcsm_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcms_SPEC;
        impl crate::sealed::RegSpec for Mcms_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode Control set"]
        pub type Mcms = crate::RegValueT<Mcms_SPEC>;

        impl Mcms {
            #[doc = "Multi-Channel Pattern Update Enable Set\nWriting a 1 into this field enables the Multi-Channel pattern update (sets the MCMF.MSS bit). The update is not done immediately due to the fact that the trigger that synchronizes the update with the PWM is still needed.\nA read always returns 0."]
            #[inline(always)]
            pub fn mnps(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Mcms_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<0,1,0,Mcms_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Hall Pattern Shadow Transfer Request\nWriting a 1 into this field leads to an immediate update of the fields HALP.HCP, HALP.HEP and HALP.HPP.\nA read always returns 0."]
            #[inline(always)]
            pub fn sthr(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Mcms_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<1,1,0,Mcms_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Multi-Channel Shadow Transfer Request\nWriting a 1 into this field leads to an immediate update of the field MCM.MCMP.\nA read always returns 0."]
            #[inline(always)]
            pub fn stmr(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Mcms_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<2,1,0,Mcms_SPEC,crate::common::W>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Mcms {
            #[inline(always)]
            fn default() -> Mcms {
                <crate::RegValueT<Mcms_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcmc_SPEC;
        impl crate::sealed::RegSpec for Mcmc_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode Control clear"]
        pub type Mcmc = crate::RegValueT<Mcmc_SPEC>;

        impl Mcmc {
            #[doc = "Multi-Channel Pattern Update Enable Clear\nWriting a 1 into this field clears the MCMF.MSS bit.\nA read always returns 0."]
            #[inline(always)]
            pub fn mnpc(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Mcmc_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<0,1,0,Mcmc_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Multi-Channel Pattern clear\nWriting a 1 into this field clears the Multi-Channel Pattern value with the content of the MCPF register.\nA read always returns 0."]
            #[inline(always)]
            pub fn mpc(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Mcmc_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<1,1,0,Mcmc_SPEC,crate::common::W>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Mcmc {
            #[inline(always)]
            fn default() -> Mcmc {
                <crate::RegValueT<Mcmc_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcmf_SPEC;
        impl crate::sealed::RegSpec for Mcmf_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode flag status"]
        pub type Mcmf = crate::RegValueT<Mcmf_SPEC>;

        impl Mcmf {
            #[doc = "Multi-Channel Pattern update status\nThis field indicates if the Multi-Channel pattern is ready to be updated or not. When this field is set, the Multi-Channel pattern is updated when the triggering signal, selected from the MOTIFx.MSYNC, becomes active.\n0 - Update of the Multi-Channel pattern is set\n1 - Update of the Multi-Channel pattern is not set"]
            #[inline(always)]
            pub fn mss(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Mcmf_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Mcmf_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Mcmf {
            #[inline(always)]
            fn default() -> Mcmf {
                <crate::RegValueT<Mcmf_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcpf_SPEC;
        impl crate::sealed::RegSpec for Mcpf_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Pattern Fault"]
        pub type Mcpf = crate::RegValueT<Mcpf_SPEC>;

        impl Mcpf {
            #[doc = "Multi-Channel Fault Value\nThis register contains the value that is going to be loaded into the Multi-Channel patter, MCP register, and fed consequently to the outputs, MOTIFx.MOUT\\[31:0\\].\nThis value is loaded into the MCP register whenever a fault is detected (via a wrong hall event or one of the MOTIFx.EWHEy pins) or whenever the software requests a pattern clear via the MCMC.MPC bitfield."]
            #[inline(always)]
            pub fn mcfv(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcpf_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcpf_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcpf {
            #[inline(always)]
            fn default() -> Mcpf {
                <crate::RegValueT<Mcpf_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mosc_SPEC;
        impl crate::sealed::RegSpec for Mosc_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Output Config"]
        pub type Mosc = crate::RegValueT<Mosc_SPEC>;

        impl Mosc {
            #[doc = "Pattern Update Event Output Node\nThis field selects to which output, the event signalizing that a Multi-Channel pattern update is enabled (MSS is set), is forward."]
            #[inline(always)]
            pub fn pun(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                mosc::Pun,
                mosc::Pun,
                Mosc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    mosc::Pun,
                    mosc::Pun,
                    Mosc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Update Sync Event Output Node\nThis field selects to which output, the event that is used to synchronize the Multi-Channel Pattern update has happened after MSYNC edge detected, is forward.\nSame coding description as the PUN field."]
            #[inline(always)]
            pub fn shn(
                self,
            ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Mosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0x7,1,0,u8,u8,Mosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start Event Output Node\nThis field selects to which output the event signalizing that the run bit was set is forward.\nSame coding description as the PUN field."]
            #[inline(always)]
            pub fn mstn(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Mosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Mosc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Mosc {
            #[inline(always)]
            fn default() -> Mosc {
                <crate::RegValueT<Mosc_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod mosc {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Pun_SPEC;
            pub type Pun = crate::EnumBitfieldStruct<u8, Pun_SPEC>;
            impl Pun {
                #[doc = "Signal is not forward to any output"]
                pub const NO_FWD: Self = Self::new(0);

                #[doc = "Forward to MOTIFx.OUT0"]
                pub const FWD_0: Self = Self::new(1);

                #[doc = "Forward to MOTIFx.OUT1"]
                pub const FWD_1: Self = Self::new(2);

                #[doc = "Forward to MOTIFx.OUT2"]
                pub const FWD_2: Self = Self::new(3);

                #[doc = "Forward to MOTIFx.OUT3"]
                pub const FWD_3: Self = Self::new(4);

                #[doc = "Forward to MOTIFx.OUT4"]
                pub const FWD_4: Self = Self::new(5);

                #[doc = "Forward to MOTIFx.OUT5"]
                pub const FWD_5: Self = Self::new(6);

                #[doc = "Forward to MOTIFx.OUT6"]
                pub const FWD_6: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Qdc_SPEC;
        impl crate::sealed::RegSpec for Qdc_SPEC {
            type DataType = u32;
        }

        #[doc = "Quadrature Decoder Configuration"]
        pub type Qdc = crate::RegValueT<Qdc_SPEC>;

        impl Qdc {
            #[doc = "Phase A Level selector\n0 - Phase A is active HIGH\n1 - Phase A is active LOW"]
            #[inline(always)]
            pub fn pals(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Qdc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Qdc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Phase B Level selector\n0 - Phase B is active HIGH\n1 - Phase B is active LOW"]
            #[inline(always)]
            pub fn pbls(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Qdc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Qdc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Phase signals swap\n0 - Phase A is the leading signal for clockwise rotation\n1 - Phase B is the leading signal for clockwise rotation"]
            #[inline(always)]
            pub fn phs(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Qdc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Qdc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Index Signal Level selector\n0 - Index signal is active HIGH\n1 - Index signal is active LOW"]
            #[inline(always)]
            pub fn inds(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Qdc_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Qdc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Index Marker generations control\nThis field controls the generation of the index marker that is linked PRGINDX event."]
            #[inline(always)]
            pub fn icm(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                qdc::Icm,
                qdc::Icm,
                Qdc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    qdc::Icm,
                    qdc::Icm,
                    Qdc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Current rotation direction\n0 - Counterclockwise rotation\n1 - Clockwise rotation"]
            #[inline(always)]
            pub fn dval(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Qdc_SPEC, crate::common::R> {
                crate::common::RegisterFieldBool::<8,1,0,Qdc_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Phase A Edge Mode\nNote: Selecting BOTH in one PHASE, implies that other PHASE should not be RISE/FALL. Selecting NONE in one PHASE, implies that other PHASE should not be NONE. Invalid combination can lead to unexpected behavior"]
            #[inline(always)]
            pub fn paem(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3,
                1,
                0,
                qdc::Paem,
                qdc::Paem,
                Qdc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3,
                    1,
                    0,
                    qdc::Paem,
                    qdc::Paem,
                    Qdc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Phase B Edge Mode\nNote: Selecting BOTH in one PHASE, implies that other PHASE should not be RISE/FALL. Selecting NONE in one PHASE, implies that other PHASE should not be NONE. Invalid combination can lead to unexpected behavior"]
            #[inline(always)]
            pub fn pbem(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x3,
                1,
                0,
                qdc::Pbem,
                qdc::Pbem,
                Qdc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    14,
                    0x3,
                    1,
                    0,
                    qdc::Pbem,
                    qdc::Pbem,
                    Qdc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Phase A or Clock Selector\nSelects which signal is used as Phase A signal if in Quadrature Decoder Mode or as Clock if in Direction Count Mode:"]
            #[inline(always)]
            pub fn pacs(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                qdc::Pacs,
                qdc::Pacs,
                Qdc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    qdc::Pacs,
                    qdc::Pacs,
                    Qdc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Phase B or Direction Selector\nSelects which signal is used as Phase B signal if in Quadrature Decoder Mode or as Direction if in Direction Count Mode:"]
            #[inline(always)]
            pub fn pbds(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x3,
                1,
                0,
                qdc::Pbds,
                qdc::Pbds,
                Qdc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x3,
                    1,
                    0,
                    qdc::Pbds,
                    qdc::Pbds,
                    Qdc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Index Selector\nSelects which signal is used as Index signal if in Quadrature Decoder Mode:"]
            #[inline(always)]
            pub fn ids(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x3,
                1,
                0,
                qdc::Ids,
                qdc::Ids,
                Qdc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x3,
                    1,
                    0,
                    qdc::Ids,
                    qdc::Ids,
                    Qdc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Qdc {
            #[inline(always)]
            fn default() -> Qdc {
                <crate::RegValueT<Qdc_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod qdc {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Icm_SPEC;
            pub type Icm = crate::EnumBitfieldStruct<u8, Icm_SPEC>;
            impl Icm {
                #[doc = "No index marker generation"]
                pub const NO_IDX: Self = Self::new(0);

                #[doc = "Only first index occurrence generated"]
                pub const _1_ST_IDX: Self = Self::new(1);

                #[doc = "All index occurrences generated"]
                pub const ALL_IDX: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RSVD_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Paem_SPEC;
            pub type Paem = crate::EnumBitfieldStruct<u8, Paem_SPEC>;
            impl Paem {
                #[doc = "clock is decoded on rising and falling edges of the Phase A signal"]
                pub const BOTH: Self = Self::new(0);

                #[doc = "clock is decoded on rising edge of the Phase A signal"]
                pub const RISE: Self = Self::new(1);

                #[doc = "clock is decoded on falling edge of the Phase A signal"]
                pub const FALL: Self = Self::new(2);

                #[doc = "Clock is not decoded for PHASE A"]
                pub const NONE: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Pbem_SPEC;
            pub type Pbem = crate::EnumBitfieldStruct<u8, Pbem_SPEC>;
            impl Pbem {
                #[doc = "clock is decoded on rising and falling edges of the Phase B signal"]
                pub const BOTH: Self = Self::new(0);

                #[doc = "clock is decoded on rising edge of the Phase B signal"]
                pub const RISE: Self = Self::new(1);

                #[doc = "clock is decoded on falling edge of the Phase B signal"]
                pub const FALL: Self = Self::new(2);

                #[doc = "Clock is not decoded for PHASE B"]
                pub const NONE: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Pacs_SPEC;
            pub type Pacs = crate::EnumBitfieldStruct<u8, Pacs_SPEC>;
            impl Pacs {
                #[doc = "Disabled"]
                pub const DISABLE: Self = Self::new(0);

                #[doc = "POSI0"]
                pub const POSI_0: Self = Self::new(1);

                #[doc = "POSI1"]
                pub const POSI_1: Self = Self::new(2);

                #[doc = "POSI2"]
                pub const POSI_2: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Pbds_SPEC;
            pub type Pbds = crate::EnumBitfieldStruct<u8, Pbds_SPEC>;
            impl Pbds {
                #[doc = "Disabled"]
                pub const DISABLE: Self = Self::new(0);

                #[doc = "POSI0"]
                pub const POSI_0: Self = Self::new(1);

                #[doc = "POSI1"]
                pub const POSI_1: Self = Self::new(2);

                #[doc = "POSI2"]
                pub const POSI_2: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ids_SPEC;
            pub type Ids = crate::EnumBitfieldStruct<u8, Ids_SPEC>;
            impl Ids {
                #[doc = "Disabled"]
                pub const DISABLE: Self = Self::new(0);

                #[doc = "POSI0"]
                pub const POSI_0: Self = Self::new(1);

                #[doc = "POSI1"]
                pub const POSI_1: Self = Self::new(2);

                #[doc = "POSI2"]
                pub const POSI_2: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Qosc_SPEC;
        impl crate::sealed::RegSpec for Qosc_SPEC {
            type DataType = u32;
        }

        #[doc = "Quadrature Output Config"]
        pub type Qosc = crate::RegValueT<Qosc_SPEC>;

        impl Qosc {
            #[doc = "Quadrature Clock Event Output Node\nThis field selects to which output, the quadrature clock (QCLK) event, is forward."]
            #[inline(always)]
            pub fn qcn(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7,
                1,
                0,
                qosc::Qcn,
                qosc::Qcn,
                Qosc_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7,
                    1,
                    0,
                    qosc::Qcn,
                    qosc::Qcn,
                    Qosc_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Direction Event Output Node\nThis field selects to which output, the direction signal (QDIR), is forward.\nSame coding description as the QCN field."]
            #[inline(always)]
            pub fn don(
                self,
            ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Qosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0x7,1,0,u8,u8,Qosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Period Clock Event Output Node\nThis field selects to which output, the period clock (PCLK) event, is forward.\nSame coding description as the QCN field."]
            #[inline(always)]
            pub fn pcn(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Qosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Qosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Clear/Capture Event Output Node\nThis field selects to which output the event signalizing that an index/zero marker was detected, is forward. This can be used as a capture or clear function for a timer, to measure time between index events. internal prgindx\nSame coding description as the QCN field."]
            #[inline(always)]
            pub fn ccn(
                self,
            ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Qosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<12,0x7,1,0,u8,u8,Qosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Index Event Output Node\nThis field selects to which output the event signalizing that an index/zero marker was detected, is forward. This event is only generated when the index input has been detected and the rotation direction did not change (between two index occurrences). internal indx\nSame coding description as the QCN field."]
            #[inline(always)]
            pub fn ixn(
                self,
            ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Qosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0x7,1,0,u8,u8,Qosc_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Start Event Output Node\nThis field selects to which output the event signalizing that the run bit was set is forward.\nSame coding description as the QCN field."]
            #[inline(always)]
            pub fn qstn(
                self,
            ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, Qosc_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<20,0x7,1,0,u8,u8,Qosc_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Qosc {
            #[inline(always)]
            fn default() -> Qosc {
                <crate::RegValueT<Qosc_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod qosc {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Qcn_SPEC;
            pub type Qcn = crate::EnumBitfieldStruct<u8, Qcn_SPEC>;
            impl Qcn {
                #[doc = "Signal is not forward to any output"]
                pub const NO_FWD: Self = Self::new(0);

                #[doc = "Forward to MOTIFx.OUT0"]
                pub const FWD_0: Self = Self::new(1);

                #[doc = "Forward to MOTIFx.OUT1"]
                pub const FWD_1: Self = Self::new(2);

                #[doc = "Forward to MOTIFx.OUT2"]
                pub const FWD_2: Self = Self::new(3);

                #[doc = "Forward to MOTIFx.OUT3"]
                pub const FWD_3: Self = Self::new(4);

                #[doc = "Forward to MOTIFx.OUT4"]
                pub const FWD_4: Self = Self::new(5);

                #[doc = "Forward to MOTIFx.OUT5"]
                pub const FWD_5: Self = Self::new(6);

                #[doc = "Forward to MOTIFx.OUT6"]
                pub const FWD_6: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcmec_SPEC;
        impl crate::sealed::RegSpec for Mcmec_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Extra Config"]
        pub type Mcmec = crate::RegValueT<Mcmec_SPEC>;

        impl Mcmec {
            #[doc = "Multi-Channel Mode Sync Bypass\nSetting this bitfield to 1 will dictate that whenever the MCMF.MSS bitfield is 1, a pattern update will occur immediately (without waiting for the sync signal - MOTIFx.MSYNC).\n0 - Update of the Multi-Channel pattern is only done after the sync signal is detected - MOTIFx.MSYNC.\n1 - Update of the Multi-Channel pattern is done immediately after the MCMF.MSS field is set."]
            #[inline(always)]
            pub fn msbp(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Mcmec_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Mcmec_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel Pattern Enable Delay Bypass\nSetting this bitfield to 1 will bypass the delay between a Correct Hall Event and the enable of the Multi-Channel Patter update.\n0 - Enable of the Multi-Channel Pattern update is only done after the external SET signal is detected - MOTIFx.MSET.\n1 - Enable of the Multi-Channel Pattern update is done immediately after a Correct Hall Event is detected - only valid when PCONF.MCUE is 0."]
            #[inline(always)]
            pub fn mebp(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Mcmec_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Mcmec_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel Fault Clear Enable\nSetting this bitfield to 1 will enable a clear of the Multi-Channel pattern, whenever a Hall Fault Event is detected. The Multi-Channel pattern will be cleared with the value programmed in the MCFV field.\n0 - Multi-Channel pattern clear with Hall Fault Event disabled.\n1 - Multi-Channel pattern clear with Hall Fault Event enabled."]
            #[inline(always)]
            pub fn mfce(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Mcmec_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Mcmec_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Mcmec {
            #[inline(always)]
            fn default() -> Mcmec {
                <crate::RegValueT<Mcmec_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Pflg_SPEC;
        impl crate::sealed::RegSpec for Pflg_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF interrupt status"]
        pub type Pflg = crate::RegValueT<Pflg_SPEC>;

        impl Pflg {
            #[doc = "Correct Hall Event Status\n0 - Correct Hall Event not detected\n1 - Correct Hall Event detected"]
            #[inline(always)]
            pub fn ches(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Wrong Hall Event Status\n0 - Wrong Hall Event not detected\n1 - Wrong Hall Event detected"]
            #[inline(always)]
            pub fn whes(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Hall Inputs Update Status\n0 - Transition on the Hall Inputs not detected\n1 - Transition on the Hall Inputs detected"]
            #[inline(always)]
            pub fn hies(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Multi-Channel pattern shadow transfer status\n0 - Shadow transfer not done\n1 - Shadow transfer done"]
            #[inline(always)]
            pub fn msts(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quadrature Index Status\n0 - Index event not detected\n1 - Index event detected"]
            #[inline(always)]
            pub fn indxs(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quadrature Phase Error Status\n0 - Phase Error event not detected\n1 - Phase Error event detected"]
            #[inline(always)]
            pub fn errs(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quadrature CLK Status\n0 - Quadrature clock not generated\n1 - Quadrature clock generated"]
            #[inline(always)]
            pub fn cnts(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quadrature Direction Change\n0 - Change on direction not detected\n1 - Change on direction detected"]
            #[inline(always)]
            pub fn dirs(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quadrature Period Clk Status\n0 - Period clock not generated\n1 - Period clock generated"]
            #[inline(always)]
            pub fn pclks(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Current Pattern Match Status\n0 - Equality between Sampled Hall input values and Current Pattern value not detected.\n1 - Equality between Sampled Hall input values and Current Pattern value detected."]
            #[inline(always)]
            pub fn cpes(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Previous Pattern Match Status\n0 - Equality between Sampled Hall input values and Previous Pattern value not detected.\n1 - Equality between Sampled Hall input values and Previous Pattern value detected."]
            #[inline(always)]
            pub fn ppes(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Pflg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,Pflg_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Pflg {
            #[inline(always)]
            fn default() -> Pflg {
                <crate::RegValueT<Pflg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Pflge_SPEC;
        impl crate::sealed::RegSpec for Pflge_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF interrupt enable"]
        pub type Pflge = crate::RegValueT<Pflge_SPEC>;

        impl Pflge {
            #[doc = "Correct Hall Event Enable\n0 - Correct Hall Event interrupt disabled\n1 - Correct Hall Event interrupt enabled"]
            #[inline(always)]
            pub fn eche(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Wrong Hall Event Enable\n0 - Wrong Hall Event interrupt disabled\n1 - Wrong Hall Event interrupt enabled"]
            #[inline(always)]
            pub fn ewhe(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Hall Input Update Enable\n0 - Update of the Hall Inputs interrupt is disabled\n1 - Update of the Hall Inputs interrupt is enabled"]
            #[inline(always)]
            pub fn ehie(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel pattern shadow transfer enable\n0 - Shadow transfer event interrupt disabled\n1 - Shadow transfer event interrupt enabled"]
            #[inline(always)]
            pub fn emst(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Index Event Enable\n0 - Index event interrupt disabled\n1 - Index event interrupt enabled"]
            #[inline(always)]
            pub fn eindx(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Phase Error Enable\n0 - Phase error event interrupt disabled\n1 - Phase error event interrupt enabled"]
            #[inline(always)]
            pub fn eerr(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature CLK interrupt Enable\n0 - Quadrature CLK event interrupt disabled\n1 - Quadrature CLK event interrupt enabled"]
            #[inline(always)]
            pub fn ecnt(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature direction change interrupt Enable\n0 - Direction change event interrupt disabled\n1 - Direction change event interrupt enabled"]
            #[inline(always)]
            pub fn edir(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Period CLK interrupt Enable\n0 - Quadrature Period CLK event interrupt disabled\n1 - Quadrature Period CLK event interrupt enabled"]
            #[inline(always)]
            pub fn epclk(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Current Pattern Match interrupt Enable\n0 - Current Pattern Match event interrupt disabled\n1 - Current Pattern Match event interrupt enabled"]
            #[inline(always)]
            pub fn ecpe(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Previous Pattern Match interrupt Enable\n0 - Previous Pattern Match event interrupt disabled\n1 - Previous Pattern Match event interrupt enabled"]
            #[inline(always)]
            pub fn eppe(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Correct Hall Event Service Request Selector\n0 - Correct Hall Event interrupt forward to MOTIFx.SR0\n1 - Correct Hall Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn chesel(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Wrong Hall Event Service Request Selector\n0 - Wrong Hall Event interrupt forward to MOTIFx.SR0\n1 - Wrong Hall Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn whesel(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Hall Inputs Update Event Service Request Selector\n0 - Hall Inputs Update Event interrupt forward to MOTIFx.SR0\n1 - Hall Inputs Update Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn hiesel(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Multi-Channel pattern Update Event Service Request Selector\n0 - Multi-Channel pattern Update Event interrupt forward to MOTIFx.SR0\n1 - Multi-Channel pattern Update Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn mstsel(
                self,
            ) -> crate::common::RegisterFieldBool<20, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<20,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Index Event Service Request Selector\n0 - Quadrature Index Event interrupt forward to MOTIFx.SR0\n1 - Quadrature Index Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn indsel(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Phase Error Event Service Request Selector\n0 - Quadrature Phase error Event interrupt forward to MOTIFx.SR0\n1 - Quadrature Phase error Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn errsel(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Clock Event Service Request Selector\n0 - Quadrature Clock Event interrupt forward to MOTIFx.SR0\n1 - Quadrature Clock Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn cntsel(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Direction Update Event Service Request Selector\n0 - Quadrature Direction Update Event interrupt forward to MOTIFx.SR0\n1 - Quadrature Direction Update Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn dirsel(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Quadrature Period clock Event Service Request Selector\n0 - Quadrature Period clock Event interrupt forward to MOTIFx.SR0\n1 - Quadrature Period clock Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn pclsel(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Current Pattern Match Event Service Request Selector\n0 - Current Pattern Match Event interrupt forward to MOTIFx.SR0\n1 - Current Pattern Match Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn cpsel(
                self,
            ) -> crate::common::RegisterFieldBool<29, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<29,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Previous Pattern Match Event Service Request Selector\n0 - Previous Pattern Match Event interrupt forward to MOTIFx.SR0\n1 - Previous Pattern Match Event interrupt forward to MOTIFx.SR1"]
            #[inline(always)]
            pub fn ppsel(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Pflge_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,Pflge_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Pflge {
            #[inline(always)]
            fn default() -> Pflge {
                <crate::RegValueT<Pflge_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Spflg_SPEC;
        impl crate::sealed::RegSpec for Spflg_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt set register"]
        pub type Spflg = crate::RegValueT<Spflg_SPEC>;

        impl Spflg {
            #[doc = "Correct Hall Event flag set\nWriting a 1 to this field sets the PFLG.CHES bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn sche(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<0,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Wrong Hall Event flag set\nWriting a 1 to this field sets the PFLG.WHES bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn swhe(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<1,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Hall Inputs Update Event flag set\nWriting a 1 to this field sets the PFLG.HIES bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn shie(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<2,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Multi-Channel Pattern shadow transfer flag set\nWriting a 1 to this field sets the PFLG.MSTS bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn smst(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<4,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature Index flag set\nWriting a 1 to this field sets the PFLG.INDXS bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn sindx(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<8,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature Phase Error flag set\nWriting a 1 to this field sets the PFLG.ERRS bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn serr(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<9,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature CLK flag set\nWriting a 1 to this field sets the PFLG.CNTS bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn scnt(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<10,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature Direction flag set\nWriting a 1 to this field sets the PFLG.DIRS bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn sdir(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<11,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature period clock flag set\nWriting a 1 to this field sets the PFLG.PCLKS bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn spclk(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<12,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Current Pattern Match flag set\nWriting a 1 to this field sets the PFLG.CPES bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn scp(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<13,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Previous Pattern Match flag set\nWriting a 1B to this field sets the PFLG.PPES bit field. An interrupt pulse is generated.\nA read always returns 0."]
            #[inline(always)]
            pub fn spp(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Spflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<14,1,0,Spflg_SPEC,crate::common::W>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Spflg {
            #[inline(always)]
            fn default() -> Spflg {
                <crate::RegValueT<Spflg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Rpflg_SPEC;
        impl crate::sealed::RegSpec for Rpflg_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt clear register"]
        pub type Rpflg = crate::RegValueT<Rpflg_SPEC>;

        impl Rpflg {
            #[doc = "Correct Hall Event flag clear\nWriting a 1 to this field clears the PFLG.CHES bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rche(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<0,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Wrong Hall Event flag clear\nWriting a 1 to this field clears the PFLG.WHES bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rwhe(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<1,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Hall Inputs Update Event flag clear\nWriting a 1 to this field clears the PFLG.HIES bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rhie(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<2,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Multi-Channel Pattern shadow transfer flag clear\nWriting a 1 to this field clears the PFLG.MSTS bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rmst(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<4,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature Index flag clear\nWriting a 1 to this field clears the PFLG.INDXS bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rindx(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<8,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature Phase Error flag clear\nWriting a 1 to this field clears the PFLG.ERRS bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rerr(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<9,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature CLK flag clear\nWriting a 1 to this field clears the PFLG.CNTS bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rcnt(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<10,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature Direction flag clear\nWriting a 1 to this field clears the PFLG.DIRS bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rdir(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<11,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Quadrature period clock flag clear\nWriting a 1 to this field clears the PFLG.PCLKS bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rpclk(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<12,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Current Pattern Match flag clear\nWriting a 1 to this field clears the PFLG.CPES bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rcp(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<13,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }

            #[doc = "Previous Pattern Match flag clear\nWriting a 1 to this field clears the PFLG.PPES bit field.\nA read always returns 0."]
            #[inline(always)]
            pub fn rpp(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Rpflg_SPEC, crate::common::W>
            {
                crate::common::RegisterFieldBool::<14,1,0,Rpflg_SPEC,crate::common::W>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Rpflg {
            #[inline(always)]
            fn default() -> Rpflg {
                <crate::RegValueT<Rpflg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcsm1_SPEC;
        impl crate::sealed::RegSpec for Mcsm1_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT1"]
        pub type Mcsm1 = crate::RegValueT<Mcsm1_SPEC>;

        impl Mcsm1 {
            #[doc = "Multi-Channel LUT 1\nif MLUTEN=0 this bitfield is not used\nif MLUTEN=1 this field contains the Multi-Channel Pattern stored in Look-up table position 1. If Multi-Channel pattern transfer is triggered and MLUT1 is selected, this value is passed into the field MCM.MCMP\\[31:0\\]"]
            #[inline(always)]
            pub fn mlut1(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcsm1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcsm1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcsm1 {
            #[inline(always)]
            fn default() -> Mcsm1 {
                <crate::RegValueT<Mcsm1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcsm2_SPEC;
        impl crate::sealed::RegSpec for Mcsm2_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT2"]
        pub type Mcsm2 = crate::RegValueT<Mcsm2_SPEC>;

        impl Mcsm2 {
            #[doc = "Multi-Channel LUT 2\nif MLUTEN=0 this bitfield is not used\nif MLUTEN=1 this field contains the Multi-Channel Pattern stored in Look-up table position 2. If Multi-Channel pattern transfer is triggered and MLUT2 is selected, this value is passed into the field MCM.MCMP\\[31:0\\]"]
            #[inline(always)]
            pub fn mlut2(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcsm2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcsm2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcsm2 {
            #[inline(always)]
            fn default() -> Mcsm2 {
                <crate::RegValueT<Mcsm2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcsm3_SPEC;
        impl crate::sealed::RegSpec for Mcsm3_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT3"]
        pub type Mcsm3 = crate::RegValueT<Mcsm3_SPEC>;

        impl Mcsm3 {
            #[doc = "Multi-Channel LUT 3\nif MLUTEN=0 this bitfield is not used\nif MLUTEN=1 this field contains the Multi-Channel Pattern stored in Look-up table position 3. If Multi-Channel pattern transfer is triggered and MLUT3 is selected, this value is passed into the field MCM.MCMP\\[31:0\\]"]
            #[inline(always)]
            pub fn mlut3(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcsm3_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcsm3_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcsm3 {
            #[inline(always)]
            fn default() -> Mcsm3 {
                <crate::RegValueT<Mcsm3_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcsm4_SPEC;
        impl crate::sealed::RegSpec for Mcsm4_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT4"]
        pub type Mcsm4 = crate::RegValueT<Mcsm4_SPEC>;

        impl Mcsm4 {
            #[doc = "Multi-Channel LUT 4\nif MLUTEN=0 this bitfield is not used\nif MLUTEN=1 this field contains the Multi-Channel Pattern stored in Look-up table position 4. If Multi-Channel pattern transfer is triggered and MLUT4 is selected, this value is passed into the field MCM.MCMP\\[31:0\\]"]
            #[inline(always)]
            pub fn mlut4(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcsm4_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcsm4_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcsm4 {
            #[inline(always)]
            fn default() -> Mcsm4 {
                <crate::RegValueT<Mcsm4_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mcsm5_SPEC;
        impl crate::sealed::RegSpec for Mcsm5_SPEC {
            type DataType = u32;
        }

        #[doc = "Multi-Channel Mode shadow pattern LUT5"]
        pub type Mcsm5 = crate::RegValueT<Mcsm5_SPEC>;

        impl Mcsm5 {
            #[doc = "Multi-Channel LUT 5\nif MLUTEN=0 this bitfield is not used\nif MLUTEN=1 this field contains the Multi-Channel Pattern stored in Look-up table position 5. If Multi-Channel pattern transfer is triggered and MLUT5 is selected, this value is passed into the field MCM.MCMP\\[31:0\\]"]
            #[inline(always)]
            pub fn mlut5(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Mcsm5_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mcsm5_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mcsm5 {
            #[inline(always)]
            fn default() -> Mcsm5 {
                <crate::RegValueT<Mcsm5_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Clut_SPEC;
        impl crate::sealed::RegSpec for Clut_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Mode LUT config"]
        pub type Clut = crate::RegValueT<Clut_SPEC>;

        impl Clut {
            #[doc = "HALL LUT enable\nSetting this bitfield to 1, will enable the usage of the Hall Look-up table.\n0 - Hall LUT disabled, HCPS, HEPS, HPPS are used. HLUT3, HLUT4,HLUT5 not used.\n1 - Hall LUT enabled, HCPS, HEPS, HPPS, HLUT3, HLUT4,HLUT5 works as data container for the LUT. Every time that a correct hall event occurs the LUT provides new values to HALP register"]
            #[inline(always)]
            pub fn luten(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Clut_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Clut_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Clut {
            #[inline(always)]
            fn default() -> Clut {
                <crate::RegValueT<Clut_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Slut_SPEC;
        impl crate::sealed::RegSpec for Slut_SPEC {
            type DataType = u32;
        }

        #[doc = "Hall Mode LUT status"]
        pub type Slut = crate::RegValueT<Slut_SPEC>;

        impl Slut {
            #[doc = "HALL LUT Pointer status\nThis field contains the pointer address to HALL LUT current pattern. LUTEN must be set, if  LUTEN is 0, this bitfield is always 0. Valid values are 0,1,2,3,4,5. Invalid values 6,7"]
            #[inline(always)]
            pub fn ptr(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Slut_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Slut_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Slut {
            #[inline(always)]
            fn default() -> Slut {
                <crate::RegValueT<Slut_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Pdbg_SPEC;
        impl crate::sealed::RegSpec for Pdbg_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF Debug Register"]
        pub type Pdbg = crate::RegValueT<Pdbg_SPEC>;

        impl Pdbg {
            #[doc = "Quadrature Decoder Current state\nThis field stores the current state of the quadrature decoder state machine. The ready indicates that the state machine has processed the first values present at the MOTIF inputs (this may not be immediate due to the propgation time of the low pass filters - if enabled).\nQCSV\\[0\\] - Phase B\nQCSV\\[1\\] - Phase A\nQCSV\\[2\\] - ready"]
            #[inline(always)]
            pub fn qcsv(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Quadrature Decoder Previous state\nThis field stores the previous state of the quadrature decoder state machine. The ready indicates that the state machine has processed the first values present at the MOTIF inputs (this may not be immediate due to the propgation time of the low pass filters - if enabled).\nQPSV\\[0\\] - Phase B\nQPSV\\[1\\] - Phase A\nQPSV\\[2\\] - ready"]
            #[inline(always)]
            pub fn qpsv(
                self,
            ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<3,0x7,1,0,u8,u8,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Current Index Value"]
            #[inline(always)]
            pub fn ival(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Hall Current Sampled Pattern\nHSP\\[0\\] - Hall Input 1\nHSP\\[1\\] - Hall Input 2\nHSP\\[2\\] - Hall Input 3"]
            #[inline(always)]
            pub fn hsp(
                self,
            ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<8,0x7,1,0,u8,u8,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Low Pass filter 0 valid state\n0 - Low pass filter has not output valid data\n1 - Low pass filter has output valid data"]
            #[inline(always)]
            pub fn lpf0v(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Low Pass filter 1 valid state\n0 - Low pass filter has not output valid data\n1 - Low pass filter has output valid data"]
            #[inline(always)]
            pub fn lpf1v(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Low Pass filter 2 valid state\n0 - Low pass filter has not output valid data\n1 - Low pass filter has output valid data"]
            #[inline(always)]
            pub fn lpf2v(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, Pdbg_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,Pdbg_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Pdbg {
            #[inline(always)]
            fn default() -> Pdbg {
                <crate::RegValueT<Pdbg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Plp0S_SPEC;
        impl crate::sealed::RegSpec for Plp0S_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF Low Pass 0 Status"]
        pub type Plp0S = crate::RegValueT<Plp0S_SPEC>;

        impl Plp0S {
            #[doc = "Actual count of the Low Pass Filter"]
            #[inline(always)]
            pub fn lpp0(
                self,
            ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Plp0S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Plp0S_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Plp0S {
            #[inline(always)]
            fn default() -> Plp0S {
                <crate::RegValueT<Plp0S_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Plp1S_SPEC;
        impl crate::sealed::RegSpec for Plp1S_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF Low Pass 1 Status"]
        pub type Plp1S = crate::RegValueT<Plp1S_SPEC>;

        impl Plp1S {
            #[doc = "Actual count of the Low Pass Filter"]
            #[inline(always)]
            pub fn lpp1(
                self,
            ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Plp1S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Plp1S_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Plp1S {
            #[inline(always)]
            fn default() -> Plp1S {
                <crate::RegValueT<Plp1S_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Plp2S_SPEC;
        impl crate::sealed::RegSpec for Plp2S_SPEC {
            type DataType = u32;
        }

        #[doc = "MOTIF Low Pass 2 Status"]
        pub type Plp2S = crate::RegValueT<Plp2S_SPEC>;

        impl Plp2S {
            #[doc = "Actual count of the Low Pass Filter"]
            #[inline(always)]
            pub fn lpp2(
                self,
            ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Plp2S_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Plp2S_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Plp2S {
            #[inline(always)]
            fn default() -> Plp2S {
                <crate::RegValueT<Plp2S_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}
