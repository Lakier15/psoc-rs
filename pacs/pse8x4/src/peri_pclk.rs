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
#[doc = r"Peripheral PCLK groups"]
unsafe impl ::core::marker::Send for super::PeriPclk {}
unsafe impl ::core::marker::Sync for super::PeriPclk {}
impl super::PeriPclk {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "PERI clock domains"]
    #[inline(always)]
    pub fn gr(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::peri_pclk::_Gr, 10, 0x2000> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}

#[doc = "PERI clock domains"]
#[non_exhaustive]
pub struct _Gr;

#[doc = "PERI clock domains"]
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

    #[doc = "Divider command"]
    #[inline(always)]
    pub const fn div_cmd(&self) -> &'static crate::common::Reg<gr::DivCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<gr::DivCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Clock control"]
    #[inline(always)]
    pub const fn clock_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<gr::ClockCtl_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xc00usize))
        }
    }

    #[doc = "Divider control (for 8.0 divider)"]
    #[inline(always)]
    pub const fn div_8_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<gr::Div8Ctl_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1000usize))
        }
    }

    #[doc = "Divider control (for 16.0 divider)"]
    #[inline(always)]
    pub const fn div_16_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<gr::Div16Ctl_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1400usize))
        }
    }

    #[doc = "Divider control (for 16.5 divider)"]
    #[inline(always)]
    pub const fn div_16_5_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<gr::Div165Ctl_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1800usize))
        }
    }

    #[doc = "Divider control (for 24.5 divider)"]
    #[inline(always)]
    pub const fn div_24_5_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<gr::Div245Ctl_SPEC, crate::common::RW>,
        255,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1c00usize))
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
    pub struct DivCmd_SPEC;
    impl crate::sealed::RegSpec for DivCmd_SPEC {
        type DataType = u32;
    }

    #[doc = "Divider command"]
    pub type DivCmd = crate::RegValueT<DivCmd_SPEC>;

    impl DivCmd {
        #[doc = "(TYPE_SEL, DIV_SEL) specifies the divider on which the command (DISABLE/ENABLE) is performed.\n \nIf DIV_SEL is \'255\' and TYPE_SEL is \'3\' (default/reset value), no divider is specified and no clock signal(s) are generated."]
        #[inline(always)]
        pub fn div_sel(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DivCmd_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,DivCmd_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the divider type of the divider on which the command is performed:\n0: 8.0 (integer) clock dividers.\n1: 16.0 (integer) clock dividers.\n2: 16.5 (fractional) clock dividers.\n3: 24.5 (fractional) clock dividers."]
        #[inline(always)]
        pub fn type_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, DivCmd_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,DivCmd_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "(PA_TYPE_SEL, PA_DIV_SEL) specifies the divider to which phase alignment is performed for the clock enable command. Any enabled divider can be used as reference. This allows all dividers to be aligned with each other, even when they are enabled at different times.\n \nIf PA_DIV_SEL is \'255\' and PA_TYPE_SEL is \'3\', \'clk_pclk_root\\[i\\]\' is used as reference."]
        #[inline(always)]
        pub fn pa_div_sel(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, DivCmd_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,DivCmd_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the divider type of the divider to which phase alignment is performed for the clock enable command:\n0: 8.0 (integer) clock dividers.\n1: 16.0 (integer) clock dividers.\n2: 16.5 (fractional) clock dividers.\n3: 24.5 (fractional) clock dividers."]
        #[inline(always)]
        pub fn pa_type_sel(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, DivCmd_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,DivCmd_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Clock divider disable command (mutually exclusive with ENABLE). SW sets this field to \'1\' and HW sets this field to \'0\'.\n \nThe DIV_SEL and TYPE_SEL fields specify which divider is to be disabled.\n \nThe HW sets the DISABLE field to \'0\' immediately and the HW sets the DIV_XXX_CTL.EN field of the divider to \'0\' immediately."]
        #[inline(always)]
        pub fn disable(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, DivCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,DivCmd_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Clock divider enable command (mutually exclusive with DISABLE). Typically, SW sets this field to \'1\' to enable a divider and HW sets this field to \'0\' to indicate that divider enabling has completed. When a divider is enabled, its integer and fractional (if present) counters are initialized to \'0\'. If a divider is to be re-enabled using different integer and fractional divider values, the SW should follow these steps:\n0: Disable the divider using the DIV_CMD.DISABLE field.\n1: Configure the divider\'s DIV_XXX_CTL register.\n2: Enable the divider using the DIV_CMD_ENABLE field.\n \nThe DIV_SEL and TYPE_SEL fields specify which divider is to be enabled. The enabled divider may be phase aligned to either \'clk_pclk_root\\[i\\]\' (typical usage) or to ANY enabled divider.\n \nThe PA_DIV_SEL and PA_TYPE_SEL fields specify the reference divider.\n \nThe HW sets the ENABLE field to \'0\' when the enabling is performed and the HW set the DIV_XXX_CTL.EN field of the divider to \'1\' when the enabling is performed. Note that enabling with phase alignment to a low frequency divider takes time. E.g. To align to a divider that generates a clock of \'clk_pclk_root\\[i\\]\'/n (with n being the integer divider value INT_DIV+1), up to n cycles may be required to perform alignment. Phase alignment to \'clk_pclk_root\\[i\\]\' takes affect immediately. SW can set this field to \'0\' during phase alignment to abort the enabling process."]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DivCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,DivCmd_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DivCmd {
        #[inline(always)]
        fn default() -> DivCmd {
            <crate::RegValueT<DivCmd_SPEC> as RegisterValue<_>>::new(67044351)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ClockCtl_SPEC;
    impl crate::sealed::RegSpec for ClockCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Clock control"]
    pub type ClockCtl = crate::RegValueT<ClockCtl_SPEC>;

    impl ClockCtl {
        #[doc = "Specifies one of the dividers of the divider type specified by TYPE_SEL.\n \nIf DIV_SEL is \'255\' and TYPE_SEL is \'3\' (default/reset value), no divider is specified and no clock control signal(s) are generated.\n \nWhen transitioning a clock between two out-of-phase dividers, spurious clock control signals may be generated for one \'clk_pclk_root\\[i\\]\' cycle during this transition. These clock control signals may cause a single clock period that is smaller than any of the two divider periods. To prevent these spurious clock signals, the clock multiplexer can be disconnected (DIV_SEL is \'255\' and TYPE_SEL is \'3\') for a transition time that is larger than the smaller of the two divider periods."]
        #[inline(always)]
        pub fn div_sel(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, ClockCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies divider type:\n0: 8.0 (integer) clock dividers.\n1: 16.0 (integer) clock dividers.\n2: 16.5 (fractional) clock dividers.\n3: 24.5 (fractional) clock dividers."]
        #[inline(always)]
        pub fn type_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, ClockCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ClockCtl {
        #[inline(always)]
        fn default() -> ClockCtl {
            <crate::RegValueT<ClockCtl_SPEC> as RegisterValue<_>>::new(1023)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Div8Ctl_SPEC;
    impl crate::sealed::RegSpec for Div8Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Divider control (for 8.0 divider)"]
    pub type Div8Ctl = crate::RegValueT<Div8Ctl_SPEC>;

    impl Div8Ctl {
        #[doc = "Divider enabled. HW sets this field to \'1\' as a result of an ENABLE command. HW sets this field to \'0\' as a result on a DISABLE command.\n \nNote that this field is retained. As a result, the divider does NOT have to be re-enabled after transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Div8Ctl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Div8Ctl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Integer division by (1+INT8_DIV). Allows for integer divisions in the range \\[1, 256\\]. Note: this type of divider does NOT allow for a fractional division.\n \nFor the generation of a divided clock, the integer division range is restricted to \\[2, 256\\].\n \nFor the generation of a 50/50 percent duty cycle digital divided clock, the integer division range is restricted to even numbers in the range \\[2, 256\\]. The generation of a 50/50  percent duty cycle analog divided clock has no restrictions.\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn int8_div(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Div8Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Div8Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Div8Ctl {
        #[inline(always)]
        fn default() -> Div8Ctl {
            <crate::RegValueT<Div8Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Div16Ctl_SPEC;
    impl crate::sealed::RegSpec for Div16Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Divider control (for 16.0 divider)"]
    pub type Div16Ctl = crate::RegValueT<Div16Ctl_SPEC>;

    impl Div16Ctl {
        #[doc = "Divider enabled. HW sets this field to \'1\' as a result of an ENABLE command. HW sets this field to \'0\' as a result on a DISABLE command.\n \nNote that this field is retained. As a result, the divider does NOT have to be re-enabled after transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Div16Ctl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Div16Ctl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Integer division by (1+INT16_DIV). Allows for integer divisions in the range \\[1, 65,536\\]. Note: this type of divider does NOT allow for a fractional division.\n \nFor the generation of a divided clock, the integer division range is restricted to \\[2, 65,536\\].\n \nFor the generation of a 50/50 percent duty cycle digital divided clock, the integer division range is restricted to even numbers in the range \\[2, 65,536\\]. The generation of a 50/50  percent duty cycle analog divided clock has no restrictions.\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn int16_div(
            self,
        ) -> crate::common::RegisterField<8, 0xffff, 1, 0, u16, u16, Div16Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                8,
                0xffff,
                1,
                0,
                u16,
                u16,
                Div16Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Div16Ctl {
        #[inline(always)]
        fn default() -> Div16Ctl {
            <crate::RegValueT<Div16Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Div165Ctl_SPEC;
    impl crate::sealed::RegSpec for Div165Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Divider control (for 16.5 divider)"]
    pub type Div165Ctl = crate::RegValueT<Div165Ctl_SPEC>;

    impl Div165Ctl {
        #[doc = "Divider enabled. HW sets this field to \'1\' as a result of an ENABLE command. HW sets this field to \'0\' as a result on a DISABLE command.\n \nNote that this field is retained. As a result, the divider does NOT have to be re-enabled after transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Div165Ctl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Div165Ctl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Fractional division by (FRAC5_DIV/32). Allows for fractional divisions in the range \\[0, 31/32\\]. Note that fractional division results in clock jitter as some clock periods may be 1 \'clk_pclk_root\\[i\\]\' cycle longer than other clock periods.\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn frac5_div(
            self,
        ) -> crate::common::RegisterField<3, 0x1f, 1, 0, u8, u8, Div165Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x1f,1,0,u8,u8,Div165Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Integer division by (1+INT16_DIV). Allows for integer divisions in the range \\[1, 65,536\\]. Note: combined with fractional division, this divider type allows for a division in the range \\[1, 65,536 31/32\\] in 1/32 increments.\n \nFor the generation of a divided clock, the division range is restricted to \\[2, 65,536 31/32\\].\n \nFor the generation of a 50/50 percent duty cycle divided clock, the  division range is restricted to \\[2, 65,536\\].\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn int16_div(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xffff,
            1,
            0,
            u16,
            u16,
            Div165Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xffff,
                1,
                0,
                u16,
                u16,
                Div165Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Div165Ctl {
        #[inline(always)]
        fn default() -> Div165Ctl {
            <crate::RegValueT<Div165Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Div245Ctl_SPEC;
    impl crate::sealed::RegSpec for Div245Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Divider control (for 24.5 divider)"]
    pub type Div245Ctl = crate::RegValueT<Div245Ctl_SPEC>;

    impl Div245Ctl {
        #[doc = "Divider enabled. HW sets this field to \'1\' as a result of an ENABLE command. HW sets this field to \'0\' as a result on a DISABLE command.\n \nNote that this field is retained. As a result, the divider does NOT have to be re-enabled after transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Div245Ctl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Div245Ctl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Fractional division by (FRAC5_DIV/32). Allows for fractional divisions in the range \\[0, 31/32\\]. Note that fractional division results in clock jitter as some clock periods may be 1 \'clk_pclk_root\\[i\\]\' cycle longer than other clock periods.\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn frac5_div(
            self,
        ) -> crate::common::RegisterField<3, 0x1f, 1, 0, u8, u8, Div245Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x1f,1,0,u8,u8,Div245Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Integer division by (1+INT24_DIV). Allows for integer divisions in the range \\[1, 16,777,216\\]. Note: combined with fractional division, this divider type allows for a division in the range \\[1, 16,777,216 31/32\\] in 1/32 increments.\n \nFor the generation of a divided clock, the integer division range is restricted to \\[2, 16,777,216 31/32\\].\n \nFor the generation of a 50/50 percent duty cycle divided clock, the  division range is restricted to \\[2, 16,777,216\\].\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
        #[inline(always)]
        pub fn int24_div(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xffffff,
            1,
            0,
            u32,
            u32,
            Div245Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xffffff,
                1,
                0,
                u32,
                u32,
                Div245Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Div245Ctl {
        #[inline(always)]
        fn default() -> Div245Ctl {
            <crate::RegValueT<Div245Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
