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
#[doc = r"Timer/Counter/PWM"]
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
    ) -> &'static crate::common::ClusterRegisterArray<crate::tcpwm::_Grp, 2, 0x8000> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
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
    ) -> &'static crate::common::ClusterRegisterArray<crate::tcpwm::grp::_Cnt, 24, 0x80> {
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
            #[doc = "N/A"]
            #[inline(always)]
            pub fn auto_reload_cc0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn auto_reload_cc1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn auto_reload_period(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn auto_reload_line_sel(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cc0_match_up_en(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cc0_match_down_en(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cc1_match_up_en(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn cc1_match_down_en(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn pwm_imm_kill(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn pwm_stop_on_kill(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn pwm_sync_kill(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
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

            #[doc = "N/A"]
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

            #[doc = "N/A"]
            #[inline(always)]
            pub fn one_shot(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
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

            #[doc = "N/A"]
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

            #[doc = "N/A"]
            #[inline(always)]
            pub fn dbg_freeze_en(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Ctrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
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
                #[doc = "The behavior is the same is in previous mxtcpwm (version 1)."]
                pub const Z: Self = Self::new(0);

                #[doc = "When the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are driven by the TCPWM.\nWhen the counter is disabled or stopped upon a stop event the PWM outputs are retained (keep their previous levels). \nWhile the counter is disabled or stopped the PWM outputs can be changed via LINE_SEL (when parameter GRP_SMC_PRESENT = 1)."]
                pub const RETAIN: Self = Self::new(1);

                #[doc = "When the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are driven by the TCPWM. \nWhen the counter is disabled or stopped upon a stop event the PWM output \'line_out\' is driven as a fixed \'0\' and the PWM output \'line_compl_out\' is driven as a fixed \'1\'."]
                pub const L: Self = Self::new(2);

                #[doc = "When the counter is disabled the PWM outputs \'line_out\' and \'line_compl_out\' are driven by the TCPWM. \nWhen the counter is disabled or stopped upon a stop event the PWM output \'line_out\' is driven as a fixed \'1\' and the PWM output \'line_compl_out\' is driven as a fixed \'0\'."]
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
            pub struct Mode_SPEC;
            pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
            impl Mode {
                #[doc = "Timer mode"]
                pub const TIMER: Self = Self::new(0);

                #[doc = "N/A"]
                pub const RSVD_1: Self = Self::new(1);

                #[doc = "Capture mode"]
                pub const CAPTURE: Self = Self::new(2);

                #[doc = "Quadrature mode"]
                pub const QUAD: Self = Self::new(3);

                #[doc = "Pulse width modulation (PWM) mode"]
                pub const PWM: Self = Self::new(4);

                #[doc = "PWM with deadtime insertion mode"]
                pub const PWM_DT: Self = Self::new(5);

                #[doc = "Pseudo random pulse width modulation"]
                pub const PWM_PR: Self = Self::new(6);

                #[doc = "Shift register mode."]
                pub const SR: Self = Self::new(7);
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

            #[doc = "When \'0\', the counter is NOT running. When \'1\', the counter is running. \n\nThis field is used to indicate that the counter is running after a start/reload event and that the counter is stopped after a stop event.\nWhen a running counter operation is paused in debug state (see CTRL.DBG_PAUSE) then the RUNNING bit is still \'1\'."]
            #[inline(always)]
            pub fn running(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Generic 8-bit counter field. In PWM_DT mode, this counter is used for dead time insertion (8bit dead time counter or low byte of 16-bit dead time counter). \nIn all other modes, this counter is used for pre-scaling the selected counter clock. PWM_DT mode can NOT use prescaled clock functionality."]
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
            #[doc = "In CAPTURE mode, captures the counter value. In other modes, compared to counter value."]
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
            #[doc = "Additional buffer for counter CC register."]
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
            #[doc = "In CAPTURE mode, captures the counter value. In other modes, compared to counter value."]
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
            #[doc = "Additional buffer for counter CC1 register."]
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
            #[doc = "Period value: upper value of the counter. When the counter should count for n cycles, this field should be set to n-1."]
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
            #[doc = "Additional buffer for counter PERIOD register.\n\nIn PWM_PR mode PEROD_BUFF defines the LFSR polynomial. Each bit represents a tap of the shift register which can be feed back to the MSB via an XOR tree. \nExamples for GRP_CNT_WIDTH = 16: \n- Maximum length 16bit LFSR\n  - polynomial x^16 + x^14 + x^13 + x^11 + 1\n  - taps 0,2,3,5 -> PERIOD = 0x002d\n  - period is 2^16-1 = 65535 cycles\n- Maximum length 8bit LFSR: \n  - polynomial x^8 + x^6 + x^5 + x^4 + 1\n  - taps 8,10,11,12 (realized in 8 MSBs of 16bit LFSR)\n  - period is 2^8-1 = 255 cycles\n\nIn SR mode PERIOD_BUFF defines which tap of the shift register generates the PWM output signals. For a delay of n cycles (from capture event to PWM output) the bit CNT_WIDTH-n should be set to \'1\'. For a shift register function only one tap should be use, i.e. a one-hot value must be written to PERIOD_BUFF. If multiple bits in PERIOD_BUFF are set then the taps are XOR combined."]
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
            #[doc = "Selects the source for the output signal \'line_out\'. Default setting is the PWM signal \'line\'. Other settings are useful for Stepper Motor Control.\nThis field has a function in PWM and PWM_PR modes only.\n\nNote: The output signal of this selection can be further modified by the stop / kill logic and line_out polarity setting (CTRL.QUAD_ENCODING_MODE\\[0\\])."]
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

            #[doc = "Selects the source for the output signal \'line_compl_out\'. Default setting is the inverted PWM signal \'line\'. Other settings are useful for Stepper Motor Control.\nThis field has a function in PWM and PWM_PR modes only.\n\nNote: The output signal of this selection can be further modified by the stop / kill logic and line_compl_out polarity setting (CTRL.QUAD_ENCODING_MODE\\[1\\])."]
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

                #[doc = "N/A"]
                pub const RSVD_5: Self = Self::new(5);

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

                #[doc = "N/A"]
                pub const RSVD_5: Self = Self::new(5);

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
            #[doc = "Buffer for LINE_SEL.OUT_SEL.\nCan be exchanged with LINE_SEL.LINE_OUT_SEL on a terminal count event with an actively pending switch event.\n\nThis field has a function in PWM and PWM_PR modes only."]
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

            #[doc = "Buffer for LINE_SEL.COMPL.OUT_SEL.\nCan be exchanged with LINE_SEL.LINE_COMPL_OUT_SEL on a terminal count event with an actively pending switch event.\n\nThis field has a function in PWM and PWM_PR modes only."]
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
            #[doc = "In PWM_DT mode, this field is used to determine the low byte of the dead time before activating the PWM line output signal \'line_out\': amount of dead time cycles in the counter clock domain. \nIn all other modes, the lower 3 bits of this field determine pre-scaling of the selected counter clock.\n\nNote: This field determines the low byte of the 16-bit dead time before activating \'line_out\' when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8 bit wide and the same dead time specified by this DT_LINE_OUT_L field is used before activating \'line_out\' and \'line_compl_out\'."]
            #[inline(always)]
            pub fn dt_line_out_l(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Dt_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,Dt_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "In PWM_DT mode, this field is used to determine the high byte of the dead time before activating the PWM line output signal \'line_out\': amount of dead time cycles in the counter clock domain.\nIn all other modes, this field  has no effect.\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8 bit wide and the same dead time specified by field DT_LINE_OUT_L is used before activating \'line_out\' and \'line_compl_out\'."]
            #[inline(always)]
            pub fn dt_line_out_h(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Dt_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,Dt_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "In PWM_DT mode, this field is used to determine the dead time before activating the complementary PWM line output signal \'line_compl_out\': amount of dead time cycles in the counter clock domain. \nIn all other modes, this field  has no effect.\n\nNote: This field only exists when parameter GRP_AMC_PRESENT for advanced motor control is set to 1. Otherwise the dead time is only 8 bit wide and the same dead time specified by field DT_LINE_OUT_L is used before activating \'line_out\' and \'line_compl_out\'."]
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

            #[doc = "Selects one of the 256 input triggers as a count trigger. \nIn QUAD mode, this is the first phase (phi A). Default setting selects input trigger 1, which is always \'1\'.\n\nNote: In the modes: TIMER, CAPTURE, PWM, PWM_DT, and SR, If the counter is externally triggered ( COUNT_SEL > 1), an external trigger will be required for each TR_CMD to execute. For example, a write to TR_CMD.START will not start the counter until the trigger selected by COUNT_SEL asserts. The next trigger will increment the counter since the counter is now running. This goes for all TR_CMD fields."]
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

            #[doc = "Selects one of the 256 input triggers as a reload trigger. \nIn QUAD mode, this is the index or revolution pulse. In these modes, it will update the counter with 0x8000 (counter midpoint) or 0x0000 depending on the QUAD_RANGE_MODE."]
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

            #[doc = "Selects one of the 256 input triggers as a stop trigger. \nIn PWM, PWM_DT and PWM_PR modes, this is the kill trigger. In these modes, the kill trigger is used to either temporarily block the PWM outputs (PWM_STOP_ON_KILL is \'0\') or stop the functionality (PWM_STOP_ON_KILL is \'1\'). For the PWM and PWM_DT modes, the blocking of the output signals can be  asynchronous (STOP_EDGE should be NO_EDGE_DET) in which case the blocking is as long as the trigger is \'1\' or synchronous (STOP_EDGE should be RISING_EDGE) in which case it extends till the next terminal count event."]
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

                #[doc = "N/A"]
                pub const RSVD_6: Self = Self::new(6);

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

                #[doc = "N/A"]
                pub const RSVD_6: Self = Self::new(6);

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
    }
}
