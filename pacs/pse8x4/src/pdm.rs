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
#[doc = r"PDM"]
unsafe impl ::core::marker::Send for super::Pdm {}
unsafe impl ::core::marker::Sync for super::Pdm {}
impl super::Pdm {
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

    #[doc = "Control clear"]
    #[inline(always)]
    pub const fn ctl_clr(
        &self,
    ) -> &'static crate::common::Reg<self::CtlClr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CtlClr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Control set"]
    #[inline(always)]
    pub const fn ctl_set(
        &self,
    ) -> &'static crate::common::Reg<self::CtlSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CtlSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Clock control"]
    #[inline(always)]
    pub const fn clock_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ClockCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ClockCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Route control"]
    #[inline(always)]
    pub const fn route_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::RouteCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RouteCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Test control"]
    #[inline(always)]
    pub const fn test_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TestCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TestCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 0"]
    #[inline(always)]
    pub const fn fir0_coeff0(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 1"]
    #[inline(always)]
    pub const fn fir0_coeff1(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 2"]
    #[inline(always)]
    pub const fn fir0_coeff2(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 3"]
    #[inline(always)]
    pub const fn fir0_coeff3(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 4"]
    #[inline(always)]
    pub const fn fir0_coeff4(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 5"]
    #[inline(always)]
    pub const fn fir0_coeff5(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(276usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 6"]
    #[inline(always)]
    pub const fn fir0_coeff6(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(280usize),
            )
        }
    }

    #[doc = "FIR 0 coefficients 7"]
    #[inline(always)]
    pub const fn fir0_coeff7(
        &self,
    ) -> &'static crate::common::Reg<self::Fir0Coeff7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir0Coeff7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(284usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 0"]
    #[inline(always)]
    pub const fn fir1_coeff0(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(320usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 1"]
    #[inline(always)]
    pub const fn fir1_coeff1(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(324usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 2"]
    #[inline(always)]
    pub const fn fir1_coeff2(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(328usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 3"]
    #[inline(always)]
    pub const fn fir1_coeff3(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(332usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 4"]
    #[inline(always)]
    pub const fn fir1_coeff4(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(336usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 5"]
    #[inline(always)]
    pub const fn fir1_coeff5(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(340usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 6"]
    #[inline(always)]
    pub const fn fir1_coeff6(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(344usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 7"]
    #[inline(always)]
    pub const fn fir1_coeff7(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(348usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 8"]
    #[inline(always)]
    pub const fn fir1_coeff8(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff8_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff8_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(352usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 9"]
    #[inline(always)]
    pub const fn fir1_coeff9(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff9_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff9_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(356usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 10"]
    #[inline(always)]
    pub const fn fir1_coeff10(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff10_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff10_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(360usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 11"]
    #[inline(always)]
    pub const fn fir1_coeff11(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff11_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff11_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(364usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 12"]
    #[inline(always)]
    pub const fn fir1_coeff12(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff12_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff12_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(368usize),
            )
        }
    }

    #[doc = "FIR 1 coefficients 13"]
    #[inline(always)]
    pub const fn fir1_coeff13(
        &self,
    ) -> &'static crate::common::Reg<self::Fir1Coeff13_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Fir1Coeff13_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(372usize),
            )
        }
    }

    #[doc = "PDM RX structure"]
    #[inline(always)]
    pub fn ch(self) -> &'static crate::common::ClusterRegisterArray<crate::pdm::_Ch, 6, 0x100> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8000usize))
        }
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
    #[doc = "Activate functionality (1 bit for each channel):\n\'0\': Reception disabled. The FIFO_OVERFLOW interrupt cause will not be activated.\n\'1\': Reception enabled. The FIFO_OVERFLOW interrupt may be activated (when an overflow event occurs).\n\nNote: This functionality is intended for startup purposes. Typically, the startup sequence is as follows:\n- global registers CLOCK_CTL, ROUTE_CTL, TEST_CTL, FIR*_COEFF* are initialized\n- One or more structures are enabled (structure specific CTL.ENABLED register field is set to \'1\').\n- The structures are initialized (structure specific MMIO registers are written).\n- The structures are activated. This last step is performed by writing the CTL or CTL_SET MMIO registers, or on a rising edge (\'0\' to \'1\' transition) of a receiver\'s \'tr_activate\' input trigger.\n\nNote: on a rising edge (\'0\' to \'1\' transition) of a receiver\'s \'tr_activate\' input trigger, its associated CTL.ACTIVE field is set to \'1\'. This allows HW based synchronization of PDM receiver activation based on system triggers. Implementation note: the trigger is synchronized on the receiver clock with the receiver reset (this requires the receiver to be enabled; i.e. CTL.ENABLED is \'1\').\n\nNote: if CTL_CLR.ACTIVE\\[i\\] is written to \'1\' at the same time a rising edge of \'tr_activate\\[i\\]\' occurs, CTL.ACTIVE\\[i\\] is set to \'1\' (i.e. trigger takes precedence)."]
    #[inline(always)]
    pub fn active(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CtlClr_SPEC;
impl crate::sealed::RegSpec for CtlClr_SPEC {
    type DataType = u32;
}

#[doc = "Control clear"]
pub type CtlClr = crate::RegValueT<CtlClr_SPEC>;

impl CtlClr {
    #[doc = "Activate functionality:\n\'0\': No effect.\n\'1\': Bit is set to \'0\'."]
    #[inline(always)]
    pub fn active(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CtlClr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,CtlClr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CtlClr {
    #[inline(always)]
    fn default() -> CtlClr {
        <crate::RegValueT<CtlClr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CtlSet_SPEC;
impl crate::sealed::RegSpec for CtlSet_SPEC {
    type DataType = u32;
}

#[doc = "Control set"]
pub type CtlSet = crate::RegValueT<CtlSet_SPEC>;

impl CtlSet {
    #[doc = "Activate functionality:\n\'0\': No effect.\n\'1\': Bit is set to \'1\'."]
    #[inline(always)]
    pub fn active(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CtlSet_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,CtlSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CtlSet {
    #[inline(always)]
    fn default() -> CtlSet {
        <crate::RegValueT<CtlSet_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "PDM interface clock divider (legal range \\[3, 255\\]). The PDM interface clock clk_pdm (\'pdm_clk\\[\\]\' output signals) is defined as pdm_clk = clk_if / (CLOCK_DIV + 1); i.e. each PDM interface clock cycle equals CLOCK_DIV + 1 clk_if clock cycles. CLOCK_DIV should be set to an odd value (\\[3, 5, ..., 255\\]), to ensure a 50/50 percent duty cycle PDM interface clock pdm_clk.\n\'0-2\': Illegal value.\n\'3\': pdm_clk frequency is 1/4 clk_if frequency (1 pdm_clk cycle consists of 4 clk_if cycles).\n\'4\': pdm_clk frequency is 1/5 clk_if frequency. Note: results in a non 50/50 percent duty cycle pdm_clk).\n...\n\'255\': pdm_clk frequency is 1/256 clk_if frequency."]
    #[inline(always)]
    pub fn clock_div(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, ClockCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interface clock clk_if selection:\n\'0\': SRSS clock clk_if_srss.\n\'1\': IOSS data input signal \'pdm_data\\[0\\]\'.\n\'2\': IOSS data input signal \'pdm_data\\[1\\]\'.\n\'3\': undefined.\n\nNote: when a data input signal is used as a clock source, it cannot be used as a data line.\n\nNote: the application is always required to program this field to a value different from the default."]
    #[inline(always)]
    pub fn clock_sel(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x3,
        1,
        0,
        clock_ctl::ClockSel,
        clock_ctl::ClockSel,
        ClockCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x3,
            1,
            0,
            clock_ctl::ClockSel,
            clock_ctl::ClockSel,
            ClockCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Halve rate sampling:\n\'0\': Full rate sampling. The PDM interface clock pdm_clk is as specified by CLOCK_DIV\\[\\]. Each captured PDM value is provided once to the CIC filter.\n\'1\': Halve rate sampling. The PDM interface clock clk_pdm is as specified by CLOCK_DIV\\[\\] divided by two (halve the frequency). Each PDM value is captured twice and provided twice to the CIC filter; i.e. the PDM value is repeated.\n\nNote: this field is provided to dynamically change the digital microphone\'s clock (pdm_clk) without affecting the PDM sample frequency towards the CIC filter. Halving the microphone clock results in lower system power consumption, but does lower audio quality."]
    #[inline(always)]
    pub fn halve(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x1,
        1,
        0,
        clock_ctl::Halve,
        clock_ctl::Halve,
        ClockCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x1,
            1,
            0,
            clock_ctl::Halve,
            clock_ctl::Halve,
            ClockCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ClockCtl {
    #[inline(always)]
    fn default() -> ClockCtl {
        <crate::RegValueT<ClockCtl_SPEC> as RegisterValue<_>>::new(775)
    }
}
pub mod clock_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct ClockSel_SPEC;
    pub type ClockSel = crate::EnumBitfieldStruct<u8, ClockSel_SPEC>;
    impl ClockSel {
        #[doc = "N/A"]
        pub const SEL_SRSS_CLOCK: Self = Self::new(0);

        #[doc = "N/A"]
        pub const SEL_PDM_DATA_0: Self = Self::new(1);

        #[doc = "N/A"]
        pub const SEL_PDM_DATA_1: Self = Self::new(2);

        #[doc = "N/A"]
        pub const SEL_OR: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Halve_SPEC;
    pub type Halve = crate::EnumBitfieldStruct<u8, Halve_SPEC>;
    impl Halve {
        #[doc = "N/A"]
        pub const FULL: Self = Self::new(0);

        #[doc = "N/A"]
        pub const HALVE: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RouteCtl_SPEC;
impl crate::sealed::RegSpec for RouteCtl_SPEC {
    type DataType = u32;
}

#[doc = "Route control"]
pub type RouteCtl = crate::RegValueT<RouteCtl_SPEC>;

impl RouteCtl {
    #[doc = "Specifies which IOSS data input signal \'pdm_data\\[\\]\' is routed to a specific PDM receiver. Each PDM receiver j has a dedicated 1-bit control field: PDM receiver j uses DATA_SEL\\[j\\]. The 1-bit field DATA_SEL\\[j\\] specification is as follows:\n\'0\': PDM receiver j uses data input signal \'pdm_data\\[j\\]\'.\n\'1\': PDM receiver j uses data input signal \'pdm_data\\[j ^ 1\\]\' (the lower bit of the index is inverted).\n\nRouting the same data input signal to two PDM receivers allows for:\n- A single stereo digital microphone.\n- Two (mono) digital microphones that share a data line. \n\nE.g., if DATA_SEL is 0b00000010, PDM receivers 0 and 1 BOTH use \'pdm_data\\[0\\]\'."]
    #[inline(always)]
    pub fn data_sel(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RouteCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,RouteCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for RouteCtl {
    #[inline(always)]
    fn default() -> RouteCtl {
        <crate::RegValueT<RouteCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TestCtl_SPEC;
impl crate::sealed::RegSpec for TestCtl_SPEC {
    type DataType = u32;
}

#[doc = "Test control"]
pub type TestCtl = crate::RegValueT<TestCtl_SPEC>;

impl TestCtl {
    #[doc = "Interface drive delay on the high phase of the PDM interface clock. This field specifies when a PDM value is driven expressed in clk_if clock cycles. DRIVE_DELAY should be set in the range \\[0, IF_CTL.CLOCK_DIV\\]:\n\'0\': Drive PDM value 1 clk_if cycle after the rising edge of clk_pdm.\n\'1\': Drive PDM value 2 clk_if cycles after the rising edge of clk_pdm.\n...\n\'255\': Drive PDM value 256 clk_if cycles after the rising edge of clk_pdm.\n\nNote: To drive on the falling edge of the PDM interface clock clk_pdm, DRIVE_DELAY should be set to IF_CTL.CLOCK_DIV/2. To drive on the rising edge of clk_pdm, DRIVE_DELAY should be set to IF_CTL.CLOCK_DIV."]
    #[inline(always)]
    pub fn drive_delay_hi(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TestCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TestCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interface drive delay on the low phase of the PDM interface clock. This field specifies when a PDM value is driven expressed in clk_if clock cycles. DRIVE_DELAY should be set in the range \\[0, IF_CTL.CLOCK_DIV\\]:\n\'0\': Drive PDM value 1 clk_if cycle after the rising edge of clk_pdm.\n\'1\': Drive PDM value 2 clk_if cycles after the rising edge of clk_pdm.\n...\n\'255\': Drive PDM value 256 clk_if cycles after the rising edge of clk_pdm.\n\nNote: To drive on the falling edge of the PDM interface clock clk_pdm, DRIVE_DELAY should be set to IF_CTL.CLOCK_DIV/2. To drive on the rising edge of clk_pdm, DRIVE_DELAY should be set to IF_CTL.CLOCK_DIV."]
    #[inline(always)]
    pub fn drive_delay_lo(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TestCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,TestCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Pattern generator mode on the high phase of the PDM interface clock. This field specifies the type of PDM pattern driven by the generator:\n\'0\': constant 0\'s\n\'1\': constant 1\'s\n\'2\': alternating 0\'s and 1\'s (clock pattern)\n\'3\': sinusoid"]
    #[inline(always)]
    pub fn mode_hi(
        self,
    ) -> crate::common::RegisterField<
        16,
        0x3,
        1,
        0,
        test_ctl::ModeHi,
        test_ctl::ModeHi,
        TestCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0x3,
            1,
            0,
            test_ctl::ModeHi,
            test_ctl::ModeHi,
            TestCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Pattern generator mode on the low phase of the PDM interface clock. This field specifies the type of pattern driven by the generator:\n\'0\': constant 0\'s\n\'1\': constant 1\'s\n\'2\': alternating 0\'s and 1\'s (clock pattern)\n\'3\': sine wave"]
    #[inline(always)]
    pub fn mode_lo(
        self,
    ) -> crate::common::RegisterField<
        18,
        0x3,
        1,
        0,
        test_ctl::ModeLo,
        test_ctl::ModeLo,
        TestCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            18,
            0x3,
            1,
            0,
            test_ctl::ModeLo,
            test_ctl::ModeLo,
            TestCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Frequency division factor (legal range \\[3, 13\\]) to obtain audio frequency from the PDM clock frequency. This field determines the frequency of the sine wave generated by the pattern generator when MODE=3. The formula is below:\n\nSine wave Frequency = PDM clock frequency / 2p*2^(AUDIO_FREQ_DIV)\n\nExample: when PDM clock frequency = 3.072 MHz the audio frequencies obtained for the various values of AUDIO_FREQ_DIV are shown below:\n\n\'3\' : 61.115 kHz\n\'4\' : 30.558 kHz\n\'5\' : 15.279 kHz\n\'6\' : 7.639 kHz\n\'7\' : 3.820 kHz\n\'8\' : 1.910 kHz\n\'9\' : 955 Hz\n\'10\' : 477 Hz\n\'11\' : 239 Hz\n\'12\' : 119 Hz\n\'13\' : 60 Hz"]
    #[inline(always)]
    pub fn audio_freq_div(
        self,
    ) -> crate::common::RegisterField<
        20,
        0xf,
        1,
        0,
        test_ctl::AudioFreqDiv,
        test_ctl::AudioFreqDiv,
        TestCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            20,
            0xf,
            1,
            0,
            test_ctl::AudioFreqDiv,
            test_ctl::AudioFreqDiv,
            TestCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Pattern generator enable (1 bit for each channel):\n\'0\' : disabled, the channel input is taken as normal from external pin pdm_data_in\n\'1\' : enabled, the channel input is taken from the pattern generator\n\nNote: the pattern generator output is routed to pdm_data_out for testing purposes\n\nNote: when all channels are disabled the pattern generator is switched off"]
    #[inline(always)]
    pub fn ch_enabled(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, TestCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,TestCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TestCtl {
    #[inline(always)]
    fn default() -> TestCtl {
        <crate::RegValueT<TestCtl_SPEC> as RegisterValue<_>>::new(8324096)
    }
}
pub mod test_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct ModeHi_SPEC;
    pub type ModeHi = crate::EnumBitfieldStruct<u8, ModeHi_SPEC>;
    impl ModeHi {
        #[doc = "N/A"]
        pub const CONSTANT_0: Self = Self::new(0);

        #[doc = "N/A"]
        pub const CONSTANT_1: Self = Self::new(1);

        #[doc = "N/A"]
        pub const ALTERNATING: Self = Self::new(2);

        #[doc = "N/A"]
        pub const SINUSOID: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct ModeLo_SPEC;
    pub type ModeLo = crate::EnumBitfieldStruct<u8, ModeLo_SPEC>;
    impl ModeLo {
        #[doc = "N/A"]
        pub const CONSTANT_0: Self = Self::new(0);

        #[doc = "N/A"]
        pub const CONSTANT_1: Self = Self::new(1);

        #[doc = "N/A"]
        pub const ALTERNATING: Self = Self::new(2);

        #[doc = "N/A"]
        pub const SINUSOID: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct AudioFreqDiv_SPEC;
    pub type AudioFreqDiv = crate::EnumBitfieldStruct<u8, AudioFreqDiv_SPEC>;
    impl AudioFreqDiv {
        #[doc = "Example: 3.072 MHz/(2p*8) = 61.115 kHz"]
        pub const DIV_PDM_FREQ_BY_2_PI_X_8: Self = Self::new(3);

        #[doc = "Example: 3.072 MHz/(2p*16) = 30.558 kHz"]
        pub const DIV_PDM_FREQ_BY_2_PI_X_16: Self = Self::new(4);

        #[doc = "Example: 3.072 MHz/(2p*8192) = 60 Hz"]
        pub const DIV_PDM_FREQ_BY_2_PI_X_8192: Self = Self::new(13);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff0_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff0_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 0"]
pub type Fir0Coeff0 = crate::RegValueT<Fir0Coeff0_SPEC>;

impl Fir0Coeff0 {
    #[doc = "Filter taps 0 and 29 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 1 and 28 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff0 {
    #[inline(always)]
    fn default() -> Fir0Coeff0 {
        <crate::RegValueT<Fir0Coeff0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff1_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff1_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 1"]
pub type Fir0Coeff1 = crate::RegValueT<Fir0Coeff1_SPEC>;

impl Fir0Coeff1 {
    #[doc = "Filter taps 2 and 27 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 3 and 26 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff1 {
    #[inline(always)]
    fn default() -> Fir0Coeff1 {
        <crate::RegValueT<Fir0Coeff1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff2_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff2_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 2"]
pub type Fir0Coeff2 = crate::RegValueT<Fir0Coeff2_SPEC>;

impl Fir0Coeff2 {
    #[doc = "Filter taps 4 and 25 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 5 and 24 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff2 {
    #[inline(always)]
    fn default() -> Fir0Coeff2 {
        <crate::RegValueT<Fir0Coeff2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff3_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff3_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 3"]
pub type Fir0Coeff3 = crate::RegValueT<Fir0Coeff3_SPEC>;

impl Fir0Coeff3 {
    #[doc = "Filter taps 6 and 23 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 7 and 22 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff3_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff3 {
    #[inline(always)]
    fn default() -> Fir0Coeff3 {
        <crate::RegValueT<Fir0Coeff3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff4_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff4_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 4"]
pub type Fir0Coeff4 = crate::RegValueT<Fir0Coeff4_SPEC>;

impl Fir0Coeff4 {
    #[doc = "Filter taps 8 and 21 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 9 and 20 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff4 {
    #[inline(always)]
    fn default() -> Fir0Coeff4 {
        <crate::RegValueT<Fir0Coeff4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff5_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff5_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 5"]
pub type Fir0Coeff5 = crate::RegValueT<Fir0Coeff5_SPEC>;

impl Fir0Coeff5 {
    #[doc = "Filter taps 10 and 19 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff5_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 11 and 18 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff5_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff5_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff5 {
    #[inline(always)]
    fn default() -> Fir0Coeff5 {
        <crate::RegValueT<Fir0Coeff5_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff6_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff6_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 6"]
pub type Fir0Coeff6 = crate::RegValueT<Fir0Coeff6_SPEC>;

impl Fir0Coeff6 {
    #[doc = "Filter taps 12 and 17 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff6_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 13 and 16 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff6_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff6_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff6 {
    #[inline(always)]
    fn default() -> Fir0Coeff6 {
        <crate::RegValueT<Fir0Coeff6_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir0Coeff7_SPEC;
impl crate::sealed::RegSpec for Fir0Coeff7_SPEC {
    type DataType = u32;
}

#[doc = "FIR 0 coefficients 7"]
pub type Fir0Coeff7 = crate::RegValueT<Fir0Coeff7_SPEC>;

impl Fir0Coeff7 {
    #[doc = "Filter tap 14 coefficient."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir0Coeff7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir0Coeff7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter tap 15 coefficient."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir0Coeff7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir0Coeff7_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir0Coeff7 {
    #[inline(always)]
    fn default() -> Fir0Coeff7 {
        <crate::RegValueT<Fir0Coeff7_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff0_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff0_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 0"]
pub type Fir1Coeff0 = crate::RegValueT<Fir1Coeff0_SPEC>;

impl Fir1Coeff0 {
    #[doc = "Filter taps 0 and 54 coefficient (default value -2)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 1 and 53 coefficient (default value 21)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff0 {
    #[inline(always)]
    fn default() -> Fir1Coeff0 {
        <crate::RegValueT<Fir1Coeff0_SPEC> as RegisterValue<_>>::new(1392638)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff1_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff1_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 1"]
pub type Fir1Coeff1 = crate::RegValueT<Fir1Coeff1_SPEC>;

impl Fir1Coeff1 {
    #[doc = "Filter taps 2 and 52 coefficient (default value 26)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 3 and 51 coefficient (default value -17)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff1 {
    #[inline(always)]
    fn default() -> Fir1Coeff1 {
        <crate::RegValueT<Fir1Coeff1_SPEC> as RegisterValue<_>>::new(1072627738)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff2_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff2_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 2"]
pub type Fir1Coeff2 = crate::RegValueT<Fir1Coeff2_SPEC>;

impl Fir1Coeff2 {
    #[doc = "Filter taps 4 and 50 coefficient (default value -41)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 5 and 49 coefficient (default value 25)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff2 {
    #[inline(always)]
    fn default() -> Fir1Coeff2 {
        <crate::RegValueT<Fir1Coeff2_SPEC> as RegisterValue<_>>::new(1654743)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff3_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff3_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 3"]
pub type Fir1Coeff3 = crate::RegValueT<Fir1Coeff3_SPEC>;

impl Fir1Coeff3 {
    #[doc = "Filter taps 6 and 48 coefficient (default value 68)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 7 and 47 coefficient (default value -33)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff3_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff3 {
    #[inline(always)]
    fn default() -> Fir1Coeff3 {
        <crate::RegValueT<Fir1Coeff3_SPEC> as RegisterValue<_>>::new(1071579204)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff4_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff4_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 4"]
pub type Fir1Coeff4 = crate::RegValueT<Fir1Coeff4_SPEC>;

impl Fir1Coeff4 {
    #[doc = "Filter taps 8 and 46 coefficient (default value -107)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 9 and 45 coefficient (default value 41)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff4 {
    #[inline(always)]
    fn default() -> Fir1Coeff4 {
        <crate::RegValueT<Fir1Coeff4_SPEC> as RegisterValue<_>>::new(2703253)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff5_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff5_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 5"]
pub type Fir1Coeff5 = crate::RegValueT<Fir1Coeff5_SPEC>;

impl Fir1Coeff5 {
    #[doc = "Filter taps 10 and 44 coefficient (default value 160)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff5_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 11 and 43 coefficient (default value -48)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff5_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff5_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff5 {
    #[inline(always)]
    fn default() -> Fir1Coeff5 {
        <crate::RegValueT<Fir1Coeff5_SPEC> as RegisterValue<_>>::new(1070596256)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff6_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff6_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 6"]
pub type Fir1Coeff6 = crate::RegValueT<Fir1Coeff6_SPEC>;

impl Fir1Coeff6 {
    #[doc = "Filter taps 12 and 42 coefficient (default value -230)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff6_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 13 and 41 coefficient (default value 54)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff6_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff6_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff6 {
    #[inline(always)]
    fn default() -> Fir1Coeff6 {
        <crate::RegValueT<Fir1Coeff6_SPEC> as RegisterValue<_>>::new(3555098)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff7_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff7_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 7"]
pub type Fir1Coeff7 = crate::RegValueT<Fir1Coeff7_SPEC>;

impl Fir1Coeff7 {
    #[doc = "Filter taps 14 and 40 coefficient (default value 325)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 15 and 39 coefficient (default value -56)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff7_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff7 {
    #[inline(always)]
    fn default() -> Fir1Coeff7 {
        <crate::RegValueT<Fir1Coeff7_SPEC> as RegisterValue<_>>::new(1070072133)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff8_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff8_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 8"]
pub type Fir1Coeff8 = crate::RegValueT<Fir1Coeff8_SPEC>;

impl Fir1Coeff8 {
    #[doc = "Filter taps 16 and 38 coefficient (default value -453)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff8_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 17 and 37 coefficient (default value 51)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff8_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff8_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff8 {
    #[inline(always)]
    fn default() -> Fir1Coeff8 {
        <crate::RegValueT<Fir1Coeff8_SPEC> as RegisterValue<_>>::new(3358267)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff9_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff9_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 9"]
pub type Fir1Coeff9 = crate::RegValueT<Fir1Coeff9_SPEC>;

impl Fir1Coeff9 {
    #[doc = "Filter taps 18 and 36 coefficient (default value 631)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff9_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 19 and 35 coefficient (default value -31)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff9_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3fff,1,0,u16,u16,Fir1Coeff9_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Fir1Coeff9 {
    #[inline(always)]
    fn default() -> Fir1Coeff9 {
        <crate::RegValueT<Fir1Coeff9_SPEC> as RegisterValue<_>>::new(1071710839)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff10_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff10_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 10"]
pub type Fir1Coeff10 = crate::RegValueT<Fir1Coeff10_SPEC>;

impl Fir1Coeff10 {
    #[doc = "Filter taps 20 and 34 coefficient (default value -894)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff10_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 21 and 33 coefficient (default value -21)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff10_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            16,
            0x3fff,
            1,
            0,
            u16,
            u16,
            Fir1Coeff10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Fir1Coeff10 {
    #[inline(always)]
    fn default() -> Fir1Coeff10 {
        <crate::RegValueT<Fir1Coeff10_SPEC> as RegisterValue<_>>::new(1072381058)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff11_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff11_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 11"]
pub type Fir1Coeff11 = crate::RegValueT<Fir1Coeff11_SPEC>;

impl Fir1Coeff11 {
    #[doc = "Filter taps 22 and 32 coefficient (default value 1326)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff11_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 23 and 31 coefficient (default value 172)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff11_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            16,
            0x3fff,
            1,
            0,
            u16,
            u16,
            Fir1Coeff11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Fir1Coeff11 {
    #[inline(always)]
    fn default() -> Fir1Coeff11 {
        <crate::RegValueT<Fir1Coeff11_SPEC> as RegisterValue<_>>::new(11273518)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff12_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff12_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 12"]
pub type Fir1Coeff12 = crate::RegValueT<Fir1Coeff12_SPEC>;

impl Fir1Coeff12 {
    #[doc = "Filter taps 24 and 30 coefficient (default value -2191)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff12_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 25 and 29 coefficient (default value -770)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff12_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            16,
            0x3fff,
            1,
            0,
            u16,
            u16,
            Fir1Coeff12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Fir1Coeff12 {
    #[inline(always)]
    fn default() -> Fir1Coeff12 {
        <crate::RegValueT<Fir1Coeff12_SPEC> as RegisterValue<_>>::new(1023293297)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fir1Coeff13_SPEC;
impl crate::sealed::RegSpec for Fir1Coeff13_SPEC {
    type DataType = u32;
}

#[doc = "FIR 1 coefficients 13"]
pub type Fir1Coeff13 = crate::RegValueT<Fir1Coeff13_SPEC>;

impl Fir1Coeff13 {
    #[doc = "Filter taps 26 and 28 coefficient (default value 4859)."]
    #[inline(always)]
    pub fn data0(
        self,
    ) -> crate::common::RegisterField<0, 0x3fff, 1, 0, u16, u16, Fir1Coeff13_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3fff,1,0,u16,u16,Fir1Coeff13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Filter taps 27 (center tap) coefficient (default value 8191)."]
    #[inline(always)]
    pub fn data1(
        self,
    ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Fir1Coeff13_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            16,
            0x3fff,
            1,
            0,
            u16,
            u16,
            Fir1Coeff13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Fir1Coeff13 {
    #[inline(always)]
    fn default() -> Fir1Coeff13 {
        <crate::RegValueT<Fir1Coeff13_SPEC> as RegisterValue<_>>::new(536810235)
    }
}

#[doc = "PDM RX structure"]
#[non_exhaustive]
pub struct _Ch;

#[doc = "PDM RX structure"]
pub type Ch = &'static _Ch;

unsafe impl ::core::marker::Sync for _Ch {}
impl _Ch {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<ch::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Interface control"]
    #[inline(always)]
    pub const fn if_ctl(&self) -> &'static crate::common::Reg<ch::IfCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::IfCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "CIC control"]
    #[inline(always)]
    pub const fn cic_ctl(&self) -> &'static crate::common::Reg<ch::CicCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::CicCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "FIR 0 control"]
    #[inline(always)]
    pub const fn fir0_ctl(
        &self,
    ) -> &'static crate::common::Reg<ch::Fir0Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Fir0Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "FIR 1 control"]
    #[inline(always)]
    pub const fn fir1_ctl(
        &self,
    ) -> &'static crate::common::Reg<ch::Fir1Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Fir1Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "DC block control"]
    #[inline(always)]
    pub const fn dc_block_ctl(
        &self,
    ) -> &'static crate::common::Reg<ch::DcBlockCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::DcBlockCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "RX FIFO control"]
    #[inline(always)]
    pub const fn rx_fifo_ctl(
        &self,
    ) -> &'static crate::common::Reg<ch::RxFifoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::RxFifoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "RX FIFO status"]
    #[inline(always)]
    pub const fn rx_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<ch::RxFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::RxFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "RX FIFO read"]
    #[inline(always)]
    pub const fn rx_fifo_rd(
        &self,
    ) -> &'static crate::common::Reg<ch::RxFifoRd_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::RxFifoRd_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
            )
        }
    }

    #[doc = "RX FIFO silent read"]
    #[inline(always)]
    pub const fn rx_fifo_rd_silent(
        &self,
    ) -> &'static crate::common::Reg<ch::RxFifoRdSilent_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::RxFifoRdSilent_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(140usize),
            )
        }
    }

    #[doc = "Interrupt"]
    #[inline(always)]
    pub const fn intr_rx(&self) -> &'static crate::common::Reg<ch::IntrRx_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::IntrRx_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(192usize),
            )
        }
    }

    #[doc = "Interrupt set"]
    #[inline(always)]
    pub const fn intr_rx_set(
        &self,
    ) -> &'static crate::common::Reg<ch::IntrRxSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::IntrRxSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(196usize),
            )
        }
    }

    #[doc = "Interrupt mask"]
    #[inline(always)]
    pub const fn intr_rx_mask(
        &self,
    ) -> &'static crate::common::Reg<ch::IntrRxMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::IntrRxMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(200usize),
            )
        }
    }

    #[doc = "Interrupt masked"]
    #[inline(always)]
    pub const fn intr_rx_masked(
        &self,
    ) -> &'static crate::common::Reg<ch::IntrRxMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::IntrRxMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(204usize),
            )
        }
    }
}

unsafe impl AsPtr for _Ch {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ch {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctl_SPEC;
    impl crate::sealed::RegSpec for Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Control"]
    pub type Ctl = crate::RegValueT<Ctl_SPEC>;

    impl Ctl {
        #[doc = "PCM word size:\n\'0\': 8 bit.\n\'1\': 10 bit.\n\'2\': 12 bit.\n\'3\': 14 bit.\n\'4\': 16 bit.\n\'5\': 18 bit.\n\'6\': 20 bit.\n\'7\': 24 bit.\n\'8\': 32 bit.\n\'9\'-\'15\': Undefined."]
        #[inline(always)]
        pub fn word_size(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            ctl::WordSize,
            ctl::WordSize,
            Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                ctl::WordSize,
                ctl::WordSize,
                Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Word extension:\n\'0\': zero extension.\n\'1\': sign extension."]
        #[inline(always)]
        pub fn word_sign_extend(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x1,
            1,
            0,
            ctl::WordSignExtend,
            ctl::WordSignExtend,
            Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x1,
                1,
                0,
                ctl::WordSignExtend,
                ctl::WordSignExtend,
                Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Receiver enable:\n\'0\': Disabled. If a receiver is disabled, all non-retained MMIO registers (e.g. the RX_FIFO_STATUS and INTR_RX registers) have their fields reset to their default value.\n\n\'1\': Enabled.\n\nNote: when all receivers are disabled, the SRAMs are driven into low power mode, if supported by the SRAM. When exiting such low power mode software needs to allow for a certain power up time before SRAM can be used, i.e. before ACTIVE can be asserted. The power up time is equivalent to the system SRAM power up time specified in the CPUSS.RAM_PWR_DELAY_CTL register."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Ctl {
        #[inline(always)]
        fn default() -> Ctl {
            <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(256)
        }
    }
    pub mod ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WordSize_SPEC;
        pub type WordSize = crate::EnumBitfieldStruct<u8, WordSize_SPEC>;
        impl WordSize {
            #[doc = "N/A"]
            pub const SIZE_8: Self = Self::new(0);

            #[doc = "N/A"]
            pub const SIZE_10: Self = Self::new(1);

            #[doc = "N/A"]
            pub const SIZE_12: Self = Self::new(2);

            #[doc = "N/A"]
            pub const SIZE_14: Self = Self::new(3);

            #[doc = "N/A"]
            pub const SIZE_16: Self = Self::new(4);

            #[doc = "N/A"]
            pub const SIZE_18: Self = Self::new(5);

            #[doc = "N/A"]
            pub const SIZE_20: Self = Self::new(6);

            #[doc = "N/A"]
            pub const SIZE_24: Self = Self::new(7);

            #[doc = "N/A"]
            pub const SIZE_32: Self = Self::new(8);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WordSignExtend_SPEC;
        pub type WordSignExtend = crate::EnumBitfieldStruct<u8, WordSignExtend_SPEC>;
        impl WordSignExtend {
            #[doc = "N/A"]
            pub const ZERO_EXTEND: Self = Self::new(0);

            #[doc = "N/A"]
            pub const SIGN_EXTEND: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IfCtl_SPEC;
    impl crate::sealed::RegSpec for IfCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Interface control"]
    pub type IfCtl = crate::RegValueT<IfCtl_SPEC>;

    impl IfCtl {
        #[doc = "Interface sample delay. This field specifies when a PDM value is captured, expressed in clk_if clock cycles. \n\nWhen CLOCK_CTL.HALVE=0:\n\'0\': Capture PDM value 1 clk_if cycle after the rising edge of clk_pdm.\n\'1\': Capture PDM value 2 clk_if cycles after the rising edge of clk_pdm.\n...\n\'255\': Capture PDM value 256 clk_if cycles after the rising edge of clk_pdm.\n\nWhen CLOCK_CTL.HALVE=1:\n\'0\': Capture PDM value 1 and 2 clk_if cycles after the rising edge of clk_pdm.\n\'1\': Capture PDM value 3 and 4 clk_if cycles after the rising edge of clk_pdm.\n...\n\'255\': Capture PDM value 511 and 512 clk_if cycles after the rising edge of clk_pdm.\n\nSAMPLE_DELAY should be set such that the clk_if capture edge is at the middle point between pdm_clk_out edges. Under ideal conditions the middle point is 1/4 of the PDM interface period for the first/even/left channel, and 3/4 of the PDM interface period for the second/odd/right channel, which corresponds to the following programmings:\n\nSAMPLE_DELAY(left)=((CLOCK_DIV+1)/4) - 1\nSAMPLE_DELAY(right)=(3*(CLOCK_DIV+1)/4) - 1\n\nIn practice, due to the roundtrip delay, SAMPLE_DELAY may be set to a later point with respect to the ideal middle point. \n\nNote: in all cases a SAMPLE_DELAY value that brings the capture edge close to the pdm_clk_out edges should be avoided."]
        #[inline(always)]
        pub fn sample_delay(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, IfCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,IfCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IfCtl {
        #[inline(always)]
        fn default() -> IfCtl {
            <crate::RegValueT<IfCtl_SPEC> as RegisterValue<_>>::new(3)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CicCtl_SPEC;
    impl crate::sealed::RegSpec for CicCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "CIC control"]
    pub type CicCtl = crate::RegValueT<CicCtl_SPEC>;

    impl CicCtl {
        #[doc = "CIC filter decimation. The CIC filter PCM frequency is a fraction of the PDM frequency:\n\'0\': CIC filter PCM frequency is 1/2 * PDM frequency. CIC PCM values are in the range \\[-0x10, 0x10\\].\n\'1\': CIC filter PCM frequency is 1/4 * PDM frequency. CIC PCM values are in the range \\[-0x200, 0x200\\].\n\'2\': CIC filter PCM frequency is 1/8 * PDM frequency. CIC PCM values are in the range \\[-0x4000, 0x4000\\].\n\'3\': CIC filter PCM frequency is 1/16 * PDM frequency. CIC PCM values are in the range \\[-0x8:0000, 0x8:0000\\].\n\'4\': CIC filter PCM frequency is 1/32 * PDM frequency. CIC PCM values are in the range \\[-0x100:0000, 0x100:0000\\].\n\'5\'-\'7\': Illegal values.\n\nNote: The CIC filter functionality includes offsetting logic to ensure that \'digital silence\' on the PDM interface (an alternating pattern of \'0\', \'1\', \'0\', \'1\' ... PDM  values) results in CIC filter PCM values of \'0\'. Similarly, a pattern of \'0\', \'0\', \'0\', ... PDM values results in minimum CIC PCM value (-0x100:0000 when DECIMATION is \'4\') and a pattern of \'1\', \'1\', \'1\', ... PDM values results in maximum CIC PCM value (0x100:0000 when DECIMATION is \'4\').\n\nNote: The IP\'s desired \'clk_sys\' frequency is a function of the PDM interface clock, the CIC filter decimation (CIC_CTL.DECIM_CODE\\[\\]) and the FIR filter decimation (FIR_CTL.DECIM_CODE\\[\\])."]
        #[inline(always)]
        pub fn decim_code(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            cic_ctl::DecimCode,
            cic_ctl::DecimCode,
            CicCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                cic_ctl::DecimCode,
                cic_ctl::DecimCode,
                CicCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CicCtl {
        #[inline(always)]
        fn default() -> CicCtl {
            <crate::RegValueT<CicCtl_SPEC> as RegisterValue<_>>::new(4)
        }
    }
    pub mod cic_ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DecimCode_SPEC;
        pub type DecimCode = crate::EnumBitfieldStruct<u8, DecimCode_SPEC>;
        impl DecimCode {
            #[doc = "N/A"]
            pub const DECIM_2: Self = Self::new(0);

            #[doc = "N/A"]
            pub const DECIM_4: Self = Self::new(1);

            #[doc = "N/A"]
            pub const DECIM_8: Self = Self::new(2);

            #[doc = "N/A"]
            pub const DECIM_16: Self = Self::new(3);

            #[doc = "This is the default value and the most realistic value (together with the value \'3\'). Typically, an overall decimation (or oversample rate (OSR)) of 64 is used, and this is achieved with the default CIC and FIR decimation values."]
            pub const DECIM_32: Self = Self::new(4);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fir0Ctl_SPEC;
    impl crate::sealed::RegSpec for Fir0Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "FIR 0 control"]
    pub type Fir0Ctl = crate::RegValueT<Fir0Ctl_SPEC>;

    impl Fir0Ctl {
        #[doc = "FIR filter decimation. The FIR filter PCM frequency is a fraction of the CIC filter PCM frequency:\n\'0\': FIR 0 filter PCM frequency is 1 * CIC filter PCM frequency. The FIR 0 filter is performed for every CIC filter PCM sample.\n\'1\': FIR 0 filter PCM frequency is 1/2 * CIC filter PCM frequency. The FIR 0 filter is performed for every second CIC filter PCM sample.\n\'2\': FIR 0 filter PCM frequency is 1/3 * CIC filter PCM frequency. The FIR 0 filter is performed for every third CIC filter PCM sample.\n\'3\': FIR 0 filter PCM frequency is 1/4 * CIC filter PCM frequency. The FIR 0 filter is performed for every fourth CIC filter PCM sample.\n\'4\': FIR 0 filter PCM frequency is 1/5 * CIC filter PCM frequency. The FIR 0 filter is performed for every fifth CIC filter PCM sample."]
        #[inline(always)]
        pub fn decim3(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            fir0_ctl::Decim3,
            fir0_ctl::Decim3,
            Fir0Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                fir0_ctl::Decim3,
                fir0_ctl::Decim3,
                Fir0Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIR 0 filter PCM scaling. FIR 0 filter PCM values (fir0_pcm\\[44:0\\]) are scaled (right shifted, rounded and clipped) to 26-bit signed PCM values (fir0_scaled_pcm\\[25:0\\]). These 26-bit PCM values are input to the FIR 1 filter. SCALE specifies the right shift amount (and performs a rounding):\n\'0\': fir0_scaled_pcm = CLIP26 (fir0_pcm\\[44:0\\]).\n\'1\': fir0_scaled_pcm = CLIP26 (fir0_pcm\\[44:1\\] + fir0_pcm\\[0\\]).\n...\n\'31\': fir0_scaled_pcm = CLIP26 (fir0_pcm\\[44:31\\] + fir0_pcm\\[30\\]).\n\nWith CLIP26(a) defined as:\n   if      (a >= 0x1ff:ffff) result =  0x1ff:ffff;\n   else if (a < -0x200:0000) result = -0x200:0000;\n   else                      result = a;\n\nNote: Clipping is not necessary for larger SCALE values, as the scaled value is guarneteed to be within the 26-bit signed integer range."]
        #[inline(always)]
        pub fn scale(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x1f,
            1,
            0,
            fir0_ctl::Scale,
            fir0_ctl::Scale,
            Fir0Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x1f,
                1,
                0,
                fir0_ctl::Scale,
                fir0_ctl::Scale,
                Fir0Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIR 0 filter coefficient enable (does NOT effect FIR filter scaling and FIR filter decimation):\n\'0\': Disabled. The middle FIR filter coefficient (16th coefficient, or tap 15 in \\[0:29\\] range) is \'1\' and all other FIR filter coefficients are \'0\'; i.e. the FIR filter is a pass through filter and the filter gain is \'1\'.\n   fir0_pcm\\[44:0\\] = cic_pcm\\[25:0\\] (with sign extension)\n\'1\': Enabled.\n\nNote: This filter is disabled by default, and typically only used for sample frequencies (Fs) of 8 and 16 kHz."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Fir0Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Fir0Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Fir0Ctl {
        #[inline(always)]
        fn default() -> Fir0Ctl {
            <crate::RegValueT<Fir0Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod fir0_ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Decim3_SPEC;
        pub type Decim3 = crate::EnumBitfieldStruct<u8, Decim3_SPEC>;
        impl Decim3 {
            #[doc = "N/A"]
            pub const DECIM_1: Self = Self::new(0);

            #[doc = "N/A"]
            pub const DECIM_2: Self = Self::new(1);

            #[doc = "N/A"]
            pub const DECIM_3: Self = Self::new(2);

            #[doc = "N/A"]
            pub const DECIM_4: Self = Self::new(3);

            #[doc = "N/A"]
            pub const DECIM_5: Self = Self::new(4);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Scale_SPEC;
        pub type Scale = crate::EnumBitfieldStruct<u8, Scale_SPEC>;
        impl Scale {
            #[doc = "N/A"]
            pub const SCALE_0: Self = Self::new(0);

            #[doc = "N/A"]
            pub const SCALE_1: Self = Self::new(1);

            #[doc = "N/A"]
            pub const SCALE_31: Self = Self::new(31);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fir1Ctl_SPEC;
    impl crate::sealed::RegSpec for Fir1Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "FIR 1 control"]
    pub type Fir1Ctl = crate::RegValueT<Fir1Ctl_SPEC>;

    impl Fir1Ctl {
        #[doc = "FIR 1 filter decimation. The FIR filter PCM frequency is a fraction of the FIR0 filter PCM frequency:\n\'0\': FIR 1 filter PCM frequency is 1 * FIR 0 filter PCM frequency. The FIR filter is performed for every FIR 0 filter PCM sample.\n\'1\': FIR 1 filter PCM frequency is 1/2 * FIR 0 filter PCM frequency. The FIR filter is performed for every second FIR 0 filter PCM sample.\n\'2\': FIR 1 filter PCM frequency is 1/3 * FIR 0 filter PCM frequency. The FIR filter is performed for every third FIR 0 filter PCM sample.\n\'3\': FIR 1 filter PCM frequency is 1/4 * FIR 0 filter PCM frequency. The FIR filter is performed for every fourth FIR 0 filter PCM sample."]
        #[inline(always)]
        pub fn decim2(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            fir1_ctl::Decim2,
            fir1_ctl::Decim2,
            Fir1Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                fir1_ctl::Decim2,
                fir1_ctl::Decim2,
                Fir1Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIR 1 filter PCM scaling. FIR filter PCM values (fir1_pcm\\[43:0\\]) are scaled (right shifted, rounded and clipped) to 24-bit signed PCM values (fir1_scaled_pcm\\[23:0\\]). These 24-bit PCM values are input to the DC blocker. SCALE specifies the right shift amount (and performs a rounding):\n\'0\': fir1_scaled_pcm = CLIP24 (fir1_pcm\\[43:0\\]).\n\'1\': fir1_scaled_pcm = CLIP24 (fir1_pcm\\[43:1\\] + fir1_pcm\\[0\\]).\n...\n\'31\': fir1_scaled_pcm = CLIP24 (fir1_pcm\\[43:31\\] + fir1_pcm\\[30\\]).\n\nWith CLIP24(a) defined as:\n   if      (a >= 0x7f:ffff) result =  0x7f:ffff;\n   else if (a < -0x80:0000) result = -0x80:0000;\n   else                     result = a;\n\nNote: Clipping is not necessary for larger SCALE values, as the scaled value is guarneteed to be within the 24-bit signed integer range."]
        #[inline(always)]
        pub fn scale(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x1f,
            1,
            0,
            fir1_ctl::Scale,
            fir1_ctl::Scale,
            Fir1Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x1f,
                1,
                0,
                fir1_ctl::Scale,
                fir1_ctl::Scale,
                Fir1Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIR 1 filter coefficient enable (does NOT effect FIR filter scaling and FIR filter decimation):\n\'0\': Disabled. The middle FIR filter coefficient (28th coefficient, or tap 27 in \\[0:54\\] range) is \'1\' and all other FIR filter coefficients are \'0\'; i.e. the FIR filter is a pass through filter and the filter gain is \'1\'.\n   fir1_pcm\\[43:0\\] = fir0_scaled_pcm\\[25:0\\] (with sign extension)\n\'1\': Enabled.\n\nNote: Disabling of the filter functionality is provided for debug purposes."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Fir1Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Fir1Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Fir1Ctl {
        #[inline(always)]
        fn default() -> Fir1Ctl {
            <crate::RegValueT<Fir1Ctl_SPEC> as RegisterValue<_>>::new(2147487489)
        }
    }
    pub mod fir1_ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Decim2_SPEC;
        pub type Decim2 = crate::EnumBitfieldStruct<u8, Decim2_SPEC>;
        impl Decim2 {
            #[doc = "N/A"]
            pub const DECIM_1: Self = Self::new(0);

            #[doc = "N/A"]
            pub const DECIM_2: Self = Self::new(1);

            #[doc = "N/A"]
            pub const DECIM_3: Self = Self::new(2);

            #[doc = "N/A"]
            pub const DECIM_4: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Scale_SPEC;
        pub type Scale = crate::EnumBitfieldStruct<u8, Scale_SPEC>;
        impl Scale {
            #[doc = "N/A"]
            pub const SCALE_0: Self = Self::new(0);

            #[doc = "N/A"]
            pub const SCALE_1: Self = Self::new(1);

            #[doc = "N/A"]
            pub const SCALE_31: Self = Self::new(31);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DcBlockCtl_SPEC;
    impl crate::sealed::RegSpec for DcBlockCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "DC block control"]
    pub type DcBlockCtl = crate::RegValueT<DcBlockCtl_SPEC>;

    impl DcBlockCtl {
        #[doc = "DC blocker coefficient. The DC blocker is defined as:\n\ndc_block_state_scaled(n-1) = \n       dc_block_state(n-1) \n     - (dc_block_state(n-1) >> (12-CODE))\ndc_block_state(n)          = CLIP37 (\n       2^13 * (fir1_scaled_pcm(n) - fir1_scaled_pcm(n-1))\n     + dc_block_state_scaled(n-1))\ndc_block_pcm(n)            = dc_block_state(n) >> 13\n\nThis first step is a scaling step of the DC block state. It effectively multiplies the DC block state with a variable \'alpha\' that is close to \'1\': \n\'0\': alpha = 1 - (1/2^(12-0)) = 0.999755859.\n\'1\': alpha = 1 - (1/2^(12-1)) = 0.999511719.\n\'2\': alpha = 1 - (1/2^(12-2)) = 0.999023438.\n\'3\': alpha = 1 - (1/2^(12-3)) = 0.998046875.\n\'4\': alpha = 1 - (1/2^(12-4)) = 0.99609375.\n\'5\': alpha = 1 - (1/2^(12-5)) = 0.9921875.\n\'6\': alpha = 1 - (1/2^(12-6)) = 0.984375.\n\'7\': alpha = 1 - (1/2^(12-7)) = 0.96875."]
        #[inline(always)]
        pub fn code(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            dc_block_ctl::Code,
            dc_block_ctl::Code,
            DcBlockCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                dc_block_ctl::Code,
                dc_block_ctl::Code,
                DcBlockCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DC blocker enable:\n\'0\': Disabled. The functionality is defined as:\ndc_block_pcm(n) = fir1_scaled_pcm(n)\n\'1\': Enabled. The functionality is as specified by the CODE field.\n\nNote: disabling of the DC blocker filter functionality is provided for debug purposes."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DcBlockCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DcBlockCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DcBlockCtl {
        #[inline(always)]
        fn default() -> DcBlockCtl {
            <crate::RegValueT<DcBlockCtl_SPEC> as RegisterValue<_>>::new(2147483649)
        }
    }
    pub mod dc_block_ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Code_SPEC;
        pub type Code = crate::EnumBitfieldStruct<u8, Code_SPEC>;
        impl Code {
            #[doc = "N/A"]
            pub const CODE_1: Self = Self::new(0);

            #[doc = "N/A"]
            pub const CODE_2: Self = Self::new(1);

            #[doc = "N/A"]
            pub const CODE_4: Self = Self::new(2);

            #[doc = "N/A"]
            pub const CODE_8: Self = Self::new(3);

            #[doc = "N/A"]
            pub const CODE_16: Self = Self::new(4);

            #[doc = "N/A"]
            pub const CODE_32: Self = Self::new(5);

            #[doc = "N/A"]
            pub const CODE_64: Self = Self::new(6);

            #[doc = "N/A"]
            pub const CODE_128: Self = Self::new(7);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxFifoCtl_SPEC;
    impl crate::sealed::RegSpec for RxFifoCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "RX FIFO control"]
    pub type RxFifoCtl = crate::RegValueT<RxFifoCtl_SPEC>;

    impl RxFifoCtl {
        #[doc = "Trigger level. When the RX FIFO has more entries than the number of this field, a receiver trigger event is generated:\n- INTR_RX.FIFO_TRIGGER = (# FIFO entries > TRIGGER_LEVEL)"]
        #[inline(always)]
        pub fn trigger_level(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            rx_fifo_ctl::TriggerLevel,
            rx_fifo_ctl::TriggerLevel,
            RxFifoCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                rx_fifo_ctl::TriggerLevel,
                rx_fifo_ctl::TriggerLevel,
                RxFifoCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Freeze functionality:\n\'0\': HW writes to the RX FIFO and advances the FIFO write pointer.\n\'1\': HW writes from the RX FIFO have no effect: freeze will not advance the FIFO write pointer.\n\nNote: This functionality is intended for debugging purposes."]
        #[inline(always)]
        pub fn freeze(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, RxFifoCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,RxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RxFifoCtl {
        #[inline(always)]
        fn default() -> RxFifoCtl {
            <crate::RegValueT<RxFifoCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod rx_fifo_ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct TriggerLevel_SPEC;
        pub type TriggerLevel = crate::EnumBitfieldStruct<u8, TriggerLevel_SPEC>;
        impl TriggerLevel {
            #[doc = "N/A"]
            pub const EMPTY: Self = Self::new(0);

            #[doc = "N/A"]
            pub const USED_1: Self = Self::new(1);

            #[doc = "N/A"]
            pub const USED_63: Self = Self::new(63);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxFifoStatus_SPEC;
    impl crate::sealed::RegSpec for RxFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "RX FIFO status"]
    pub type RxFifoStatus = crate::RegValueT<RxFifoStatus_SPEC>;

    impl RxFifoStatus {
        #[doc = "Number of used/occupied entries in the RX FIFO. The field value is in the range \\[0, 64\\]. When \'0\', the FIFO is empty. When \'64\', the FIFO is full."]
        #[inline(always)]
        pub fn used(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, RxFifoStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,RxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "RX FIFO read pointer: FIFO location from which a data is read.\n\nNote: This functionality is intended for debugging purposes."]
        #[inline(always)]
        pub fn rd_ptr(
            self,
        ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, RxFifoStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                16,
                0x3f,
                1,
                0,
                u8,
                u8,
                RxFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "RX FIFO write pointer: FIFO location at which a new data is written by the hardware.\n\nNote: This functionality is intended for debugging purposes."]
        #[inline(always)]
        pub fn wr_ptr(
            self,
        ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, RxFifoStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                24,
                0x3f,
                1,
                0,
                u8,
                u8,
                RxFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxFifoStatus {
        #[inline(always)]
        fn default() -> RxFifoStatus {
            <crate::RegValueT<RxFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxFifoRd_SPEC;
    impl crate::sealed::RegSpec for RxFifoRd_SPEC {
        type DataType = u32;
    }

    #[doc = "RX FIFO read"]
    pub type RxFifoRd = crate::RegValueT<RxFifoRd_SPEC>;

    impl RxFifoRd {
        #[doc = "Data (PCM sample) read from the RX FIFO. Reading removes the data from the RX FIFO; i.e. behavior is similar to that of a POP operation (RX_FIFO_STATUS.RD_PTR is incremented and RX_FIFO_STATUS.USED is decremented). The read data (DATA) is right aligned (unused bit positions follow the specified sign extension per CTL.WORD_SIGN_EXTEND) when it is read from the FIFO entry (data\\[23:0\\]):\n- 8 bit, DATA\\[7:0\\] = data\\[23:16\\].\n- 10 bit, DATA\\[9:0\\] = data\\[23:14\\].\n- 12 bit, DATA\\[11:0\\] = data\\[23:12\\].\n- 14 bit, DATA\\[13:0\\] = data\\[23:10\\].\n- 16 bit, DATA\\[15:0\\] = data\\[23:8\\].\n- 18 bit, DATA\\[17:0\\] = data\\[23:6\\].\n- 20 bit, DATA\\[19:0\\] = data\\[23:4\\].\n- 24 bit, DATA\\[23:0\\] = data\\[23:0\\].\n- 32 bit, DATA\\[31:0\\] = data\\[23:0\\] << 8.\n\nNote: Reading from an empty RX FIFO activates INTR_RX.FIFO_UNDERFLOW."]
        #[inline(always)]
        pub fn data(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RxFifoRd_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RxFifoRd_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxFifoRd {
        #[inline(always)]
        fn default() -> RxFifoRd {
            <crate::RegValueT<RxFifoRd_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxFifoRdSilent_SPEC;
    impl crate::sealed::RegSpec for RxFifoRdSilent_SPEC {
        type DataType = u32;
    }

    #[doc = "RX FIFO silent read"]
    pub type RxFifoRdSilent = crate::RegValueT<RxFifoRdSilent_SPEC>;

    impl RxFifoRdSilent {
        #[doc = "Data (PCM sample) read from the RX FIFO. Reading will NOT remove the data  from the RX FIFO; i.e. behavior is similar to that of a PEEK operation. See RX_FIFO_RD for data alignment.\n\nNote: Reading from an empty RX FIFO activates INTR.RX_FIFO_UNDERFLOW (the read returns 0xffff:ffff).\n\nNote: This functionality is intended for debugging purposes."]
        #[inline(always)]
        pub fn data(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RxFifoRdSilent_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RxFifoRdSilent_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxFifoRdSilent {
        #[inline(always)]
        fn default() -> RxFifoRdSilent {
            <crate::RegValueT<RxFifoRdSilent_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrRx_SPEC;
    impl crate::sealed::RegSpec for IntrRx_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt"]
    pub type IntrRx = crate::RegValueT<IntrRx_SPEC>;

    impl IntrRx {
        #[doc = "HW sets this field to \'1\', when a RX trigger is generated."]
        #[inline(always)]
        pub fn fifo_trigger(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRx_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1\', when writing to a full RX FIFO (RX_FIFO_STATUS.USED is \'64\')."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRx_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1\', when reading from an empty RX FIFO (RX_FIFO_STATUS.USED is \'0\')."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRx_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1\', when CIC filter PCM samples are produced at a faster rate than the FIR filter can process them. This is an indication that the IP system frequency is too low.\n\nNote: This functionality is intended for debugging purposes."]
        #[inline(always)]
        pub fn fir_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrRx_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1\', when PDM samples are generated too fast by the interface logic (interface overflow). This may be an indication that the IP system frequency is too low wrt. the interface frequency (a SW configuration error). The interface overflow is a non-recoverable error and requires SW disabling (CTL.ENABLED) of the receiver clearing INTR_RX.IF_OVERFLOW to \'0\' does not resolve the interface underflow).\n\nNote: This functionality is intended for debug purposes."]
        #[inline(always)]
        pub fn if_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRx_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrRx {
        #[inline(always)]
        fn default() -> IntrRx {
            <crate::RegValueT<IntrRx_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrRxSet_SPEC;
    impl crate::sealed::RegSpec for IntrRxSet_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt set"]
    pub type IntrRxSet = crate::RegValueT<IntrRxSet_SPEC>;

    impl IntrRxSet {
        #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_trigger(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fir_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn if_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrRxSet {
        #[inline(always)]
        fn default() -> IntrRxSet {
            <crate::RegValueT<IntrRxSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrRxMask_SPEC;
    impl crate::sealed::RegSpec for IntrRxMask_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt mask"]
    pub type IntrRxMask = crate::RegValueT<IntrRxMask_SPEC>;

    impl IntrRxMask {
        #[doc = "Mask for corresponding field in INTR_RX register."]
        #[inline(always)]
        pub fn fifo_trigger(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for corresponding field in INTR_RX register."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for corresponding field in INTR_RX register."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for corresponding field in INTR_RX register."]
        #[inline(always)]
        pub fn fir_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for corresponding field in INTR_RX register."]
        #[inline(always)]
        pub fn if_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrRxMask {
        #[inline(always)]
        fn default() -> IntrRxMask {
            <crate::RegValueT<IntrRxMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrRxMasked_SPEC;
    impl crate::sealed::RegSpec for IntrRxMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt masked"]
    pub type IntrRxMasked = crate::RegValueT<IntrRxMasked_SPEC>;

    impl IntrRxMasked {
        #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
        #[inline(always)]
        pub fn fifo_trigger(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<0,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRxMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<1,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<2,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
        #[inline(always)]
        pub fn fir_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrRxMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<4,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
        #[inline(always)]
        pub fn if_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<8,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrRxMasked {
        #[inline(always)]
        fn default() -> IntrRxMasked {
            <crate::RegValueT<IntrRxMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
