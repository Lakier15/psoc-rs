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
#[doc = r"Programmable Threshold Comparator"]
unsafe impl ::core::marker::Send for super::Ptc {}
unsafe impl ::core::marker::Sync for super::Ptc {}
impl super::Ptc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "PTC Static Configuration"]
    #[inline(always)]
    pub const fn sta(self) -> crate::ptc::Sta {
        unsafe { crate::ptc::_Sta::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(1024usize)) }
    }

    #[doc = "PTC Dynamic Configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub fn r#dyn(self) -> &'static crate::common::ClusterRegisterArray<crate::ptc::_Dyn, 8, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x600usize))
        }
    }

    #[doc = "PTC Post Process (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub fn pp(self) -> &'static crate::common::ClusterRegisterArray<crate::ptc::_Pp, 2, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x700usize))
        }
    }

    #[doc = "PTC Trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn trim(self) -> crate::ptc::Trim {
        unsafe { crate::ptc::_Trim::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3840usize)) }
    }
}

#[doc = "PTC Static Configuration"]
#[non_exhaustive]
pub struct _Sta;

#[doc = "PTC Static Configuration"]
pub type Sta = &'static _Sta;

unsafe impl ::core::marker::Sync for _Sta {}
impl _Sta {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "PTC Configuration Register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<sta::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "PTC Status Register"]
    #[inline(always)]
    pub const fn comp_stat(
        &self,
    ) -> &'static crate::common::Reg<sta::CompStat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<sta::CompStat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Post Process Configuration register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn pp_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::PpCfg_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8usize))
        }
    }
}

unsafe impl AsPtr for _Sta {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod sta {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg_SPEC;
    impl crate::sealed::RegSpec for Cfg_SPEC {
        type DataType = u32;
    }

    #[doc = "PTC Configuration Register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "Operating mode for the comparator 0"]
        #[inline(always)]
        pub fn comp0_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            cfg::Comp0Mode,
            cfg::Comp0Mode,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                cfg::Comp0Mode,
                cfg::Comp0Mode,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Add 30mV hysteresis to the comparator 0\n0= Disable Hysteresis\n1= Enable Hysteresis"]
        #[inline(always)]
        pub fn comp0_hyst(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Comparator 0 output (for interrupt and trigger generation)"]
        #[inline(always)]
        pub fn comp0_out(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x3,
            1,
            0,
            cfg::Comp0Out,
            cfg::Comp0Out,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x3,
                1,
                0,
                cfg::Comp0Out,
                cfg::Comp0Out,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See COMP0_MODE"]
        #[inline(always)]
        pub fn comp1_mode(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            cfg::Comp1Mode,
            cfg::Comp1Mode,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                cfg::Comp1Mode,
                cfg::Comp1Mode,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See COMP0_HYST"]
        #[inline(always)]
        pub fn comp1_hyst(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "See COMP0_OUT"]
        #[inline(always)]
        pub fn comp1_out(
            self,
        ) -> crate::common::RegisterField<
            12,
            0x3,
            1,
            0,
            cfg::Comp1Out,
            cfg::Comp1Out,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0x3,
                1,
                0,
                cfg::Comp1Out,
                cfg::Comp1Out,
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
        pub struct Comp0Mode_SPEC;
        pub type Comp0Mode = crate::EnumBitfieldStruct<u8, Comp0Mode_SPEC>;
        impl Comp0Mode {
            #[doc = "Off"]
            pub const OFF: Self = Self::new(0);

            #[doc = "Ultra lowpower operating mode (quiscent current < 300nA, 7us response time to 100mV overdrive).\n\nThe comparator is biased using a local reference."]
            pub const ULP: Self = Self::new(1);

            #[doc = "Low Power operating mode  (quiscent current < 10uA, 1us response time to 100mV overdrive)."]
            pub const LP: Self = Self::new(2);

            #[doc = "Normal Power operating mode  (quiscent current < 150uA, 0.1us response time to 100mV overdrive)."]
            pub const NORMAL: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Comp0Out_SPEC;
        pub type Comp0Out = crate::EnumBitfieldStruct<u8, Comp0Out_SPEC>;
        impl Comp0Out {
            #[doc = "Disabled, no interrupts will be detected"]
            pub const DISABLE: Self = Self::new(0);

            #[doc = "Rising edge"]
            pub const RISING: Self = Self::new(1);

            #[doc = "Falling edge"]
            pub const FALLING: Self = Self::new(2);

            #[doc = "Both rising and falling edges"]
            pub const BOTH: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Comp1Mode_SPEC;
        pub type Comp1Mode = crate::EnumBitfieldStruct<u8, Comp1Mode_SPEC>;
        impl Comp1Mode {
            #[doc = "N/A"]
            pub const OFF: Self = Self::new(0);

            #[doc = "N/A"]
            pub const ULP: Self = Self::new(1);

            #[doc = "N/A"]
            pub const LP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const NORMAL: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Comp1Out_SPEC;
        pub type Comp1Out = crate::EnumBitfieldStruct<u8, Comp1Out_SPEC>;
        impl Comp1Out {
            #[doc = "N/A"]
            pub const DISABLE: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RISING: Self = Self::new(1);

            #[doc = "N/A"]
            pub const FALLING: Self = Self::new(2);

            #[doc = "N/A"]
            pub const BOTH: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CompStat_SPEC;
    impl crate::sealed::RegSpec for CompStat_SPEC {
        type DataType = u32;
    }

    #[doc = "PTC Status Register"]
    pub type CompStat = crate::RegValueT<CompStat_SPEC>;

    impl CompStat {
        #[doc = "Current output value of the comparator 0."]
        #[inline(always)]
        pub fn out0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CompStat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,CompStat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Current output value of the comparator 1."]
        #[inline(always)]
        pub fn out1(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, CompStat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,CompStat_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CompStat {
        #[inline(always)]
        fn default() -> CompStat {
            <crate::RegValueT<CompStat_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PpCfg_SPEC;
    impl crate::sealed::RegSpec for PpCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Post Process Configuration register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type PpCfg = crate::RegValueT<PpCfg_SPEC>;

    impl PpCfg {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn input_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            pp_cfg::InputSel,
            pp_cfg::InputSel,
            PpCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                pp_cfg::InputSel,
                pp_cfg::InputSel,
                PpCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PpCfg {
        #[inline(always)]
        fn default() -> PpCfg {
            <crate::RegValueT<PpCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod pp_cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct InputSel_SPEC;
        pub type InputSel = crate::EnumBitfieldStruct<u8, InputSel_SPEC>;
        impl InputSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Comparator 0 output"]
            pub const COMP_0: Self = Self::new(1);

            #[doc = "Comparator 1 output"]
            pub const COMP_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(3);
        }
    }
}

#[doc = "PTC Dynamic Configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Dyn;

#[doc = "PTC Dynamic Configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Dyn = &'static _Dyn;

unsafe impl ::core::marker::Sync for _Dyn {}
impl _Dyn {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "PTC Mux Configuration"]
    #[inline(always)]
    pub const fn mux_cfg(
        &self,
    ) -> &'static crate::common::Reg<r#dyn::MuxCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<r#dyn::MuxCfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }
}

unsafe impl AsPtr for _Dyn {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod r#dyn {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MuxCfg_SPEC;
    impl crate::sealed::RegSpec for MuxCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "PTC Mux Configuration"]
    pub type MuxCfg = crate::RegValueT<MuxCfg_SPEC>;

    impl MuxCfg {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn inp_mux_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1f,
            1,
            0,
            mux_cfg::InpMuxSel,
            mux_cfg::InpMuxSel,
            MuxCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1f,
                1,
                0,
                mux_cfg::InpMuxSel,
                mux_cfg::InpMuxSel,
                MuxCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn inn_mux_sel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x1f,
            1,
            0,
            mux_cfg::InnMuxSel,
            mux_cfg::InnMuxSel,
            MuxCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x1f,
                1,
                0,
                mux_cfg::InnMuxSel,
                mux_cfg::InnMuxSel,
                MuxCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MuxCfg {
        #[inline(always)]
        fn default() -> MuxCfg {
            <crate::RegValueT<MuxCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod mux_cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct InpMuxSel_SPEC;
        pub type InpMuxSel = crate::EnumBitfieldStruct<u8, InpMuxSel_SPEC>;
        impl InpMuxSel {
            #[doc = "CTBL0 GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const COREIO_0: Self = Self::new(0);

            #[doc = "CTBL0 GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const COREIO_1: Self = Self::new(1);

            #[doc = "CTBL0 GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const COREIO_2: Self = Self::new(2);

            #[doc = "CTBL0 GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const COREIO_3: Self = Self::new(3);

            #[doc = "CTBL1 GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const COREIO_4: Self = Self::new(4);

            #[doc = "CTBL1 GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const COREIO_5: Self = Self::new(5);

            #[doc = "CTBL1 GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const COREIO_6: Self = Self::new(6);

            #[doc = "CTBL1 GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const COREIO_7: Self = Self::new(7);

            #[doc = "CTBL0 Opamp0 Output"]
            pub const CTBL_0_OA_0: Self = Self::new(8);

            #[doc = "CTBL0 Opamp1 Output"]
            pub const CTBL_0_OA_1: Self = Self::new(9);

            #[doc = "CTBL1 Opamp0 Output"]
            pub const CTBL_1_OA_0: Self = Self::new(10);

            #[doc = "CTBL1 Opamp1 Output"]
            pub const CTBL_1_OA_1: Self = Self::new(11);

            #[doc = "DAC0 output"]
            pub const VREF_0: Self = Self::new(12);

            #[doc = "DAC1 output"]
            pub const VREF_1: Self = Self::new(13);

            #[doc = "PRB VREF0 output"]
            pub const VREF_2: Self = Self::new(14);

            #[doc = "PRB VREF1 output"]
            pub const VREF_3: Self = Self::new(15);

            #[doc = "SAR/PTC GPIO Pin 0.  See product datasheet for specific pin number."]
            pub const GPIO_0: Self = Self::new(16);

            #[doc = "SAR/PTC GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const GPIO_1: Self = Self::new(17);

            #[doc = "SAR/PTC GPIO Pin 2.  See product datasheet for specific pin number."]
            pub const GPIO_2: Self = Self::new(18);

            #[doc = "SAR/PTC GPIO Pin 3.  See product datasheet for specific pin number."]
            pub const GPIO_3: Self = Self::new(19);

            #[doc = "SAR/PTC GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const GPIO_4: Self = Self::new(20);

            #[doc = "SAR/PTC GPIO Pin 5.  See product datasheet for specific pin number."]
            pub const GPIO_5: Self = Self::new(21);

            #[doc = "SAR/PTC GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const GPIO_6: Self = Self::new(22);

            #[doc = "SAR/PTC GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const GPIO_7: Self = Self::new(23);

            #[doc = "N/A"]
            pub const RESEREVED_0: Self = Self::new(24);

            #[doc = "N/A"]
            pub const RESEREVED_1: Self = Self::new(25);

            #[doc = "N/A"]
            pub const RESEREVED_2: Self = Self::new(26);

            #[doc = "N/A"]
            pub const RESEREVED_3: Self = Self::new(27);

            #[doc = "N/A"]
            pub const RESEREVED_4: Self = Self::new(28);

            #[doc = "N/A"]
            pub const RESEREVED_5: Self = Self::new(29);

            #[doc = "N/A"]
            pub const RESEREVED_6: Self = Self::new(30);

            #[doc = "N/A"]
            pub const RESEREVED_7: Self = Self::new(31);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct InnMuxSel_SPEC;
        pub type InnMuxSel = crate::EnumBitfieldStruct<u8, InnMuxSel_SPEC>;
        impl InnMuxSel {
            #[doc = "CTBL0 GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const COREIO_0: Self = Self::new(0);

            #[doc = "CTBL0 GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const COREIO_1: Self = Self::new(1);

            #[doc = "CTBL0 GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const COREIO_2: Self = Self::new(2);

            #[doc = "CTBL0 GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const COREIO_3: Self = Self::new(3);

            #[doc = "CTBL1 GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const COREIO_4: Self = Self::new(4);

            #[doc = "CTBL1 GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const COREIO_5: Self = Self::new(5);

            #[doc = "CTBL1 GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const COREIO_6: Self = Self::new(6);

            #[doc = "CTBL1 GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const COREIO_7: Self = Self::new(7);

            #[doc = "CTBL0 Opamp0 Output"]
            pub const CTBL_0_OA_0: Self = Self::new(8);

            #[doc = "CTBL0 Opamp1 Output"]
            pub const CTBL_0_OA_1: Self = Self::new(9);

            #[doc = "CTBL1 Opamp0 Output"]
            pub const CTBL_1_OA_0: Self = Self::new(10);

            #[doc = "CTBL1 Opamp1 Output"]
            pub const CTBL_1_OA_1: Self = Self::new(11);

            #[doc = "DAC0 output"]
            pub const VREF_0: Self = Self::new(12);

            #[doc = "DAC1 output"]
            pub const VREF_1: Self = Self::new(13);

            #[doc = "PRB VREF0 output"]
            pub const VREF_2: Self = Self::new(14);

            #[doc = "PRB VREF1 output"]
            pub const VREF_3: Self = Self::new(15);

            #[doc = "SAR/PTC GPIO Pin 0.  See product datasheet for specific pin number."]
            pub const GPIO_0: Self = Self::new(16);

            #[doc = "SAR/PTC GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const GPIO_1: Self = Self::new(17);

            #[doc = "SAR/PTC GPIO Pin 2.  See product datasheet for specific pin number."]
            pub const GPIO_2: Self = Self::new(18);

            #[doc = "SAR/PTC GPIO Pin 3.  See product datasheet for specific pin number."]
            pub const GPIO_3: Self = Self::new(19);

            #[doc = "SAR/PTC GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const GPIO_4: Self = Self::new(20);

            #[doc = "SAR/PTC GPIO Pin 5.  See product datasheet for specific pin number."]
            pub const GPIO_5: Self = Self::new(21);

            #[doc = "SAR/PTC GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const GPIO_6: Self = Self::new(22);

            #[doc = "SAR/PTC GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const GPIO_7: Self = Self::new(23);

            #[doc = "N/A"]
            pub const RESEREVED_0: Self = Self::new(24);

            #[doc = "N/A"]
            pub const RESEREVED_1: Self = Self::new(25);

            #[doc = "N/A"]
            pub const RESEREVED_2: Self = Self::new(26);

            #[doc = "N/A"]
            pub const RESEREVED_3: Self = Self::new(27);

            #[doc = "N/A"]
            pub const RESEREVED_4: Self = Self::new(28);

            #[doc = "N/A"]
            pub const RESEREVED_5: Self = Self::new(29);

            #[doc = "N/A"]
            pub const RESEREVED_6: Self = Self::new(30);

            #[doc = "N/A"]
            pub const RESEREVED_7: Self = Self::new(31);
        }
    }
}

#[doc = "PTC Post Process (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Pp;

#[doc = "PTC Post Process (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Pp = &'static _Pp;

unsafe impl ::core::marker::Sync for _Pp {}
impl _Pp {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Post Processing configuration"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<pp::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<pp::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Post Processing frame"]
    #[inline(always)]
    pub const fn frame(&self) -> &'static crate::common::Reg<pp::Frame_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<pp::Frame_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Post Processing threshold"]
    #[inline(always)]
    pub const fn threshold(
        &self,
    ) -> &'static crate::common::Reg<pp::Threshold_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<pp::Threshold_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Post Processing window"]
    #[inline(always)]
    pub const fn window(&self) -> &'static crate::common::Reg<pp::Window_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<pp::Window_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }
}

unsafe impl AsPtr for _Pp {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod pp {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg_SPEC;
    impl crate::sealed::RegSpec for Cfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Post Processing configuration"]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "Input data type (selected by PTC_STA_CFG.PP_CFG0(1).INPUT_SEL. )"]
        #[inline(always)]
        pub fn input_type(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            cfg::InputType,
            cfg::InputType,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                cfg::InputType,
                cfg::InputType,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Post Processor Counter Mode"]
        #[inline(always)]
        pub fn mode(
            self,
        ) -> crate::common::RegisterField<
            2,
            0x3,
            1,
            0,
            cfg::Mode,
            cfg::Mode,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                2,
                0x3,
                1,
                0,
                cfg::Mode,
                cfg::Mode,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "LUT function\n\nA and B corresponds to the individual post processor range outputs (i.e. for PTC_PP_STRUCT0_CFG.LUT, A is the Post Processor 0 range comparison, and B is the Post Processor 1 range comparison.  For PTC_PP_STRUCT1_CFG.LUT, A is the Post Processor 1 range comparison, and B is the Post Processor 0 range comparison)"]
        #[inline(always)]
        pub fn lut(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            cfg::Lut,
            cfg::Lut,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                cfg::Lut,
                cfg::Lut,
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
        pub struct InputType_SPEC;
        pub type InputType = crate::EnumBitfieldStruct<u8, InputType_SPEC>;
        impl InputType {
            #[doc = "level sensitive"]
            pub const LEVEL: Self = Self::new(0);

            #[doc = "rising edge sensitive"]
            pub const EDGE_RISING: Self = Self::new(1);

            #[doc = "falling edge sensitive"]
            pub const EDGE_FALLING: Self = Self::new(2);

            #[doc = "both rising and falling edge sensitive"]
            pub const EDGE_BOTH: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Mode_SPEC;
        pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
        impl Mode {
            #[doc = "Direct mode: in this mode, the counter is configured to count the number of INPUT_TYPES.  The condition is evaluated (based on the THRESHOLD register) every rising edge of the post precessor clock.  If the condition is met, the counter is reset."]
            pub const DIRECT: Self = Self::new(0);

            #[doc = "Frame mode: in this mode, the counter is configured to count the number of INPUT_TYPES that occur during a given frame.  The frame rate is determined by FRAME.PERIOD.  At the end of the frame, the condition is evaluated (based on the THRESHOLD register) and the counter is reset to begin the next frame."]
            pub const FRAME: Self = Self::new(1);

            #[doc = "Window mode: in this mode, the counter is configured to count the number of INPUT_TYPES that occur inside a given window.  The window size is set by WINDOW.SIZE.  After filling the window, the condition is evaluted (based on the THRESHOLD register) every rising edge of the post processor clock.  The counter is not reset in this mode."]
            pub const WINDOW: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Lut_SPEC;
        pub type Lut = crate::EnumBitfieldStruct<u8, Lut_SPEC>;
        impl Lut {
            #[doc = "N/A"]
            pub const A: Self = Self::new(0);

            #[doc = "N/A"]
            pub const A_BAR_AND_B: Self = Self::new(1);

            #[doc = "N/A"]
            pub const B: Self = Self::new(2);

            #[doc = "N/A"]
            pub const A_AND_B: Self = Self::new(3);

            #[doc = "N/A"]
            pub const A_AND_B_BAR: Self = Self::new(4);

            #[doc = "N/A"]
            pub const A_XOR_B: Self = Self::new(5);

            #[doc = "N/A"]
            pub const A_OR_B: Self = Self::new(6);

            #[doc = "N/A"]
            pub const A_NOR_B: Self = Self::new(7);

            #[doc = "N/A"]
            pub const A_XNOR_B: Self = Self::new(8);

            #[doc = "N/A"]
            pub const B_BAR: Self = Self::new(9);

            #[doc = "N/A"]
            pub const A_OR_B_BAR: Self = Self::new(10);

            #[doc = "N/A"]
            pub const A_BAR: Self = Self::new(11);

            #[doc = "N/A"]
            pub const A_BAR_OR_B: Self = Self::new(12);

            #[doc = "N/A"]
            pub const A_NAND_B: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(15);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Frame_SPEC;
    impl crate::sealed::RegSpec for Frame_SPEC {
        type DataType = u32;
    }

    #[doc = "Post Processing frame"]
    pub type Frame = crate::RegValueT<Frame_SPEC>;

    impl Frame {
        #[doc = "Period Value.  This field is only applicable if CFG.MODE=FRAM.  The frame rate is PERIOD+1 PTC Clock cycles."]
        #[inline(always)]
        pub fn period(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Frame_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xfff,1,0,u16,u16,Frame_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Frame {
        #[inline(always)]
        fn default() -> Frame {
            <crate::RegValueT<Frame_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Threshold_SPEC;
    impl crate::sealed::RegSpec for Threshold_SPEC {
        type DataType = u32;
    }

    #[doc = "Post Processing threshold"]
    pub type Threshold = crate::RegValueT<Threshold_SPEC>;

    impl Threshold {
        #[doc = "Low threshold"]
        #[inline(always)]
        pub fn low(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Threshold_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                Threshold_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "High threshold"]
        #[inline(always)]
        pub fn high(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xfff,
            1,
            0,
            u16,
            u16,
            Threshold_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xfff,
                1,
                0,
                u16,
                u16,
                Threshold_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Range condition select."]
        #[inline(always)]
        pub fn cond(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x3,
            1,
            0,
            threshold::Cond,
            threshold::Cond,
            Threshold_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x3,
                1,
                0,
                threshold::Cond,
                threshold::Cond,
                Threshold_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Threshold {
        #[inline(always)]
        fn default() -> Threshold {
            <crate::RegValueT<Threshold_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod threshold {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Cond_SPEC;
        pub type Cond = crate::EnumBitfieldStruct<u8, Cond_SPEC>;
        impl Cond {
            #[doc = "counter output < LOW"]
            pub const BELOW: Self = Self::new(0);

            #[doc = "LOW <= counter output < HIGH"]
            pub const INSIDE: Self = Self::new(1);

            #[doc = "counter output > HIGH"]
            pub const ABOVE: Self = Self::new(2);

            #[doc = "counter output < LOW || counter output >= HIGH"]
            pub const OUTSIDE: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Window_SPEC;
    impl crate::sealed::RegSpec for Window_SPEC {
        type DataType = u32;
    }

    #[doc = "Post Processing window"]
    pub type Window = crate::RegValueT<Window_SPEC>;

    impl Window {
        #[doc = "Window size.  This field is only applicable if CFG.MODE=WINDOW"]
        #[inline(always)]
        pub fn size(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            window::Size,
            window::Size,
            Window_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                window::Size,
                window::Size,
                Window_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Window {
        #[inline(always)]
        fn default() -> Window {
            <crate::RegValueT<Window_SPEC> as RegisterValue<_>>::new(4)
        }
    }
    pub mod window {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Size_SPEC;
        pub type Size = crate::EnumBitfieldStruct<u8, Size_SPEC>;
        impl Size {
            #[doc = "Window size of 2"]
            pub const WINDOW_TWO: Self = Self::new(0);

            #[doc = "Window size of 4"]
            pub const WINDOW_FOUR: Self = Self::new(1);

            #[doc = "Window size of 8"]
            pub const WINDOW_EIGHT: Self = Self::new(2);

            #[doc = "Window size of 16"]
            pub const WINDOW_SIXTEEN: Self = Self::new(3);

            #[doc = "Window size of 32"]
            pub const WINDOW_THIRTY_TWO: Self = Self::new(4);

            #[doc = "Window size of 64"]
            pub const WINDOW_SIXTY_FOUR: Self = Self::new(5);

            #[doc = "Window size of 128"]
            pub const WINDOW_ONE_TWENTY_EIGHT: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(7);
        }
    }
}

#[doc = "PTC Trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Trim;

#[doc = "PTC Trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Trim = &'static _Trim;

unsafe impl ::core::marker::Sync for _Trim {}
impl _Trim {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Comparator 0 offset trim register"]
    #[inline(always)]
    pub const fn cmp0_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Cmp0OffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Cmp0OffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Comparator 1 offset trim register"]
    #[inline(always)]
    pub const fn cmp1_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Cmp1OffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Cmp1OffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _Trim {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod trim {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmp0OffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Cmp0OffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Comparator 0 offset trim register"]
    pub type Cmp0OffsetTrim = crate::RegValueT<Cmp0OffsetTrim_SPEC>;

    impl Cmp0OffsetTrim {
        #[doc = "magnitude of CMP0 offset trim. 1mV offset shift per bit."]
        #[inline(always)]
        pub fn cmp0_magnitude(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            Cmp0OffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Cmp0OffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "polarity of CMP0 offset trim. \n0 = negative\n1 = positive"]
        #[inline(always)]
        pub fn cmp0_polarity(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cmp0OffsetTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,Cmp0OffsetTrim_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "enables CMP0 offset trim \n0 = disabled\n1 = enabled"]
        #[inline(always)]
        pub fn cmp0_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Cmp0OffsetTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,Cmp0OffsetTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cmp0OffsetTrim {
        #[inline(always)]
        fn default() -> Cmp0OffsetTrim {
            <crate::RegValueT<Cmp0OffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmp1OffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Cmp1OffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Comparator 1 offset trim register"]
    pub type Cmp1OffsetTrim = crate::RegValueT<Cmp1OffsetTrim_SPEC>;

    impl Cmp1OffsetTrim {
        #[doc = "magnitude of CMP1 offset trim. 1mV offset shift per bit."]
        #[inline(always)]
        pub fn cmp1_magnitude(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            Cmp1OffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                Cmp1OffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "polarity of CMP1 offset trim. \n0 = negative\n1 = positive"]
        #[inline(always)]
        pub fn cmp1_polarity(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cmp1OffsetTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,Cmp1OffsetTrim_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "enables CMP1 offset trim \n0 = disabled\n1 = enabled"]
        #[inline(always)]
        pub fn cmp1_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Cmp1OffsetTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,Cmp1OffsetTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cmp1OffsetTrim {
        #[inline(always)]
        fn default() -> Cmp1OffsetTrim {
            <crate::RegValueT<Cmp1OffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
