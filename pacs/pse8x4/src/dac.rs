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
#[doc = r"DAC"]
unsafe impl ::core::marker::Send for super::Dac {}
unsafe impl ::core::marker::Sync for super::Dac {}
impl super::Dac {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "SRAM Waveform Table  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn sram(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Sram_SPEC, crate::common::RW>,
        512,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }

    #[doc = "DAC static configuration registers"]
    #[inline(always)]
    pub const fn sta(self) -> crate::dac::Sta {
        unsafe { crate::dac::_Sta::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(2048usize)) }
    }

    #[doc = "DAC trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn trim(self) -> crate::dac::Trim {
        unsafe { crate::dac::_Trim::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3840usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sram_SPEC;
impl crate::sealed::RegSpec for Sram_SPEC {
    type DataType = u32;
}

#[doc = "SRAM Waveform Table  (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Sram = crate::RegValueT<Sram_SPEC>;

impl Sram {
    #[doc = "DAC waveform"]
    #[inline(always)]
    pub fn waveform(
        self,
    ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, Sram_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xfff,1,0,u16,u16,Sram_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd(
        self,
    ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, Sram_SPEC, crate::common::RW> {
        crate::common::RegisterField::<12,0x3,1,0,u8,u8,Sram_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DAC Output Drive Mode"]
    #[inline(always)]
    pub fn out_dm(
        self,
    ) -> crate::common::RegisterField<
        14,
        0x3,
        1,
        0,
        sram::OutDm,
        sram::OutDm,
        Sram_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            14,
            0x3,
            1,
            0,
            sram::OutDm,
            sram::OutDm,
            Sram_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Sram {
    #[inline(always)]
    fn default() -> Sram {
        <crate::RegValueT<Sram_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod sram {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct OutDm_SPEC;
    pub type OutDm = crate::EnumBitfieldStruct<u8, OutDm_SPEC>;
    impl OutDm {
        #[doc = "DAC output enabled (outputs WAVEFORM)"]
        pub const OUT_EN: Self = Self::new(0);

        #[doc = "DAC output disabled (output is Tri-state)"]
        pub const OUT_HIZ: Self = Self::new(1);

        #[doc = "DAC output disabled (output Vssa or Vref when disabled (see CTRL.BOT_SEL))"]
        pub const OUT_REF: Self = Self::new(2);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(3);
    }
}

#[doc = "DAC static configuration registers"]
#[non_exhaustive]
pub struct _Sta;

#[doc = "DAC static configuration registers"]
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

    #[doc = "DAC control register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<sta::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Sample control register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn sample_time(
        &self,
    ) -> &'static crate::common::Reg<sta::SampleTime_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::SampleTime_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "step val register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn step_val(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::StepVal_SPEC, crate::common::RW>,
        3,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8usize))
        }
    }

    #[doc = "deglitch time register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn deglitch_time(
        &self,
    ) -> &'static crate::common::Reg<sta::DeglitchTime_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::DeglitchTime_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Channel configuration register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn chan_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::ChanCfg_SPEC, crate::common::RW>,
        15,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x20usize))
        }
    }

    #[doc = "Firmare Channel DAC Value  (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn fw_dac_val(
        &self,
    ) -> &'static crate::common::Reg<sta::FwDacVal_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::FwDacVal_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "Firmware Channel DAC Value Next"]
    #[inline(always)]
    pub const fn fw_dac_val_nxt(
        &self,
    ) -> &'static crate::common::Reg<sta::FwDacValNxt_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::FwDacValNxt_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "Channel status configuration register"]
    #[inline(always)]
    pub const fn chan_status_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::ChanStatusCfg_SPEC, crate::common::RW>,
        3,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x70usize))
        }
    }

    #[doc = "Range status register"]
    #[inline(always)]
    pub const fn range_status(
        &self,
    ) -> &'static crate::common::Reg<sta::RangeStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::RangeStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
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
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "DAC control register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "DAC Topology"]
        #[inline(always)]
        pub fn topo(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            ctrl::Topo,
            ctrl::Topo,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                ctrl::Topo,
                ctrl::Topo,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC reference select"]
        #[inline(always)]
        pub fn vref_sel(
            self,
        ) -> crate::common::RegisterField<
            3,
            0x1,
            1,
            0,
            ctrl::VrefSel,
            ctrl::VrefSel,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                3,
                0x1,
                1,
                0,
                ctrl::VrefSel,
                ctrl::VrefSel,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Deglitch enable\n\nThis field is used to prevent glitches after the DAC output changes by opening the output switch for (open time set by DEGLITCH_TIME).  If TOPO is set to 0-2, CHO switch is opened during deglitch time, if TOPO is set to 3,4, COS switch is opened during deglitch time."]
        #[inline(always)]
        pub fn deglitch_en(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x1,
            1,
            0,
            ctrl::DeglitchEn,
            ctrl::DeglitchEn,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x1,
                1,
                0,
                ctrl::DeglitchEn,
                ctrl::DeglitchEn,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Bottom connection select to R2R network.\n\n0: Connect to VSSA:\n              DAC enabled: when DM_OUT=OUT_EN, the DAC range is \\[0, 4095\\] * Vref / 4096, \n                                   when DM_OUT=OUT_REF,  the DAC outputs VSSA.\n              DAC disabled and DISABLED_MODE=1, the DAC outputs VSSA.\n1: Connect to VREF:\n              DAC enabled: when DM_OUT=OUT_EN, the DAC range is \\[1, 4096\\] * Vref / 4096, \n                                   when DM_OUT=OUT_REF,  the DAC outputs VREF.\n              DAC disabled and DISABLED_MODE=1, the DAC outputs VREF."]
        #[inline(always)]
        pub fn bot_sel(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Select the output value when the output is disabled\n0: Tri-state CTDAC output when disabled\n1: output Vssa or Vref when disabled (see BOT_SEL description)"]
        #[inline(always)]
        pub fn disabled_mode(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Reference buffer power level"]
        #[inline(always)]
        pub fn refbuf_pwr_mode(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            ctrl::RefbufPwrMode,
            ctrl::RefbufPwrMode,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                ctrl::RefbufPwrMode,
                ctrl::RefbufPwrMode,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Output buffer power level"]
        #[inline(always)]
        pub fn outbuf_pwr_mode(
            self,
        ) -> crate::common::RegisterField<
            12,
            0xf,
            1,
            0,
            ctrl::OutbufPwrMode,
            ctrl::OutbufPwrMode,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0xf,
                1,
                0,
                ctrl::OutbufPwrMode,
                ctrl::OutbufPwrMode,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC output format select"]
        #[inline(always)]
        pub fn format(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x1,
            1,
            0,
            ctrl::Format,
            ctrl::Format,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x1,
                1,
                0,
                ctrl::Format,
                ctrl::Format,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC reference mux output select"]
        #[inline(always)]
        pub fn ref_mux_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x7,
            1,
            0,
            ctrl::RefMuxSel,
            ctrl::RefMuxSel,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x7,
                1,
                0,
                ctrl::RefMuxSel,
                ctrl::RefMuxSel,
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
        pub struct Topo_SPEC;
        pub type Topo = crate::EnumBitfieldStruct<u8, Topo_SPEC>;
        impl Topo {
            #[doc = "DAC drives output directly"]
            pub const DIRECT: Self = Self::new(0);

            #[doc = "DAC drives output directly with Track Cap on output"]
            pub const DIRECT_WITH_TRACK_CAP: Self = Self::new(1);

            #[doc = "DAC drives output directly with Track and Hold Cap on output"]
            pub const DIRECT_WITH_TRACK_HOLD_CAP: Self = Self::new(2);

            #[doc = "DAC output is buffered (internal connections only)"]
            pub const BUFFERED_INTERNAL: Self = Self::new(3);

            #[doc = "DAC output is buffered for internal or external connections"]
            pub const BUFFERED_EXTERNAL: Self = Self::new(4);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(5);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct VrefSel_SPEC;
        pub type VrefSel = crate::EnumBitfieldStruct<u8, VrefSel_SPEC>;
        impl VrefSel {
            #[doc = "DAC reference is driven by the reference mux (see REF_MUX_SEL).  This selection requires that REFBUF_PWR_MODE be set to a value other than OFF."]
            pub const VREF_MUX_OUT: Self = Self::new(0);

            #[doc = "DAC reference is driven directly from VDDA.  Since this path does not use the DAC reference buffer, REFBUF_PWR_MODE should be set to OFF."]
            pub const VDDA: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DeglitchEn_SPEC;
        pub type DeglitchEn = crate::EnumBitfieldStruct<u8, DeglitchEn_SPEC>;
        impl DeglitchEn {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct RefbufPwrMode_SPEC;
        pub type RefbufPwrMode = crate::EnumBitfieldStruct<u8, RefbufPwrMode_SPEC>;
        impl RefbufPwrMode {
            #[doc = "Off"]
            pub const OFF: Self = Self::new(0);

            #[doc = "reference buffer quiscent current of 15uA, input common mode of 0.2V to VDDA-1V, gain bandwidth of 30kHz."]
            pub const ULTRA_LOW: Self = Self::new(1);

            #[doc = "reference buffer quiscent current of 35uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 30kHz."]
            pub const ULTRA_LOW_RAIL: Self = Self::new(2);

            #[doc = "Do Not Use"]
            pub const LOW: Self = Self::new(3);

            #[doc = "reference buffer quiscent current of 150uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 350kHz."]
            pub const LOW_RAIL: Self = Self::new(4);

            #[doc = "Do Not Use"]
            pub const MEDIUM: Self = Self::new(5);

            #[doc = "reference buffer quiscent current of 200uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 700kHz."]
            pub const MEDIUM_RAIL: Self = Self::new(6);

            #[doc = "Do Not Use"]
            pub const HIGH: Self = Self::new(7);

            #[doc = "reference buffer quiscent current of 600uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 1.75MHz."]
            pub const HIGH_RAIL: Self = Self::new(8);

            #[doc = "Do Not Use"]
            pub const ULTRA_HIGH: Self = Self::new(9);

            #[doc = "reference buffer quiscent current of 800uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 2.8MHz."]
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
        pub struct OutbufPwrMode_SPEC;
        pub type OutbufPwrMode = crate::EnumBitfieldStruct<u8, OutbufPwrMode_SPEC>;
        impl OutbufPwrMode {
            #[doc = "Off"]
            pub const OFF: Self = Self::new(0);

            #[doc = "If TOPO=BUFFERED_INTERNAL: quiscent current of 15uA, input common mode of 0.2V to VDDA-1V, gain bandwidth of 30kHz.\n\nIf TOPO=BUFFERED_EXTERNAL: quiscent current of 15uA, input common mode of 0.2V to VDDA-1V, gain bandwidth of 100kHz, 10uA output drive capability."]
            pub const ULTRA_LOW: Self = Self::new(1);

            #[doc = "If TOPO=BUFFERED_INTERNAL: quiscent current of 35uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 30kHz.\n\nIf TOPO=BUFFERED_EXTERNAL: quiscent current of 35uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 100kHz, 10uA output drive capability."]
            pub const ULTRA_LOW_RAIL: Self = Self::new(2);

            #[doc = "Do Not Use"]
            pub const LOW: Self = Self::new(3);

            #[doc = "If TOPO=BUFFERED_INTERNAL: quiscent current of 150uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 350kHz.\n\nIf TOPO=BUFFERED_EXTERNAL: quiscent current of 150uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 1.2MHz, 100uA output drive capability."]
            pub const LOW_RAIL: Self = Self::new(4);

            #[doc = "Do Not Use"]
            pub const MEDIUM: Self = Self::new(5);

            #[doc = "If TOPO=BUFFERED_INTERNAL: quiscent current of 200uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 700kHz.\n\nIf TOPO=BUFFERED_EXTERNAL: quiscent current of 200uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 2.4MHz, 1mA output drive capability."]
            pub const MEDIUM_RAIL: Self = Self::new(6);

            #[doc = "Do Not Use"]
            pub const HIGH: Self = Self::new(7);

            #[doc = "If TOPO=BUFFERED_INTERNAL: quiscent current of 600uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 1.75MHz.\n\nIf TOPO=BUFFERED_EXTERNAL: quiscent current of 600uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 6MHz,1mA output drive capability."]
            pub const HIGH_RAIL: Self = Self::new(8);

            #[doc = "Do Not Use"]
            pub const ULTRA_HIGH: Self = Self::new(9);

            #[doc = "If TOPO=BUFFERED_INTERNAL: quiscent current of 800uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 2.8MHz.\n\nIf TOPO=BUFFERED_EXTERNAL: quiscent current of 800uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth of 7.5MHz, 10mA output drive capability."]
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
        pub struct Format_SPEC;
        pub type Format = crate::EnumBitfieldStruct<u8, Format_SPEC>;
        impl Format {
            #[doc = "Unsigned 12-bit number, i.e. no value decoding"]
            pub const UNSIGNED_12: Self = Self::new(0);

            #[doc = "Virtual signed 12-bits\' VDAC. Value decoding: \nadd 0x800 to the 12-bit Value (=invert MSB), to convert the lowest signed number 0x800 to the lowest unsigned number 0x000. This is the same as the SAR handles 12-bit \'virtual\' signed numbers."]
            pub const VIRT_SIGNED_12: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct RefMuxSel_SPEC;
        pub type RefMuxSel = crate::EnumBitfieldStruct<u8, RefMuxSel_SPEC>;
        impl RefMuxSel {
            #[doc = "DAC reference mux is driven by the AREF bandgap output (source selected by AREF.CTRL.VREF_SEL)"]
            pub const VBGR: Self = Self::new(0);

            #[doc = "CTBL0 Opamp0 Output"]
            pub const CTBL_0_OA_0: Self = Self::new(1);

            #[doc = "CTBL0 Opamp1 Output"]
            pub const CTBL_0_OA_1: Self = Self::new(2);

            #[doc = "CTBL1 Opamp0 Output"]
            pub const CTBL_1_OA_0: Self = Self::new(3);

            #[doc = "CTBL1 Opamp1 Output"]
            pub const CTBL_1_OA_1: Self = Self::new(4);

            #[doc = "Do Not Use"]
            pub const VDDA: Self = Self::new(5);

            #[doc = "PRB VREF0 output"]
            pub const PRB_VREF_0: Self = Self::new(6);

            #[doc = "PRB VREF1 output"]
            pub const PRB_VREF_1: Self = Self::new(7);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SampleTime_SPEC;
    impl crate::sealed::RegSpec for SampleTime_SPEC {
        type DataType = u32;
    }

    #[doc = "Sample control register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type SampleTime = crate::RegValueT<SampleTime_SPEC>;

    impl SampleTime {
        #[doc = "Sample Time selection for Sample and Hold Modes\n\nThis field is only used if enabled DAC channel is configured for sample and hold operation (i.e. CHAN_CFG.SAMPLE_AND_HOLD_EN=1)\n\nThe sample time is measured in terms of CLK_HF (nominally 80MHz) cycles (if ACTRLR.STATUS.MODE=HS) or CLK_LPOSC (nominally 4.096MHz) cycles (if ACTRLR.STATUS.MODE=LP).\nSample time = SAMPLE_TIME+1, range 1..256"]
        #[inline(always)]
        pub fn sample_time(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, SampleTime_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,SampleTime_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SampleTime {
        #[inline(always)]
        fn default() -> SampleTime {
            <crate::RegValueT<SampleTime_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct StepVal_SPEC;
    impl crate::sealed::RegSpec for StepVal_SPEC {
        type DataType = u32;
    }

    #[doc = "step val register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type StepVal = crate::RegValueT<StepVal_SPEC>;

    impl StepVal {
        #[doc = "DAC step value.  Actual step value is VAL+1.  Step Type (address or data) is set by CHAN_CFG.MODE.\n\nThe maximim allowable step value is set by the operational mode as follows:\n\nIf CHAN_CFG.MODE= LUT_OS_ONE_QUAD, LUT_CONT_ONE_QUAD or ADDR: Max step size = (CHAN_CFG.END_ADDR - CHAN_CFG.START_ADDR + 1)\n\nIf CHAN_CFG.MODE= LUT_OS_TWO_QUAD, LUT_OS_FOUR_QUAD, LUT_CONT_TWO_QUAD, LUT_CONT_FOUR_QUAD: Max step size = (CHAN_CFG.END_ADDR - CHAN_CFG.START_ADDR)\n\nIf CHAN_CFG.MODE = DATA, there is no max step size.\n\nIf the programmed step size exceeds the Max step size, the hardware not not advance the address pointer, and an EPOCH will be produced every DAC_CLOCK_EN."]
        #[inline(always)]
        pub fn val(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, StepVal_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,StepVal_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for StepVal {
        #[inline(always)]
        fn default() -> StepVal {
            <crate::RegValueT<StepVal_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DeglitchTime_SPEC;
    impl crate::sealed::RegSpec for DeglitchTime_SPEC {
        type DataType = u32;
    }

    #[doc = "deglitch time register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type DeglitchTime = crate::RegValueT<DeglitchTime_SPEC>;

    impl DeglitchTime {
        #[doc = "Geglitch Time selection for DAC value updates\n\nThis field is only used if CTRL.DEGLITCH_EN=1.\n\nThe deglitch time is measured in terms of CLK_HF (nominally 80MHz) cycles (if ACTRLR.STATUS.MODE=HS) or CLK_LPOSC (nominally 4.096MHz) cycles (if ACTRLR.STATUS.MODE=LP).\nDeglitch time = GEGLITCH_TIME+1, range 1..256"]
        #[inline(always)]
        pub fn deglitch_time(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DeglitchTime_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DeglitchTime_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DeglitchTime {
        #[inline(always)]
        fn default() -> DeglitchTime {
            <crate::RegValueT<DeglitchTime_SPEC> as RegisterValue<_>>::new(1)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChanCfg_SPEC;
    impl crate::sealed::RegSpec for ChanCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel configuration register  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type ChanCfg = crate::RegValueT<ChanCfg_SPEC>;

    impl ChanCfg {
        #[doc = "Start of Waveform Address pointer\nWhen triggered (AC_DAC_TR), the DAC outputs the value at START_ADDR\nSTART_ADDR is word(16bits) aligned and value ranges from 0-511"]
        #[inline(always)]
        pub fn start_addr(
            self,
        ) -> crate::common::RegisterField<0, 0x7ff, 1, 0, u16, u16, ChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7ff,1,0,u16,u16,ChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "End of Waveform Address pointer\nThe end address must be greater than or equal to the start address (START_ADDR)\nEND_ADDR is word(16bits) aligned and value ranges from 0-511"]
        #[inline(always)]
        pub fn end_addr(
            self,
        ) -> crate::common::RegisterField<12, 0x7ff, 1, 0, u16, u16, ChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7ff,1,0,u16,u16,ChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC operating mode"]
        #[inline(always)]
        pub fn mode(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            chan_cfg::Mode,
            chan_cfg::Mode,
            ChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                chan_cfg::Mode,
                chan_cfg::Mode,
                ChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC Sample and Hold Enable\n\nSAMPLE_AND_HOLD_EN can only be selected if CTRL.TOPO=BUFFERED_INTERNAL or BUFFERED_EXTERNAL.\n\nThe DAC is updated every positive edge of the DAC clock with the following sequence:\n\n1.  The DAC is configured for SAMPLE: DAC array is enabled and outputs the updated value (based on MODE) onto a capacitor for SAMPLE_TIME duration.\n2.  The DAC is configured for HOLD: DAC array is disabled and last output value is held on capacitor until next positive edge of the DAC clock (HOLD duration is DAC clock period - SAMPLE_TIME)\n\n*NOTE: For MODE=ADDRESS or DATA, the AC must wait for (ACT=WAIT_FOR) the DAC strobe (COND=DAC_STROBE) before re-triggering the DAC_INC/DAC_DEC fields."]
        #[inline(always)]
        pub fn sample_and_hold_en(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, ChanCfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,ChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC Step Value Selection"]
        #[inline(always)]
        pub fn step_val_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x3,
            1,
            0,
            chan_cfg::StepValSel,
            chan_cfg::StepValSel,
            ChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x3,
                1,
                0,
                chan_cfg::StepValSel,
                chan_cfg::StepValSel,
                ChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Status selections."]
        #[inline(always)]
        pub fn status_sel(
            self,
        ) -> crate::common::RegisterField<
            30,
            0x3,
            1,
            0,
            chan_cfg::StatusSel,
            chan_cfg::StatusSel,
            ChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                30,
                0x3,
                1,
                0,
                chan_cfg::StatusSel,
                chan_cfg::StatusSel,
                ChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ChanCfg {
        #[inline(always)]
        fn default() -> ChanCfg {
            <crate::RegValueT<ChanCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod chan_cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Mode_SPEC;
        pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
        impl Mode {
            #[doc = "DAC configured for One Shot One Quadrant LUT mode."]
            pub const LUT_OS_ONE_QUAD: Self = Self::new(0);

            #[doc = "DAC configured for One Shot Two Quadrant LUT mode."]
            pub const LUT_OS_TWO_QUAD: Self = Self::new(1);

            #[doc = "DAC configured for One Shot Four Quadrant LUT mode."]
            pub const LUT_OS_FOUR_QUAD: Self = Self::new(2);

            #[doc = "DAC configured for Continuous One Quadrant LUT mode."]
            pub const LUT_CONT_ONE_QUAD: Self = Self::new(3);

            #[doc = "DAC configured for Continuous Two Quadrant LUT mode."]
            pub const LUT_CONT_TWO_QUAD: Self = Self::new(4);

            #[doc = "DAC configured for Continuous Four Quadrant LUT mode."]
            pub const LUT_CONT_FOUR_QUAD: Self = Self::new(5);

            #[doc = "DAC configured for ADDRESS mode"]
            pub const ADDR: Self = Self::new(6);

            #[doc = "DAC configured for DATA mode"]
            pub const DATA: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct StepValSel_SPEC;
        pub type StepValSel = crate::EnumBitfieldStruct<u8, StepValSel_SPEC>;
        impl StepValSel {
            #[doc = "STEP_VAL is 1."]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "STEP_VAL is set by STEP_VAL0.VAL."]
            pub const STEP_0: Self = Self::new(1);

            #[doc = "STEP_VAL is set by STEP_VAL1.VAL."]
            pub const STEP_1: Self = Self::new(2);

            #[doc = "STEP_VAL is set by STEP_VAL2.VAL."]
            pub const STEP_2: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct StatusSel_SPEC;
        pub type StatusSel = crate::EnumBitfieldStruct<u8, StatusSel_SPEC>;
        impl StatusSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const STATUS_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const STATUS_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const STATUS_2: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FwDacVal_SPEC;
    impl crate::sealed::RegSpec for FwDacVal_SPEC {
        type DataType = u32;
    }

    #[doc = "Firmare Channel DAC Value  (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type FwDacVal = crate::RegValueT<FwDacVal_SPEC>;

    impl FwDacVal {
        #[doc = "DAC Value\n\nWrites to this register are ignored unless ACTRLR.TIMER_TABLE_STRUCT.TT_CFG3.DAC\\[X\\]_CHANNEL=FW_CHANNEL"]
        #[inline(always)]
        pub fn value(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, FwDacVal_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xfff,1,0,u16,u16,FwDacVal_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DAC Output Drive Mode"]
        #[inline(always)]
        pub fn out_dm(
            self,
        ) -> crate::common::RegisterField<
            14,
            0x3,
            1,
            0,
            fw_dac_val::OutDm,
            fw_dac_val::OutDm,
            FwDacVal_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                14,
                0x3,
                1,
                0,
                fw_dac_val::OutDm,
                fw_dac_val::OutDm,
                FwDacVal_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FwDacVal {
        #[inline(always)]
        fn default() -> FwDacVal {
            <crate::RegValueT<FwDacVal_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod fw_dac_val {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct OutDm_SPEC;
        pub type OutDm = crate::EnumBitfieldStruct<u8, OutDm_SPEC>;
        impl OutDm {
            #[doc = "DAC output enabled (outputs VALUE)"]
            pub const OUT_EN: Self = Self::new(0);

            #[doc = "DAC output disabled (output is Tri-state)"]
            pub const OUT_HIZ: Self = Self::new(1);

            #[doc = "DAC output disabled (output Vssa or Vref when disabled (see CTRL.BOT_SEL))"]
            pub const OUT_REF: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FwDacValNxt_SPEC;
    impl crate::sealed::RegSpec for FwDacValNxt_SPEC {
        type DataType = u32;
    }

    #[doc = "Firmware Channel DAC Value Next"]
    pub type FwDacValNxt = crate::RegValueT<FwDacValNxt_SPEC>;

    impl FwDacValNxt {
        #[doc = "Next value for FW_DAC_VAL.VALUE\n\nWrites to this register are ignored unless\nACTRLR.TIMER_TABLE_STRUCT.TT_CFG3.DAC\\[X\\]_CHANNEL=FW_CHANNEL"]
        #[inline(always)]
        pub fn value(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xfff,
            1,
            0,
            u16,
            u16,
            FwDacValNxt_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                FwDacValNxt_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "DAC Output Drive Mode"]
        #[inline(always)]
        pub fn out_dm(
            self,
        ) -> crate::common::RegisterField<
            14,
            0x3,
            1,
            0,
            fw_dac_val_nxt::OutDm,
            fw_dac_val_nxt::OutDm,
            FwDacValNxt_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                14,
                0x3,
                1,
                0,
                fw_dac_val_nxt::OutDm,
                fw_dac_val_nxt::OutDm,
                FwDacValNxt_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FwDacValNxt {
        #[inline(always)]
        fn default() -> FwDacValNxt {
            <crate::RegValueT<FwDacValNxt_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod fw_dac_val_nxt {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct OutDm_SPEC;
        pub type OutDm = crate::EnumBitfieldStruct<u8, OutDm_SPEC>;
        impl OutDm {
            #[doc = "DAC output enabled (outputs VALUE)"]
            pub const OUT_EN: Self = Self::new(0);

            #[doc = "DAC output disabled (output is Tri-state)"]
            pub const OUT_HIZ: Self = Self::new(1);

            #[doc = "DAC output disabled (output Vssa or Vref when disabled (see CTRL.BOT_SEL))"]
            pub const OUT_REF: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChanStatusCfg_SPEC;
    impl crate::sealed::RegSpec for ChanStatusCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel status configuration register"]
    pub type ChanStatusCfg = crate::RegValueT<ChanStatusCfg_SPEC>;

    impl ChanStatusCfg {
        #[doc = "Range condition select."]
        #[inline(always)]
        pub fn range_cond(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            chan_status_cfg::RangeCond,
            chan_status_cfg::RangeCond,
            ChanStatusCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                chan_status_cfg::RangeCond,
                chan_status_cfg::RangeCond,
                ChanStatusCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Low threshold for range detect"]
        #[inline(always)]
        pub fn range_low(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xfff,
            1,
            0,
            u16,
            u16,
            ChanStatusCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xfff,
                1,
                0,
                u16,
                u16,
                ChanStatusCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "High threshold for range detect"]
        #[inline(always)]
        pub fn range_high(
            self,
        ) -> crate::common::RegisterField<
            20,
            0xfff,
            1,
            0,
            u16,
            u16,
            ChanStatusCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                20,
                0xfff,
                1,
                0,
                u16,
                u16,
                ChanStatusCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ChanStatusCfg {
        #[inline(always)]
        fn default() -> ChanStatusCfg {
            <crate::RegValueT<ChanStatusCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod chan_status_cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct RangeCond_SPEC;
        pub type RangeCond = crate::EnumBitfieldStruct<u8, RangeCond_SPEC>;
        impl RangeCond {
            #[doc = "DAC Value < RANGE_LOW"]
            pub const BELOW: Self = Self::new(0);

            #[doc = "RANGE_LOW <= DAC Value/Address < RANGE_HIGH"]
            pub const INSIDE: Self = Self::new(1);

            #[doc = "DAC Value > RANGE_HIGH"]
            pub const ABOVE: Self = Self::new(2);

            #[doc = "Dac Value < RANGE_LOW || DAC Value/Address >= RANGE_HIGH"]
            pub const OUTSIDE: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RangeStatus_SPEC;
    impl crate::sealed::RegSpec for RangeStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Range status register"]
    pub type RangeStatus = crate::RegValueT<RangeStatus_SPEC>;

    impl RangeStatus {
        #[doc = "Channel Range detect status: hardware sets this bit for each channel if the condition specified by the CHAN_CFG.STATUS_SEL register is met. Write with \'1\' to clear bit.  This register does not apply to the FW Channel (Channel 15)."]
        #[inline(always)]
        pub fn chan_range_status(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7fff,
            1,
            0,
            u16,
            u16,
            RangeStatus_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7fff,
                1,
                0,
                u16,
                u16,
                RangeStatus_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RangeStatus {
        #[inline(always)]
        fn default() -> RangeStatus {
            <crate::RegValueT<RangeStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "DAC trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Trim;

#[doc = "DAC trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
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

    #[doc = "Reference buffer trim control"]
    #[inline(always)]
    pub const fn refbuf_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::RefbufOffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::RefbufOffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Reference buffer trim control"]
    #[inline(always)]
    pub const fn refbuf_slope_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::RefbufSlopeOffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::RefbufSlopeOffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Reference buffer trim control"]
    #[inline(always)]
    pub const fn refbuf_comp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::RefbufCompTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::RefbufCompTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Output buffer trim control"]
    #[inline(always)]
    pub const fn outbuf_offset_trim(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<trim::OutbufOffsetTrim_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xcusize))
        }
    }

    #[doc = "Output buffer trim control"]
    #[inline(always)]
    pub const fn outbuf_slope_offset_trim(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<trim::OutbufSlopeOffsetTrim_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x14usize))
        }
    }

    #[doc = "Output buffer trim control"]
    #[inline(always)]
    pub const fn outbuf_comp_trim(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<trim::OutbufCompTrim_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1cusize))
        }
    }

    #[doc = "Risk Mitigation bits"]
    #[inline(always)]
    pub const fn rmp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::RmpTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::RmpTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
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
    pub struct RefbufOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for RefbufOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Reference buffer trim control"]
    pub type RefbufOffsetTrim = crate::RegValueT<RefbufOffsetTrim_SPEC>;

    impl RefbufOffsetTrim {
        #[doc = "Refbuf offset trim"]
        #[inline(always)]
        pub fn refbuf_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            RefbufOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                RefbufOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RefbufOffsetTrim {
        #[inline(always)]
        fn default() -> RefbufOffsetTrim {
            <crate::RegValueT<RefbufOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RefbufSlopeOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for RefbufSlopeOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Reference buffer trim control"]
    pub type RefbufSlopeOffsetTrim = crate::RegValueT<RefbufSlopeOffsetTrim_SPEC>;

    impl RefbufSlopeOffsetTrim {
        #[doc = "Refbuf slope offset drift trim"]
        #[inline(always)]
        pub fn refbuf_slope_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            RefbufSlopeOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                RefbufSlopeOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RefbufSlopeOffsetTrim {
        #[inline(always)]
        fn default() -> RefbufSlopeOffsetTrim {
            <crate::RegValueT<RefbufSlopeOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RefbufCompTrim_SPEC;
    impl crate::sealed::RegSpec for RefbufCompTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Reference buffer trim control"]
    pub type RefbufCompTrim = crate::RegValueT<RefbufCompTrim_SPEC>;

    impl RefbufCompTrim {
        #[doc = "Buffer 0 Compensation Capacitor Trim\n\nBit<3> is not used\n\nBits<2:0>\n000 = 0.1pF\n001 = 1.1pF\n010 = 2.1pF\n011 = 3.1pF\n100 = 4.1pF\n101 = 5.1pF\n110 = 6.1pF\n111 = 7.1pF"]
        #[inline(always)]
        pub fn refbuf_comp_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            RefbufCompTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                RefbufCompTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RefbufCompTrim {
        #[inline(always)]
        fn default() -> RefbufCompTrim {
            <crate::RegValueT<RefbufCompTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct OutbufOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for OutbufOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Output buffer trim control"]
    pub type OutbufOffsetTrim = crate::RegValueT<OutbufOffsetTrim_SPEC>;

    impl OutbufOffsetTrim {
        #[doc = "Outbuf offset trim"]
        #[inline(always)]
        pub fn outbuf_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            OutbufOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                OutbufOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for OutbufOffsetTrim {
        #[inline(always)]
        fn default() -> OutbufOffsetTrim {
            <crate::RegValueT<OutbufOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct OutbufSlopeOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for OutbufSlopeOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Output buffer trim control"]
    pub type OutbufSlopeOffsetTrim = crate::RegValueT<OutbufSlopeOffsetTrim_SPEC>;

    impl OutbufSlopeOffsetTrim {
        #[doc = "Outbuf slope offset drift trim"]
        #[inline(always)]
        pub fn outbuf_slope_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            OutbufSlopeOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                OutbufSlopeOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for OutbufSlopeOffsetTrim {
        #[inline(always)]
        fn default() -> OutbufSlopeOffsetTrim {
            <crate::RegValueT<OutbufSlopeOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct OutbufCompTrim_SPEC;
    impl crate::sealed::RegSpec for OutbufCompTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Output buffer trim control"]
    pub type OutbufCompTrim = crate::RegValueT<OutbufCompTrim_SPEC>;

    impl OutbufCompTrim {
        #[doc = "see REFBUF_COMP_TRIM.REFBUF_COMP_TRIM"]
        #[inline(always)]
        pub fn outbuf_comp_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            OutbufCompTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                OutbufCompTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for OutbufCompTrim {
        #[inline(always)]
        fn default() -> OutbufCompTrim {
            <crate::RegValueT<OutbufCompTrim_SPEC> as RegisterValue<_>>::new(0)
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
