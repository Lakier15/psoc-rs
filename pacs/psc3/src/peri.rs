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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Tue, 12 May 2026 17:21:48 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"Peripheral interconnect"]
unsafe impl ::core::marker::Send for super::Peri {}
unsafe impl ::core::marker::Sync for super::Peri {}
impl super::Peri {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Timeout control"]
    #[inline(always)]
    pub const fn timeout_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TimeoutCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TimeoutCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Trigger command"]
    #[inline(always)]
    pub const fn tr_cmd(&self) -> &'static crate::common::Reg<self::TrCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "Infrastructure clock force enable"]
    #[inline(always)]
    pub const fn infra_clk_force(
        &self,
    ) -> &'static crate::common::Reg<self::InfraClkForce_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::InfraClkForce_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8196usize),
            )
        }
    }

    #[doc = "Peripheral group structure"]
    #[inline(always)]
    pub fn gr(self) -> &'static crate::common::ClusterRegisterArray<crate::peri::_Gr, 6, 0x40> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x4000usize))
        }
    }

    #[doc = "Trigger group"]
    #[inline(always)]
    pub fn tr_gr(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::peri::_TrGr, 15, 0x400> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8000usize))
        }
    }

    #[doc = "Trigger 1-to-1 group"]
    #[inline(always)]
    pub fn tr_1to1_gr(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::peri::_Tr1To1Gr, 3, 0x400> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xc000usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TimeoutCtl_SPEC;
impl crate::sealed::RegSpec for TimeoutCtl_SPEC {
    type DataType = u32;
}

#[doc = "Timeout control"]
pub type TimeoutCtl = crate::RegValueT<TimeoutCtl_SPEC>;

impl TimeoutCtl {
    #[doc = "This field specifies a number of peripheral group root undivided (clk_group_root\\[i\\]) clock cycles. If an AHB-Lite bus transfer takes more than the specified number of cycles (timeout detection), the bus transfer is terminated with an AHB5 bus error and a timeout status is set. \'0x0000\'-\'0xfffe\': Number of peripheral group clock cycles. \'0xffff\': This value is the default/reset value and specifies that no timeout detection is performed: a bus transfer will never be terminated, and a interrupt will never be generated.\nNote that TIMEOUT_CTL.TIMEOUT\\[15:0\\] in clk_pclk0_root (clk_hf0) is used directly in peripheral group clock domain clk_group_root\\[i\\], even if clk_group_root\\[i\\] is async to clk_pclk0_root. This is on the assumption that this register is programmed once by SW, remain constant. Following SW programming restrictions apply to TIMEOUT_CTL.TIMEOUT\\[15:0\\]. SW should make sure that no other AHB transactions are initiated through PERI before programming this register. SW should make sure that write to TIMEOUT_CTL.TIMEOUT\\[15:0\\] is completed by doing a readback.\nNote that peripheral group-0 slaves are excluded from timeout (Refer Timeout section in mxsperi.1 BROS for more details)."]
    #[inline(always)]
    pub fn timeout(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TimeoutCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,TimeoutCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This field provides control for HW to reset the slave that is causing the timeout to occur.\n1 - no HW reset during timeout.\n0 - HW resets the corresponding slave during timeout.\nThis ensures the AHB bus not to be hung after a timeout has occurred. HW asserts the reset along with fault request (peri_gp\'i\'_mmio_timeout_vio_req) and holds it until fault acknowledge (mmio_peri_gp\'i\'_timeout_vio_ack) is received from centralized fault infrastructure.\nNote, SW needs to take care of the implication when clearing this bit when a HW reset has occurred as clearing this bit will cause HW reset de-assert.\nNote that peripheral group-0 slaves are excluded from timeout (Refer Timeout section in mxsperi.1 BROS for more details)."]
    #[inline(always)]
    pub fn hwrst_disable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TimeoutCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,TimeoutCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TimeoutCtl {
    #[inline(always)]
    fn default() -> TimeoutCtl {
        <crate::RegValueT<TimeoutCtl_SPEC> as RegisterValue<_>>::new(65535)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrCmd_SPEC;
impl crate::sealed::RegSpec for TrCmd_SPEC {
    type DataType = u32;
}

#[doc = "Trigger command"]
pub type TrCmd = crate::RegValueT<TrCmd_SPEC>;

impl TrCmd {
    #[doc = "Specifies the activated trigger when ACTIVATE is \'1\'. If the specified trigger is not present, the trigger activation has no effect."]
    #[inline(always)]
    pub fn tr_sel(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the trigger group:\n\'0\'-\'15\': trigger multiplexer groups.\n\'16\'-\'31\': trigger 1-to-1 groups."]
    #[inline(always)]
    pub fn group_sel(
        self,
    ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, TrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x1f,1,0,u8,u8,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if the activated  trigger is treated as a level sensitive or edge sensitive  trigger.\n\'0\': level sensitive. The trigger reflects TR_CMD.ACTIVATE.\n\'1\': edge sensitive trigger. The trigger is activated for two clk_peri cycles."]
    #[inline(always)]
    pub fn tr_edge(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, TrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29, 1, 0, TrCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies whether trigger activation is for a specific input or output trigger of the trigger multiplexer. Activation of a specific input trigger, will result in activation of all output triggers that have the specific input trigger selected through their TR_CTL.TR_SEL  field. Activation of a specific output trigger, will result in activation of the specified TR_SEL output trigger only.\n\'0\': TR_SEL selection and trigger activation is for an input trigger to the trigger multiplexer.\n\'1\': TR_SEL selection and trigger activation is for an output trigger from the trigger multiplexer.\n\nNote: this field is not used for trigger 1-to-1 groups."]
    #[inline(always)]
    pub fn out_sel(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, TrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, TrCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW sets this field to \'1\' to activate (set to \'1\') a trigger as identified by TR_SEL, TR_EDGE and OUT_SEL. HW sets this field to \'0\' for edge sensitive triggers AFTER the selected trigger is activated for two clk_peri cycles.\n\nNote: when ACTIVATE is \'1\', SW should not modify the other register fields.\nSW MUST NOT set ACTIVATE bit to \'1\' while updating the other register bits simultaneously. At first the SW MUST update the other register bits as needed, and then set ACTIVATE to \'1\' with a new register write."]
    #[inline(always)]
    pub fn activate(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TrCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, TrCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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
pub struct InfraClkForce_SPEC;
impl crate::sealed::RegSpec for InfraClkForce_SPEC {
    type DataType = u32;
}

#[doc = "Infrastructure clock force enable"]
pub type InfraClkForce = crate::RegValueT<InfraClkForce_SPEC>;

impl InfraClkForce {
    #[doc = "Infrastructure clock force enable.\n0: Disabled\n1: Enabled"]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, InfraClkForce_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,InfraClkForce_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for InfraClkForce {
    #[inline(always)]
    fn default() -> InfraClkForce {
        <crate::RegValueT<InfraClkForce_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc = "Peripheral group structure"]
#[non_exhaustive]
pub struct _Gr;

#[doc = "Peripheral group structure"]
pub type Gr = &'static _Gr;

unsafe impl ::core::marker::Sync for _Gr {}
impl _Gr {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Clock control"]
    #[inline(always)]
    pub const fn clock_ctl(
        &self,
    ) -> &'static crate::common::Reg<gr::ClockCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<gr::ClockCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Slave control"]
    #[inline(always)]
    pub const fn sl_ctl(&self) -> &'static crate::common::Reg<gr::SlCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<gr::SlCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Slave control2"]
    #[inline(always)]
    pub const fn sl_ctl2(&self) -> &'static crate::common::Reg<gr::SlCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<gr::SlCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Slave control3"]
    #[inline(always)]
    pub const fn sl_ctl3(&self) -> &'static crate::common::Reg<gr::SlCtl3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<gr::SlCtl3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Slave wounding"]
    #[inline(always)]
    pub const fn sl_wound(
        &self,
    ) -> &'static crate::common::Reg<gr::SlWound_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<gr::SlWound_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }
}

unsafe impl AsPtr for _Gr {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod gr {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ClockCtl_SPEC;
    impl crate::sealed::RegSpec for ClockCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Clock control"]
    pub type ClockCtl = crate::RegValueT<ClockCtl_SPEC>;

    impl ClockCtl {
        #[doc = "Specifies a group clock divider (from the peripheral clock \'clk_peri\' to the group clock \'clk_group\\[1/2/3/4/5/...15\\]\'). Integer division by (1+INT8_DIV). Allows for integer divisions in the range \\[1, 256\\].\n\nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn int8_div(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, ClockCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ClockCtl {
        #[inline(always)]
        fn default() -> ClockCtl {
            <crate::RegValueT<ClockCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlCtl_SPEC;
    impl crate::sealed::RegSpec for SlCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave control"]
    pub type SlCtl = crate::RegValueT<SlCtl_SPEC>;

    impl SlCtl {
        #[doc = "Slave Enable. Each bit indicates whether the respective slave is enabled. If the slave is disabled, its clock is gated off (constant \'0\').\n\nNote: For peripheral group 0 slave 0,1, and 2 (the peripheral interconnect MMIO registers), this field is a constant \'1\' (SW: R): the slave can NOT be disabled.\nThe peripheral IP that drives the Q-Channel back to Clock Controllers need to ensure that it has clock (usually driven by Clk_hf1~N that is only available after CPU configures their roots in the SRSS) to provide back the Q-Channel handshake, if not the deadlock situation will procure. To avoid deadlock mentioned above, all IPs in all groups other than group-0 are disabled  (SL_CTL.ENABLED is set to \'0\') by default after POR (cold boot) (i.e. PERI HW hardcodes local parameter SL_CTL_DEFAULT to 32\'hFFFFFFFF for group-0 and to 32\'h00000000 for other groups (group-1 to group-15)).  Once CPU is up and running & Clk_hf1~N configured, CPU can enable them.\nThe SL_CTL.ENABLED are retained during DEEPSLEEP to avoid enabling configuration after wakeup."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SlCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SlCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SlCtl {
        #[inline(always)]
        fn default() -> SlCtl {
            <crate::RegValueT<SlCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlCtl2_SPEC;
    impl crate::sealed::RegSpec for SlCtl2_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave control2"]
    pub type SlCtl2 = crate::RegValueT<SlCtl2_SPEC>;

    impl SlCtl2 {
        #[doc = "Slave reset. Each bit indicates whether the respective slave is enabled. If the slave is under reset, its clock is gated off (constant \'0\') and its resets are activated.\n\nNote: For peripheral group 0 slave 0,1, and 2 (the peripheral interconnect MMIO registers), this field is a constant \'0\' (SW: R): the slave can NOT be in reset."]
        #[inline(always)]
        pub fn rst(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SlCtl2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SlCtl2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SlCtl2 {
        #[inline(always)]
        fn default() -> SlCtl2 {
            <crate::RegValueT<SlCtl2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlCtl3_SPEC;
    impl crate::sealed::RegSpec for SlCtl3_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave control3"]
    pub type SlCtl3 = crate::RegValueT<SlCtl3_SPEC>;

    impl SlCtl3 {
        #[doc = "Slave status to represent subsystem (SS) IP current power status. Each bit represents the respective IP power state (Note that separate mxsperi peripheral group should be defined for type4 peripheral, should not be mixed with type1/2/3 and same peripheral group can have multiple type4 peripherals)\n0 - indiacates IP is in OFF state.\n1 - indicates IP is in ON state.\nThis register exists only for peripheral group with type4 peripherals (has its own PPU, P/Q-Channel consolidation and clock gating).\nThis is readonly register connecting to PERI input signal coming from the respective SS IP.\nSince this register is passthorugh of status signal from peripheral the default value defined is w.r.t. respective IP reset."]
        #[inline(always)]
        pub fn ss_powerstate(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SlCtl3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SlCtl3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SlCtl3 {
        #[inline(always)]
        fn default() -> SlCtl3 {
            <crate::RegValueT<SlCtl3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlWound_SPEC;
    impl crate::sealed::RegSpec for SlWound_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave wounding"]
    pub type SlWound = crate::RegValueT<SlWound_SPEC>;

    impl SlWound {
        #[doc = "Slave disabled. Each bit indicates whether the respective slave is disabled. Setting this bit to 1 has the same effect as setting SL_CTL.ENABLED_0 to 0.  However, once set to 1, this bit cannot be changed back to 0 anymore.\n\nNote: For peripheral group 0 slave 0,1, and 2 (the peripheral interconnect MMIO registers), this field is a constant \'0\' (SW: R): the slave can NOT be disabled."]
        #[inline(always)]
        pub fn disabled(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SlWound_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SlWound_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SlWound {
        #[inline(always)]
        fn default() -> SlWound {
            <crate::RegValueT<SlWound_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Trigger group"]
#[non_exhaustive]
pub struct _TrGr;

#[doc = "Trigger group"]
pub type TrGr = &'static _TrGr;

unsafe impl ::core::marker::Sync for _TrGr {}
impl _TrGr {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Trigger control register"]
    #[inline(always)]
    pub const fn tr_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<tr_gr::TrCtl_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _TrGr {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod tr_gr {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrCtl_SPEC;
    impl crate::sealed::RegSpec for TrCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Trigger control register"]
    pub type TrCtl = crate::RegValueT<TrCtl_SPEC>;

    impl TrCtl {
        #[doc = "Specifies input trigger. This field is typically set during the setup of a chip use case scenario. Changing this field while activated triggers are present on the input triggers may result in unpredictable behavior. Note that input trigger 0 (default value) is typically connected to a constant signal level of \'0\', and as a result will not cause HW activation of the output trigger."]
        #[inline(always)]
        pub fn tr_sel(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies if the output trigger is inverted."]
        #[inline(always)]
        pub fn tr_inv(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies if the (inverted) output trigger is treated as a level sensitive or edge sensitive  trigger.\n\'0\': level sensitive.\n\'1\': edge sensitive trigger. The (inverted) output trigger duration needs to be at least 2 cycles on the consumer clock. the(inverted) output trigger is synchronized to the consumer clock and a two cycle pulse is generated on the consumer clock."]
        #[inline(always)]
        pub fn tr_edge(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies if the output trigger is blocked in debug mode. When set high tr_dbg_freeze will block the output trigger generation."]
        #[inline(always)]
        pub fn dbg_freeze_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TrCtl {
        #[inline(always)]
        fn default() -> TrCtl {
            <crate::RegValueT<TrCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Trigger 1-to-1 group"]
#[non_exhaustive]
pub struct _Tr1To1Gr;

#[doc = "Trigger 1-to-1 group"]
pub type Tr1To1Gr = &'static _Tr1To1Gr;

unsafe impl ::core::marker::Sync for _Tr1To1Gr {}
impl _Tr1To1Gr {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Trigger control register"]
    #[inline(always)]
    pub const fn tr_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<tr_1to1_gr::TrCtl_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

unsafe impl AsPtr for _Tr1To1Gr {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod tr_1to1_gr {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrCtl_SPEC;
    impl crate::sealed::RegSpec for TrCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Trigger control register"]
    pub type TrCtl = crate::RegValueT<TrCtl_SPEC>;

    impl TrCtl {
        #[doc = "Specifies input trigger:\n\'0\'\': constant signal level \'0\'.\n\'1\': input trigger."]
        #[inline(always)]
        pub fn tr_sel(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies if the output trigger is inverted."]
        #[inline(always)]
        pub fn tr_inv(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies if the (inverted) output trigger is treated as a level sensitive or edge sensitive  trigger.\n\'0\': level sensitive.\n\'1\': edge sensitive trigger. The (inverted) output trigger duration needs to be at least 2 cycles on the consumer clock. the(inverted) output trigger is synchronized to the consumer clock and a two cycle pulse is generated on the consumer clock."]
        #[inline(always)]
        pub fn tr_edge(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies if the output trigger is blocked in debug mode. When set high tr_dbg_freeze will block the output trigger generation."]
        #[inline(always)]
        pub fn dbg_freeze_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, TrCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,TrCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TrCtl {
        #[inline(always)]
        fn default() -> TrCtl {
            <crate::RegValueT<TrCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
