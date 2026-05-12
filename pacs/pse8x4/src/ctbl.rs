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
#[doc = r"Continuous Time Block Lite"]
unsafe impl ::core::marker::Send for super::Ctbl {}
unsafe impl ::core::marker::Sync for super::Ctbl {}
impl super::Ctbl {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "CTBL static configuration"]
    #[inline(always)]
    pub const fn sta(self) -> crate::ctbl::Sta {
        unsafe { crate::ctbl::_Sta::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(1024usize)) }
    }

    #[doc = "CTBL dynamic configuration structure (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub fn r#dyn(self) -> &'static crate::common::ClusterRegisterArray<crate::ctbl::_Dyn, 8, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x600usize))
        }
    }

    #[doc = "CTBL trim structure (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn trim(self) -> crate::ctbl::Trim {
        unsafe { crate::ctbl::_Trim::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3840usize)) }
    }
}

#[doc = "CTBL static configuration"]
#[non_exhaustive]
pub struct _Sta;

#[doc = "CTBL static configuration"]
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

    #[doc = "Configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<sta::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Comparator status"]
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

    #[doc = "Configuration (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "Opamp0 power level"]
        #[inline(always)]
        pub fn oa0_pwr_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            cfg::Oa0PwrMode,
            cfg::Oa0PwrMode,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                cfg::Oa0PwrMode,
                cfg::Oa0PwrMode,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn oa0_topo(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "6= Buffer"]
        #[inline(always)]
        pub fn oa0_comp_out(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            cfg::Oa0CompOut,
            cfg::Oa0CompOut,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                cfg::Oa0CompOut,
                cfg::Oa0CompOut,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn res0_swap(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Opamp0 miller compensation capacitor enable"]
        #[inline(always)]
        pub fn oa0_cc_enable(
            self,
        ) -> crate::common::RegisterField<
            11,
            0x1,
            1,
            0,
            cfg::Oa0CcEnable,
            cfg::Oa0CcEnable,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                11,
                0x1,
                1,
                0,
                cfg::Oa0CcEnable,
                cfg::Oa0CcEnable,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Feed back Cap value select\n\nThis field is only used if OA0_TOPO is set to 1, 2, or 4 and the Opamp Gain (set by the AC) is set to a non-unity value.\n\nThe feedback capacitor is used to compensate the resistive feedback network.  Values range from 0pF to 10.5pF in 0.7pF increments.\n\n0000: 0pF\n0001: 0.7pF\n0010: 1.4pF\n0011: 2.1pF\n0100: 2.8pF\n0101: 3.5pF\n0110: 4.2pF\n0111: 4.9pF\n1000: 5.6pF\n1001: 6.3pF\n1010: 7.0pF\n1011: 7.7pF\n1100: 8.4pF\n1101: 9.1pF\n1110: 9.8pF\n1111: 10.5pF"]
        #[inline(always)]
        pub fn c0_fb(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Opamp1 power level: see description of OA0_PWR_MODE"]
        #[inline(always)]
        pub fn oa1_pwr_mode(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "OA1 Opamp Configuration: see description of OA0_CFG"]
        #[inline(always)]
        pub fn oa1_topo(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Opamp1 comparator edge detect output (for interrupt and trigger generation)"]
        #[inline(always)]
        pub fn oa1_comp_out(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x3,
            1,
            0,
            cfg::Oa1CompOut,
            cfg::Oa1CompOut,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x3,
                1,
                0,
                cfg::Oa1CompOut,
                cfg::Oa1CompOut,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Swap Top and Bottom resistor value (see RES0_SWAP)"]
        #[inline(always)]
        pub fn res1_swap(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Opamp1 miller compensation capacitor enable"]
        #[inline(always)]
        pub fn oa1_cc_enable(
            self,
        ) -> crate::common::RegisterField<
            27,
            0x1,
            1,
            0,
            cfg::Oa1CcEnable,
            cfg::Oa1CcEnable,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                27,
                0x1,
                1,
                0,
                cfg::Oa1CcEnable,
                cfg::Oa1CcEnable,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Feed back Cap value (see C0_FB)"]
        #[inline(always)]
        pub fn c1_fb(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct Oa0PwrMode_SPEC;
        pub type Oa0PwrMode = crate::EnumBitfieldStruct<u8, Oa0PwrMode_SPEC>;
        impl Oa0PwrMode {
            #[doc = "Off"]
            pub const OFF: Self = Self::new(0);

            #[doc = "If CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=0: opamp quiscent current of 15uA, input common mode of 0.2V to VDDA-1V, gain bandwidth of 30kHz.\n\nIf CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=1: opamp quiscent current of 15uA, input common mode of 0.2V to VDDA-1V, gain bandwidth of 100kHz, 10uA output drive capability."]
            pub const ULTRA_LOW: Self = Self::new(1);

            #[doc = "If CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=0: opamp quiscent current of 35uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 30kHz.\n\nIf CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=1: opamp quiscent current of 35uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 100kHz, 10uA output drive capability."]
            pub const ULTRA_LOW_RAIL: Self = Self::new(2);

            #[doc = "Do Not Use"]
            pub const LOW: Self = Self::new(3);

            #[doc = "If CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=0: opamp quiscent current of 150uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 350kHz.\n\nIf CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=1: opamp quiscent current of 150uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 1.2MHz, 100uA output drive capability."]
            pub const LOW_RAIL: Self = Self::new(4);

            #[doc = "Do Not Use"]
            pub const MEDIUM: Self = Self::new(5);

            #[doc = "If CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=0: opamp quiscent current of 200uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 700kHz.\n\nIf CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=1: opamp quiscent current of 200uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 2.4MHz, 1mA output drive capability."]
            pub const MEDIUM_RAIL: Self = Self::new(6);

            #[doc = "Do Not Use"]
            pub const HIGH: Self = Self::new(7);

            #[doc = "If CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=0: opamp quiscent current of 600uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 1.75MHz.\n\nIf CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=1: opamp quiscent current of 600uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 6MHz,1mA output drive capability."]
            pub const HIGH_RAIL: Self = Self::new(8);

            #[doc = "Do Not Use"]
            pub const ULTRA_HIGH: Self = Self::new(9);

            #[doc = "If CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=0: opamp quiscent current of 800uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 2.8MHz.\n\nIf CTBL_DYN_CFG_STRUCT.OA_MUX_CFG.OA_TO_PIN=1: opamp quiscent current of 800uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 7.5MHz, 10mA output drive capability."]
            pub const ULTRA_HIGH_RAIL: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Oa0CompOut_SPEC;
        pub type Oa0CompOut = crate::EnumBitfieldStruct<u8, Oa0CompOut_SPEC>;
        impl Oa0CompOut {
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
        pub struct Oa0CcEnable_SPEC;
        pub type Oa0CcEnable = crate::EnumBitfieldStruct<u8, Oa0CcEnable_SPEC>;
        impl Oa0CcEnable {
            #[doc = "Opamp0 contains no miller compensation capactior."]
            pub const DISABLE: Self = Self::new(0);

            #[doc = "The compensation capacitor value is determined by CTBL_TRIM_STRUCT.OA0_COMP_TRIM.OA0_COMP_TRIM"]
            pub const ENABLE: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Oa1CompOut_SPEC;
        pub type Oa1CompOut = crate::EnumBitfieldStruct<u8, Oa1CompOut_SPEC>;
        impl Oa1CompOut {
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
        pub struct Oa1CcEnable_SPEC;
        pub type Oa1CcEnable = crate::EnumBitfieldStruct<u8, Oa1CcEnable_SPEC>;
        impl Oa1CcEnable {
            #[doc = "Opamp1 contains no miller compensation capactior."]
            pub const DISABLE: Self = Self::new(0);

            #[doc = "The compensation capacitor value is determined by CTBL_TRIM_STRUCT.OA1_COMP_TRIM.OA1_COMP_TRIM"]
            pub const ENABLE: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CompStat_SPEC;
    impl crate::sealed::RegSpec for CompStat_SPEC {
        type DataType = u32;
    }

    #[doc = "Comparator status"]
    pub type CompStat = crate::RegValueT<CompStat_SPEC>;

    impl CompStat {
        #[doc = "Opamp0 current comparator status"]
        #[inline(always)]
        pub fn oa0_comp(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CompStat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,CompStat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Opamp1 current comparator status"]
        #[inline(always)]
        pub fn oa1_comp(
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
}

#[doc = "CTBL dynamic configuration structure (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Dyn;

#[doc = "CTBL dynamic configuration structure (only accessible if ACTRLR.STATUS.MODE=0)"]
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

    #[doc = "Opamp Mux Configuration"]
    #[inline(always)]
    pub const fn oa_mux_cfg(
        &self,
    ) -> &'static crate::common::Reg<r#dyn::OaMuxCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<r#dyn::OaMuxCfg_SPEC, crate::common::RW>::from_ptr(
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
    pub struct OaMuxCfg_SPEC;
    impl crate::sealed::RegSpec for OaMuxCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp Mux Configuration"]
    pub type OaMuxCfg = crate::RegValueT<OaMuxCfg_SPEC>;

    impl OaMuxCfg {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn oa_inp_direct(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Opamp non-inverting terminal reference connection\n0 = Disconnected\n1 = vref0\n2 = vref1\n3 = vref2\n4 = vref3\n5 = vbgr\n6 = Adjacent CTBL OA0 Output\n7 = Adjacent CTBL OA1 Output"]
        #[inline(always)]
        pub fn oa_inp_ref(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn oa_inm_direct(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn oa_res_direct(
            self,
        ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn oa_res_ref(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ctbbus_mux_in(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ctbbus_mux_out(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, OaMuxCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "OA Output connects to pin"]
        #[inline(always)]
        pub fn oa_to_pin(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, OaMuxCfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,OaMuxCfg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for OaMuxCfg {
        #[inline(always)]
        fn default() -> OaMuxCfg {
            <crate::RegValueT<OaMuxCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "CTBL trim structure (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Trim;

#[doc = "CTBL trim structure (only accessible if ACTRLR.STATUS.MODE=0)"]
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

    #[doc = "Opamp0 trim control"]
    #[inline(always)]
    pub const fn oa0_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Oa0OffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Oa0OffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Opamp0 trim control"]
    #[inline(always)]
    pub const fn oa0_slope_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Oa0SlopeOffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Oa0SlopeOffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Opamp0 trim control"]
    #[inline(always)]
    pub const fn oa0_comp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Oa0CompTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Oa0CompTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Opamp1 trim control"]
    #[inline(always)]
    pub const fn oa1_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Oa1OffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Oa1OffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Opamp1 trim control"]
    #[inline(always)]
    pub const fn oa1_slope_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Oa1SlopeOffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Oa1SlopeOffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Opamp1 trim control"]
    #[inline(always)]
    pub const fn oa1_comp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Oa1CompTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Oa1CompTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Risk Mitigation bits"]
    #[inline(always)]
    pub const fn rmp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::RmpTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::RmpTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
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
    pub struct Oa0OffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Oa0OffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp0 trim control"]
    pub type Oa0OffsetTrim = crate::RegValueT<Oa0OffsetTrim_SPEC>;

    impl Oa0OffsetTrim {
        #[doc = "Opamp0 offset trim"]
        #[inline(always)]
        pub fn oa0_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Oa0OffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Oa0OffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Oa0OffsetTrim {
        #[inline(always)]
        fn default() -> Oa0OffsetTrim {
            <crate::RegValueT<Oa0OffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oa0SlopeOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Oa0SlopeOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp0 trim control"]
    pub type Oa0SlopeOffsetTrim = crate::RegValueT<Oa0SlopeOffsetTrim_SPEC>;

    impl Oa0SlopeOffsetTrim {
        #[doc = "Opamp0 slope offset drift trim"]
        #[inline(always)]
        pub fn oa0_slope_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Oa0SlopeOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Oa0SlopeOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Oa0SlopeOffsetTrim {
        #[inline(always)]
        fn default() -> Oa0SlopeOffsetTrim {
            <crate::RegValueT<Oa0SlopeOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oa0CompTrim_SPEC;
    impl crate::sealed::RegSpec for Oa0CompTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp0 trim control"]
    pub type Oa0CompTrim = crate::RegValueT<Oa0CompTrim_SPEC>;

    impl Oa0CompTrim {
        #[doc = "Opamp0 Compensation Capacitor Trim\n\nBit<3> is not used\n\nBits<2:0>\n000 = 0.1pF\n001 = 1.1pF\n010 = 2.1pF\n011 = 3.1pF\n100 = 4.1pF\n101 = 5.1pF\n110 = 6.1pF\n111 = 7.1pF"]
        #[inline(always)]
        pub fn oa0_comp_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Oa0CompTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Oa0CompTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Oa0CompTrim {
        #[inline(always)]
        fn default() -> Oa0CompTrim {
            <crate::RegValueT<Oa0CompTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oa1OffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Oa1OffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp1 trim control"]
    pub type Oa1OffsetTrim = crate::RegValueT<Oa1OffsetTrim_SPEC>;

    impl Oa1OffsetTrim {
        #[doc = "Opamp1 offset trim"]
        #[inline(always)]
        pub fn oa1_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Oa1OffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Oa1OffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Oa1OffsetTrim {
        #[inline(always)]
        fn default() -> Oa1OffsetTrim {
            <crate::RegValueT<Oa1OffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oa1SlopeOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Oa1SlopeOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp1 trim control"]
    pub type Oa1SlopeOffsetTrim = crate::RegValueT<Oa1SlopeOffsetTrim_SPEC>;

    impl Oa1SlopeOffsetTrim {
        #[doc = "Opamp1 slope offset drift trim"]
        #[inline(always)]
        pub fn oa1_slope_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Oa1SlopeOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Oa1SlopeOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Oa1SlopeOffsetTrim {
        #[inline(always)]
        fn default() -> Oa1SlopeOffsetTrim {
            <crate::RegValueT<Oa1SlopeOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Oa1CompTrim_SPEC;
    impl crate::sealed::RegSpec for Oa1CompTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Opamp1 trim control"]
    pub type Oa1CompTrim = crate::RegValueT<Oa1CompTrim_SPEC>;

    impl Oa1CompTrim {
        #[doc = "Opamp1 Compensation Capacitor Trim (See OA0_COMP_TRIM)"]
        #[inline(always)]
        pub fn oa1_comp_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Oa1CompTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Oa1CompTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Oa1CompTrim {
        #[inline(always)]
        fn default() -> Oa1CompTrim {
            <crate::RegValueT<Oa1CompTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RmpTrim_SPEC;
    impl crate::sealed::RegSpec for RmpTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Risk Mitigation bits"]
    pub type RmpTrim = crate::RegValueT<RmpTrim_SPEC>;

    impl RmpTrim {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn rmp_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RmpTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,RmpTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RmpTrim {
        #[inline(always)]
        fn default() -> RmpTrim {
            <crate::RegValueT<RmpTrim_SPEC> as RegisterValue<_>>::new(1)
        }
    }
}
