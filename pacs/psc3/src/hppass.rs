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
#[doc = r"Top Level of MCPASS IP"]
unsafe impl ::core::marker::Send for super::Hppass {}
unsafe impl ::core::marker::Sync for super::Hppass {}
impl super::Hppass {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "SAR ADC Core (Calibration and Test)\nNOTE: IP must be ENABLED to write and read these registers.  When the block is disabled these registers are reset"]
    #[inline(always)]
    pub const fn saradc(self) -> crate::hppass::Saradc {
        unsafe {
            crate::hppass::_Saradc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(458752usize))
        }
    }

    #[doc = "SAR ADC Controller"]
    #[inline(always)]
    pub const fn sar(self) -> crate::hppass::Sar {
        unsafe { crate::hppass::_Sar::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(524288usize)) }
    }

    #[doc = "Comparator Slope Generator"]
    #[inline(always)]
    pub const fn csg(self) -> crate::hppass::Csg {
        unsafe { crate::hppass::_Csg::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(720896usize)) }
    }

    #[doc = "Autonomnous Controller"]
    #[inline(always)]
    pub const fn actrlr(self) -> crate::hppass::Actrlr {
        unsafe {
            crate::hppass::_Actrlr::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(851968usize))
        }
    }

    #[doc = "MCPASS infrastructure"]
    #[inline(always)]
    pub const fn infra(self) -> crate::hppass::Infra {
        unsafe { crate::hppass::_Infra::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(917504usize)) }
    }

    #[doc = "MCPASS top-level MMIO"]
    #[inline(always)]
    pub const fn mmio(self) -> crate::hppass::Mmio {
        unsafe { crate::hppass::_Mmio::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(983040usize)) }
    }
}

#[doc = "SAR ADC Core (Calibration and Test)\nNOTE: IP must be ENABLED to write and read these registers.  When the block is disabled these registers are reset"]
#[non_exhaustive]
pub struct _Saradc;

#[doc = "SAR ADC Core (Calibration and Test)\nNOTE: IP must be ENABLED to write and read these registers.  When the block is disabled these registers are reset"]
pub type Saradc = &'static _Saradc;

unsafe impl ::core::marker::Sync for _Saradc {}
impl _Saradc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "SARADC Offset Calibration Values"]
    #[inline(always)]
    pub const fn caloffst(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<saradc::Caloffst_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10usize))
        }
    }

    #[doc = "SARADC Linearity Calibration Values"]
    #[inline(always)]
    pub const fn callin(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<saradc::Callin_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x20usize))
        }
    }

    #[doc = "SARADC Coarse-grained Gain Calibration Values"]
    #[inline(always)]
    pub const fn calgainc(
        &self,
    ) -> &'static crate::common::Reg<saradc::Calgainc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<saradc::Calgainc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "SARADC Fine-grained Gain Calibration Values"]
    #[inline(always)]
    pub const fn calgainf(
        &self,
    ) -> &'static crate::common::Reg<saradc::Calgainf_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<saradc::Calgainf_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }
}

unsafe impl AsPtr for _Saradc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod saradc {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Caloffst_SPEC;
    impl crate::sealed::RegSpec for Caloffst_SPEC {
        type DataType = u32;
    }

    #[doc = "SARADC Offset Calibration Values"]
    pub type Caloffst = crate::RegValueT<Caloffst_SPEC>;

    impl Caloffst {
        #[doc = "7-bit signed offset calibration value for sampler 4n + 0"]
        #[inline(always)]
        pub fn offset_4n_0(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Caloffst_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Caloffst_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7-bit signed offset calibration value for sampler 4n + 1"]
        #[inline(always)]
        pub fn offset_4n_1(
            self,
        ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Caloffst_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Caloffst_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7-bit signed offset calibration value for sampler 4n + 2"]
        #[inline(always)]
        pub fn offset_4n_2(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Caloffst_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Caloffst_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7-bit signed offset calibration value for sampler 4n + 3"]
        #[inline(always)]
        pub fn offset_4n_3(
            self,
        ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Caloffst_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Caloffst_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Caloffst {
        #[inline(always)]
        fn default() -> Caloffst {
            <crate::RegValueT<Caloffst_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Callin_SPEC;
    impl crate::sealed::RegSpec for Callin_SPEC {
        type DataType = u32;
    }

    #[doc = "SARADC Linearity Calibration Values"]
    pub type Callin = crate::RegValueT<Callin_SPEC>;

    impl Callin {
        #[doc = "7 bit signed linearity calibration value for bit 9 of this sampler"]
        #[inline(always)]
        pub fn lin9(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Callin_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Callin_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7 bit signed linearity calibration value for bit 10 of this sampler"]
        #[inline(always)]
        pub fn liin10(
            self,
        ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Callin_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Callin_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7 bit signed linearity calibration value for bit 11 of this sampler"]
        #[inline(always)]
        pub fn lin11(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Callin_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Callin_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7 bit signed linearity calibration value for bit 12 of this sampler"]
        #[inline(always)]
        pub fn lin12(
            self,
        ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, Callin_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7f,1,0,u8,u8,Callin_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Callin {
        #[inline(always)]
        fn default() -> Callin {
            <crate::RegValueT<Callin_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calgainc_SPEC;
    impl crate::sealed::RegSpec for Calgainc_SPEC {
        type DataType = u32;
    }

    #[doc = "SARADC Coarse-grained Gain Calibration Values"]
    pub type Calgainc = crate::RegValueT<Calgainc_SPEC>;

    impl Calgainc {
        #[doc = "Coarse-grained gain calibration value for gain=3 setting\nbit 3: SIGN, bits <2:0> : VALUE\n0xF => -7: Voltage correction -14mV\n0xE => -6: Voltage correction -12mV\n0xD => -5: Voltage correction -10mV\n0xC => -4: Voltage correction -8mV\n0xB => -3: Voltage correction -6mV\n0xA => -2: Voltage correction -4mV\n0x9 => -1: Voltage correction -2mV\n0x8 == 0x0 => 0: Voltage correction 0mV\n0x1 => 1: Voltage correction +2mV\n0x2 => 2: Voltage correction +4mV\n0x3 => 3: Voltage correction +6mV\n0x4 => 4: Voltage correction +8mV\n0x5 => 5: Voltage correction +10mV\n0x6 => 6: Voltage correction +12mV\n0x7 => 7: Voltage correction +14mV"]
        #[inline(always)]
        pub fn gainc3(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Calgainc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Calgainc_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Coarse-grained gain calibration value for gain=6 setting\nsee description of GAINC3"]
        #[inline(always)]
        pub fn gainc6(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Calgainc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,Calgainc_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Coarse-grained gain calibration value for gain=12 setting\nsee description of GAINC3"]
        #[inline(always)]
        pub fn gainc12(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Calgainc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Calgainc_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Calgainc {
        #[inline(always)]
        fn default() -> Calgainc {
            <crate::RegValueT<Calgainc_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calgainf_SPEC;
    impl crate::sealed::RegSpec for Calgainf_SPEC {
        type DataType = u32;
    }

    #[doc = "SARADC Fine-grained Gain Calibration Values"]
    pub type Calgainf = crate::RegValueT<Calgainf_SPEC>;

    impl Calgainf {
        #[doc = "7-bit signed fine-grained gain calibration value for gain=3 setting"]
        #[inline(always)]
        pub fn gainf3(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Calgainf_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Calgainf_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7-bit signed fine-grained gain calibration value for gain=6 setting"]
        #[inline(always)]
        pub fn gainf6(
            self,
        ) -> crate::common::RegisterField<8, 0x7f, 1, 0, u8, u8, Calgainf_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7f,1,0,u8,u8,Calgainf_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "7-bit signed fine-grained gain calibration value for gain=12 setting"]
        #[inline(always)]
        pub fn gainf12(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, Calgainf_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,Calgainf_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Calgainf {
        #[inline(always)]
        fn default() -> Calgainf {
            <crate::RegValueT<Calgainf_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "SAR ADC Controller"]
#[non_exhaustive]
pub struct _Sar;

#[doc = "SAR ADC Controller"]
pub type Sar = &'static _Sar;

unsafe impl ::core::marker::Sync for _Sar {}
impl _Sar {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "SAR Sequencer Table Entries"]
    #[inline(always)]
    pub const fn seq_entry(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sar::SeqEntry_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x100usize))
        }
    }

    #[doc = "SAR Sequencer MUX select alias registers"]
    #[inline(always)]
    pub const fn entry_mux_sel_alias(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sar::EntryMuxSelAlias_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x200usize))
        }
    }

    #[doc = "SAR configuration and result registers"]
    #[inline(always)]
    pub const fn cfg(self) -> crate::hppass::sar::Cfg {
        unsafe {
            crate::hppass::sar::_Cfg::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(1024usize))
        }
    }

    #[doc = "SAR FIR coefficient and tap registers"]
    #[inline(always)]
    pub fn fir(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::hppass::sar::_Fir, 2, 0x80> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }
}

unsafe impl AsPtr for _Sar {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod sar {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SeqEntry_SPEC;
    impl crate::sealed::RegSpec for SeqEntry_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR Sequencer Table Entries"]
    pub type SeqEntry = crate::RegValueT<SeqEntry_SPEC>;

    impl SeqEntry {
        #[doc = "These bits enable the 12 direct samplers in this Entry.  When this Entry is triggered, any samplers with a bit set to \'1\' will be simultaneously sampled, held, and then converted.  There is a 1-1 correspondence between these 12 samplers and the first 12 result channels. Therefore SAR results may be found in SAR_CFG.CHAN_RESULT0 - CHAN_RESULT12\n\nWhen pseudo differential or PD is enabled in an even channel  (SAR_CFG.CHAN_CFG.DIFF_EN) that sampler/channel it is the positive input of the PD pair, and the corresponding odd channel becomes the negative input. The result is processed and stored as specified in the even channel (e.g. AVG, FIR, RESULT REG,FIFO)"]
        #[inline(always)]
        pub fn direct_sampler_en(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, SeqEntry_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xfff,1,0,u16,u16,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits enable the 4 muxed samplers in this Entry.  When this Entry is triggered any samplers with a bit set to \'1\' will be simultaneously sampled, held, and then converted.  The mux setting for these samplers is determined by the following MUX(i)_SEL fields. Each one of these samplers maps to 4 result channels as determined by the mux setting 0,1,2, or 3 in order.\nThe mapping is:\nMUXED_SAMPLER_EN - bit 12 (sampler 12)  CHAN RESULTS are found in SAR_CFG.CHAN_RESULT12,13,14,15\nMUXED_SAMPLER_EN - bit 13 (sampler 13)  CHAN RESULTS are found in SAR_CFG.CHAN_RESULT16,17,18,19\nMUXED_SAMPLER_EN - bit 14 (sampler 14)  CHAN RESULTS are found in SAR_CFG.CHAN_RESULT20,21,22,23\nMUXED_SAMPLER_EN - bit 15 (sampler 15)  CHAN RESULTS are found in SAR_CFG.CHAN_RESULT24,25,26,27\n\nMuxed samplers may also be specified as pseudo differential sampler pairs, but as described in SAR_CFG.CHAN_CFG.DIFF_EN, there are four possible inputs to each sampler in the even odd sampler pairs 12/13 or 14/15.  Set DIFF_EN for the positive input (also configure post processing and storage specification)  and also set MUX(even)_SEL to match this positive selection. To select the negative input, set the correspoing MUX(odd)_SEL.  The odd bits of this field are ignored when the even sampler is enabled for PD."]
        #[inline(always)]
        pub fn muxed_sampler_en(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, SeqEntry_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits control the input mux selection for sampler 12"]
        #[inline(always)]
        pub fn mux0_sel(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, SeqEntry_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits control the input mux selection for sampler 13"]
        #[inline(always)]
        pub fn mux1_sel(
            self,
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, SeqEntry_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits control the input mux selection for sampler 14"]
        #[inline(always)]
        pub fn mux2_sel(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, SeqEntry_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits control the input mux selection for sampler 15"]
        #[inline(always)]
        pub fn mux3_sel(
            self,
        ) -> crate::common::RegisterField<22, 0x3, 1, 0, u8, u8, SeqEntry_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<22,0x3,1,0,u8,u8,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trigger select for this Entry. By default disabled, or select 1 of 8 hardware triggers or AC trigger.    Normally MCPASS internal triggers are PULSE triggers (see INFRA/TR_HW_MODE), however, a LEVEL trigger may also be used, but the trigger event is always on the positive edge of a LEVEL trigger.\nOnce this ENTRY is triggered, the user must wait for SAR_ENTRY_DONE status to trigger this entry again.  Otherwise a trigger collision status will be set for this ENTRY (see SAR_CFG.SAR_TR_COLLISION and MCPASS_MMIO.MCPASS_INTR)"]
        #[inline(always)]
        pub fn tr_sel(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xf,
            1,
            0,
            seq_entry::TrSel,
            seq_entry::TrSel,
            SeqEntry_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0xf,
                1,
                0,
                seq_entry::TrSel,
                seq_entry::TrSel,
                SeqEntry_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Sample Time Select.  By default there is no additional sample time after the trigger (samplers are transitioned to HOLD state immediately on a trigger event) or select 1 of 3 available Sample Times in SAR_CFG.SAMPLE_TIME registers"]
        #[inline(always)]
        pub fn samp_time_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x3,
            1,
            0,
            seq_entry::SampTimeSel,
            seq_entry::SampTimeSel,
            SeqEntry_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x3,
                1,
                0,
                seq_entry::SampTimeSel,
                seq_entry::SampTimeSel,
                SeqEntry_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This bit selects the priority for this entry.  High Priority samplers ready for conversion witll be processed before Low Priority samplers.\n0: Low Priority\n1: High Priority\n\nIf the application configures a combination of High and Low Priority Entries, depending on the usage demand on the SAR from High Priority Entries, a Low Priority Entry might stay in HOLD state beyond a spec limit (See SAR_CFG.HOLD_VIOLATION and SAR_CFG.HOLD_CNT for more details).  To ensure that the Low priority Entry did not stay in HOLD state beyond this limit, before reading a Low Priority Entry result, check the SAR_CFG.HOLD_VIOLATION status to ensure that the result is within spec."]
        #[inline(always)]
        pub fn priority(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, SeqEntry_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This bit enables continuous conversion for this entry.  When this bit is set, this entry will trigger immediately when the SAR is ENABLED, and will be automatically re-triggered when this ENTRY has been completed.\n\nNOTE: Due to this automatic triggering, the TR_SEL field must be set to DISABLED for this ENTRY\n\nA continuous Entry should have sample time (SAMP_TIME_SEL is not DISABLED), otherwise this Entry will be continously triggered and use the majority of the SAR performance bandwidth.  In other words, sample time is the only way to set the periodicity of a continous Entry."]
        #[inline(always)]
        pub fn cont(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, SeqEntry_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,SeqEntry_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SeqEntry {
        #[inline(always)]
        fn default() -> SeqEntry {
            <crate::RegValueT<SeqEntry_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod seq_entry {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct TrSel_SPEC;
        pub type TrSel = crate::EnumBitfieldStruct<u8, TrSel_SPEC>;
        impl TrSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const TR_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const TR_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const TR_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const TR_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const TR_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const TR_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const TR_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const TR_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const AC: Self = Self::new(9);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct SampTimeSel_SPEC;
        pub type SampTimeSel = crate::EnumBitfieldStruct<u8, SampTimeSel_SPEC>;
        impl SampTimeSel {
            #[doc = "N/A"]
            pub const DISBALED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const SAMPLE_TIME_SEL_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const SAMPLE_TIME_SEL_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const SAMPLE_TIME_SEL_2: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct EntryMuxSelAlias_SPEC;
    impl crate::sealed::RegSpec for EntryMuxSelAlias_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR Sequencer MUX select alias registers"]
    pub type EntryMuxSelAlias = crate::RegValueT<EntryMuxSelAlias_SPEC>;

    impl EntryMuxSelAlias {
        #[doc = "Update SEQ_ENTRY.MUX0_SEL field\nUsing this alias register, the user can read/write directly to the associated routing select fields in a given entry, without the need to do a read-modify-write operation on a SEQ_ENTRY register"]
        #[inline(always)]
        pub fn mux0_sel(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3,
            1,
            0,
            u8,
            u8,
            EntryMuxSelAlias_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                EntryMuxSelAlias_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Update SEQ_ENTRY.MUX1_SEL field"]
        #[inline(always)]
        pub fn mux1_sel(
            self,
        ) -> crate::common::RegisterField<
            18,
            0x3,
            1,
            0,
            u8,
            u8,
            EntryMuxSelAlias_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                18,
                0x3,
                1,
                0,
                u8,
                u8,
                EntryMuxSelAlias_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Update SEQ_ENTRY.MUX2_SEL field"]
        #[inline(always)]
        pub fn mux2_sel(
            self,
        ) -> crate::common::RegisterField<
            20,
            0x3,
            1,
            0,
            u8,
            u8,
            EntryMuxSelAlias_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                20,
                0x3,
                1,
                0,
                u8,
                u8,
                EntryMuxSelAlias_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Update SEQ_ENTRY.MUX3_SEL field"]
        #[inline(always)]
        pub fn mux3_sel(
            self,
        ) -> crate::common::RegisterField<
            22,
            0x3,
            1,
            0,
            u8,
            u8,
            EntryMuxSelAlias_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                22,
                0x3,
                1,
                0,
                u8,
                u8,
                EntryMuxSelAlias_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for EntryMuxSelAlias {
        #[inline(always)]
        fn default() -> EntryMuxSelAlias {
            <crate::RegValueT<EntryMuxSelAlias_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc = "SAR configuration and result registers"]
    #[non_exhaustive]
    pub struct _Cfg;

    #[doc = "SAR configuration and result registers"]
    pub type Cfg = &'static _Cfg;

    unsafe impl ::core::marker::Sync for _Cfg {}
    impl _Cfg {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Control register"]
        #[inline(always)]
        pub const fn ctrl(&self) -> &'static crate::common::Reg<cfg::Ctrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::Ctrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Sampler static enable configuration register"]
        #[inline(always)]
        pub const fn samp_en(
            &self,
        ) -> &'static crate::common::Reg<cfg::SampEn_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SampEn_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Sampler gain configuration register"]
        #[inline(always)]
        pub const fn samp_gain(
            &self,
        ) -> &'static crate::common::Reg<cfg::SampGain_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SampGain_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "Sample Time configuration register"]
        #[inline(always)]
        pub const fn sample_time(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::SampleTime_SPEC, crate::common::RW>,
            3,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10usize))
            }
        }

        #[doc = "FIR configuration register"]
        #[inline(always)]
        pub const fn fir_cfg(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::FirCfg_SPEC, crate::common::RW>,
            2,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x20usize))
            }
        }

        #[doc = "SAR Channel configuration register"]
        #[inline(always)]
        pub const fn chan_cfg(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::ChanCfg_SPEC, crate::common::RW>,
            28,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x30usize))
            }
        }

        #[doc = "Range detect configuration register."]
        #[inline(always)]
        pub const fn range_cfg(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::RangeCfg_SPEC, crate::common::RW>,
            8,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xb0usize))
            }
        }

        #[doc = "Range detect low value register."]
        #[inline(always)]
        pub const fn range_low(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::RangeLow_SPEC, crate::common::RW>,
            8,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xd0usize))
            }
        }

        #[doc = "Range detect high value register."]
        #[inline(always)]
        pub const fn range_high(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::RangeHigh_SPEC, crate::common::RW>,
            8,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xf0usize))
            }
        }

        #[doc = "Channel result register"]
        #[inline(always)]
        pub const fn chan_result(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::ChanResult_SPEC, crate::common::R>,
            28,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(
                    self._svd2pac_as_ptr().add(0x110usize),
                )
            }
        }

        #[doc = "FIR result register"]
        #[inline(always)]
        pub const fn fir_result(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::FirResult_SPEC, crate::common::R>,
            2,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(
                    self._svd2pac_as_ptr().add(0x180usize),
                )
            }
        }

        #[doc = "Channel result mask"]
        #[inline(always)]
        pub const fn result_mask(
            &self,
        ) -> &'static crate::common::Reg<cfg::ResultMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::ResultMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(400usize),
                )
            }
        }

        #[doc = "Channel result register status"]
        #[inline(always)]
        pub const fn result_updated(
            &self,
        ) -> &'static crate::common::Reg<cfg::ResultUpdated_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::ResultUpdated_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(404usize),
                )
            }
        }

        #[doc = "Range status register"]
        #[inline(always)]
        pub const fn range_status(
            &self,
        ) -> &'static crate::common::Reg<cfg::RangeStatus_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::RangeStatus_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(408usize),
                )
            }
        }

        #[doc = "SAR status register"]
        #[inline(always)]
        pub const fn sar_status(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<cfg::SarStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(412usize),
                )
            }
        }

        #[doc = "Entry overflow status"]
        #[inline(always)]
        pub const fn result_overflow(
            &self,
        ) -> &'static crate::common::Reg<cfg::ResultOverflow_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::ResultOverflow_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(416usize),
                )
            }
        }

        #[doc = "Entry trigger collision status"]
        #[inline(always)]
        pub const fn entry_tr_collision(
            &self,
        ) -> &'static crate::common::Reg<cfg::EntryTrCollision_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::EntryTrCollision_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(420usize),
                )
            }
        }

        #[doc = "Entry hold violation status"]
        #[inline(always)]
        pub const fn entry_hold_violation(
            &self,
        ) -> &'static crate::common::Reg<cfg::EntryHoldViolation_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::EntryHoldViolation_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(424usize),
                )
            }
        }

        #[doc = "Entry hold violation count"]
        #[inline(always)]
        pub const fn entry_hold_cnt(
            &self,
        ) -> &'static crate::common::Reg<cfg::EntryHoldCnt_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::EntryHoldCnt_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(428usize),
                )
            }
        }

        #[doc = "SAR Interrupt register"]
        #[inline(always)]
        pub const fn sar_result_intr(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarResultIntr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SarResultIntr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(512usize),
                )
            }
        }

        #[doc = "SAR Interrupt request set register"]
        #[inline(always)]
        pub const fn sar_result_intr_set(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarResultIntrSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SarResultIntrSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(516usize),
                )
            }
        }

        #[doc = "SAR Interrupt request mask"]
        #[inline(always)]
        pub const fn sar_result_intr_mask(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarResultIntrMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SarResultIntrMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(520usize),
                )
            }
        }

        #[doc = "SAR Interrupt request masked"]
        #[inline(always)]
        pub const fn sar_result_intr_masked(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarResultIntrMasked_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<cfg::SarResultIntrMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(524usize),
                )
            }
        }

        #[doc = "SAR Range Interrupt register"]
        #[inline(always)]
        pub const fn sar_range_intr(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarRangeIntr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SarRangeIntr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(528usize),
                )
            }
        }

        #[doc = "SAR Range Interrupt request set register"]
        #[inline(always)]
        pub const fn sar_range_intr_set(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarRangeIntrSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SarRangeIntrSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(532usize),
                )
            }
        }

        #[doc = "SAR Range Interrupt request mask"]
        #[inline(always)]
        pub const fn sar_range_intr_mask(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarRangeIntrMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::SarRangeIntrMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(536usize),
                )
            }
        }

        #[doc = "SAR Range Interrupt request masked"]
        #[inline(always)]
        pub const fn sar_range_intr_masked(
            &self,
        ) -> &'static crate::common::Reg<cfg::SarRangeIntrMasked_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<cfg::SarRangeIntrMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(540usize),
                )
            }
        }

        #[doc = "Channel result register packed with 2 results per register"]
        #[inline(always)]
        pub const fn chan_result_packed(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<cfg::ChanResultPacked_SPEC, crate::common::R>,
            14,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(
                    self._svd2pac_as_ptr().add(0x230usize),
                )
            }
        }

        #[doc = "AROUTE control mode"]
        #[inline(always)]
        pub const fn aroute_ctrl_mode(
            &self,
        ) -> &'static crate::common::Reg<cfg::ArouteCtrlMode_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::ArouteCtrlMode_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(768usize),
                )
            }
        }

        #[doc = "AROUTE firmware switch control set (individual)"]
        #[inline(always)]
        pub const fn aroute_fw_ctrl(
            &self,
        ) -> &'static crate::common::Reg<cfg::ArouteFwCtrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::ArouteFwCtrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(772usize),
                )
            }
        }

        #[doc = "AROUTE firmware switch control clear (individual)"]
        #[inline(always)]
        pub const fn aroute_fw_ctrl_clr(
            &self,
        ) -> &'static crate::common::Reg<cfg::ArouteFwCtrlClr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::ArouteFwCtrlClr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(776usize),
                )
            }
        }

        #[doc = "AROUTE switch status"]
        #[inline(always)]
        pub const fn aroute_status(
            &self,
        ) -> &'static crate::common::Reg<cfg::ArouteStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<cfg::ArouteStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(780usize),
                )
            }
        }

        #[doc = "Temperture Sensor Control"]
        #[inline(always)]
        pub const fn tempsense_ctrl(
            &self,
        ) -> &'static crate::common::Reg<cfg::TempsenseCtrl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<cfg::TempsenseCtrl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(784usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Cfg {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod cfg {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Ctrl_SPEC;
        impl crate::sealed::RegSpec for Ctrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Control register"]
        pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

        impl Ctrl {
            #[doc = "SARADC VREF selection."]
            #[inline(always)]
            pub fn vref_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                ctrl::VrefSel,
                ctrl::VrefSel,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    ctrl::VrefSel,
                    ctrl::VrefSel,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Low Supply Mode control - set this bit if VDDA supply range < 2.7V"]
            #[inline(always)]
            pub fn low_supply_mode(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x1,
                1,
                0,
                ctrl::LowSupplyMode,
                ctrl::LowSupplyMode,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x1,
                    1,
                    0,
                    ctrl::LowSupplyMode,
                    ctrl::LowSupplyMode,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Calibration Offset on SAR Enable\n\nAll selected CAL routines (OFFSET, LINEARITY, GAIN) in this register are run if these bits are set when the AC enables the SAR.  The user must wait for BLOCK_READY (polling or interrupt) at which time SAR CAL and initialization is complete, before starting the application."]
            #[inline(always)]
            pub fn startup_cal_offset_en(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x1,
                1,
                0,
                ctrl::StartupCalOffsetEn,
                ctrl::StartupCalOffsetEn,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x1,
                    1,
                    0,
                    ctrl::StartupCalOffsetEn,
                    ctrl::StartupCalOffsetEn,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Calibration Linearity on SAR Enable"]
            #[inline(always)]
            pub fn startup_cal_linearity_en(
                self,
            ) -> crate::common::RegisterField<
                5,
                0x1,
                1,
                0,
                ctrl::StartupCalLinearityEn,
                ctrl::StartupCalLinearityEn,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    5,
                    0x1,
                    1,
                    0,
                    ctrl::StartupCalLinearityEn,
                    ctrl::StartupCalLinearityEn,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Calibrate Gain on SAR Enable"]
            #[inline(always)]
            pub fn startup_cal_gain_en(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x1,
                1,
                0,
                ctrl::StartupCalGainEn,
                ctrl::StartupCalGainEn,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x1,
                    1,
                    0,
                    ctrl::StartupCalGainEn,
                    ctrl::StartupCalGainEn,
                    Ctrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "FIFO Channel Number Identifier Enable"]
            #[inline(always)]
            pub fn chan_id_en(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                ctrl::ChanIdEn,
                ctrl::ChanIdEn,
                Ctrl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    ctrl::ChanIdEn,
                    ctrl::ChanIdEn,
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
                #[doc = "N/A"]
                pub const VDDA: Self = Self::new(0);

                #[doc = "N/A"]
                pub const EXT_REF: Self = Self::new(1);

                #[doc = "N/A"]
                pub const RSVD_2: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RSVD_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct LowSupplyMode_SPEC;
            pub type LowSupplyMode = crate::EnumBitfieldStruct<u8, LowSupplyMode_SPEC>;
            impl LowSupplyMode {
                #[doc = "Disabled, VDDA supply is >= 2.7V"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "Enabled, VDDA supply is < 2.7V"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct StartupCalOffsetEn_SPEC;
            pub type StartupCalOffsetEn = crate::EnumBitfieldStruct<u8, StartupCalOffsetEn_SPEC>;
            impl StartupCalOffsetEn {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct StartupCalLinearityEn_SPEC;
            pub type StartupCalLinearityEn =
                crate::EnumBitfieldStruct<u8, StartupCalLinearityEn_SPEC>;
            impl StartupCalLinearityEn {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct StartupCalGainEn_SPEC;
            pub type StartupCalGainEn = crate::EnumBitfieldStruct<u8, StartupCalGainEn_SPEC>;
            impl StartupCalGainEn {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ChanIdEn_SPEC;
            pub type ChanIdEn = crate::EnumBitfieldStruct<u8, ChanIdEn_SPEC>;
            impl ChanIdEn {
                #[doc = "When the FIFO is selected for a channel or FIR result (optional), 16-bit result data is stored in FIFO without tagging in the following format\n<00000>, <16-bit result>"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "Result data is stored in FIFO is tagged with channel number identifier and stored as follows\n<5-bit chan_num>, <16-bit result>, where the 5-bit chan_num is 0-27 for channel results, and 30, 31 for FIR results"]
                pub const ENABLED: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SampEn_SPEC;
        impl crate::sealed::RegSpec for SampEn_SPEC {
            type DataType = u32;
        }

        #[doc = "Sampler static enable configuration register"]
        pub type SampEn = crate::RegValueT<SampEn_SPEC>;

        impl SampEn {
            #[doc = "Static Enables for Direct Samplers.  Must be set if in use by application, otherwise it is OFF and must not be selected in any SAR Entry.\n\nA given SAR Entry is considered invalid if 1) There are no Samplers enabled and 2) For the given set of enabled Samplers, they all must be powered ON with this static setting.  If the Entry is invalid, no action will be taken in the SAR sequencer if this Entry is triggered."]
            #[inline(always)]
            pub fn direct_samp_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                SampEn_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    SampEn_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Static Enables for Muxed Samplers. Must be set if in use by application, otherwise it is OFF and must not be selected in any SAR Entry."]
            #[inline(always)]
            pub fn muxed_samp_en(
                self,
            ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, SampEn_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<12,0xf,1,0,u8,u8,SampEn_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for SampEn {
            #[inline(always)]
            fn default() -> SampEn {
                <crate::RegValueT<SampEn_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SampGain_SPEC;
        impl crate::sealed::RegSpec for SampGain_SPEC {
            type DataType = u32;
        }

        #[doc = "Sampler gain configuration register"]
        pub type SampGain = crate::RegValueT<SampGain_SPEC>;

        impl SampGain {
            #[doc = "Static Sampler Gain\nConfigure this register BEFORE enabling the SAR, it must be static during SAR operation.\n0 = GAIN of 1 (default)\n1 = GAIN of 3\n2 = GAIN of 6\n3 = GAIN of 12\nTwo bits per sampler:\nSampler0 gain in \\[1:0\\]\nSampler1 gain in \\[3:2\\]\nSampler2 gain in \\[5:4\\]\n...\nSampler14 gain in \\[29:28\\]\nSampler15 gain in \\[31:30\\]\n\nNOTE: If Psuedo Differential (PD) mode is enabled for a given Channel (see CHAN_CFG.DIFFERENTIAL_EN), then the associated samplers in the pseudo differential operation must be configured manually in this register to have the same SAMP_GAIN.\nFor example if CHAN_CFG0 is set for PD mode, the associated differential samplers 0 and 1 should be set to the same gain."]
            #[inline(always)]
            pub fn samp_gain(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SampGain_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    SampGain_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SampGain {
            #[inline(always)]
            fn default() -> SampGain {
                <crate::RegValueT<SampGain_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SampleTime_SPEC;
        impl crate::sealed::RegSpec for SampleTime_SPEC {
            type DataType = u32;
        }

        #[doc = "Sample Time configuration register"]
        pub type SampleTime = crate::RegValueT<SampleTime_SPEC>;

        impl SampleTime {
            #[doc = "Sample time (aperture) in given by (SAMPLE_TIME+1) clock cycles of CLK_HF/2.  The range is 0..1023, which results in:\n1*CLK_HF/2 - 1024 * CLK_HF/2  cycles\n\nThere are 3 sample time registers and each ENTRY (SEQ_ENTRY.SAMPLE_TIME_SEL) can select DISABLED if no sample time is needed (see below) or one of these 3 registers if sample time is needed.\n\nWHEN SAMPLE TIME IS NOT REQUIRED:\nIf 0 sample time is selected in SEQ_ENTRY.SAMPLE_TIME_SEL, this means when the trigger for that ENTRY is asserted, all the channels in that ENTRY are transitioned to HOLD state immediately and are queued for conversion. This scenario works well for DIRECT CHANNELS, because each input has a dedicated sampler which is either sampling, holding for conversion.  Therefore after a given trigger, if the subsequent trigger is spaced out is time greater than or equal to the time required for all ENTRY channels to convert, plus a minimum sample time, no additional sample time (as would be programmed in this register) will be needed.\n\nWHEN SAMPLE TIME IS REQUIRED\nIn the case of MUXed samplers, sample time is normally required because the routing is switched to the configured selections (SEQ_TABLE.MUXn_SEL) on trigger assertion. In this case minimum sample time is required.  In a special case, however, if the mux selection is fixed and not changing, then it is equivalent to a direct connection, and in that case additional sampling time may not be required."]
            #[inline(always)]
            pub fn sample_time(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                SampleTime_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    SampleTime_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SampleTime {
            #[inline(always)]
            fn default() -> SampleTime {
                <crate::RegValueT<SampleTime_SPEC> as RegisterValue<_>>::new(31)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct FirCfg_SPEC;
        impl crate::sealed::RegSpec for FirCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "FIR configuration register"]
        pub type FirCfg = crate::RegValueT<FirCfg_SPEC>;

        impl FirCfg {
            #[doc = "Select which SAR channel will be the source for a given FIR input.  When a new conversion output is available, the 16-tap FIR calculation is initiated (17 cycles for 16 taps), and a new FIR output is generated."]
            #[inline(always)]
            pub fn channel_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1f,
                1,
                0,
                fir_cfg::ChannelSel,
                fir_cfg::ChannelSel,
                FirCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1f,
                    1,
                    0,
                    fir_cfg::ChannelSel,
                    fir_cfg::ChannelSel,
                    FirCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Wait for 16 samples before the first output is stored into a FIR_RESULT register or FIFO.  This allows the user to ignore the FIR outputs until the FIR pipeline is initialized.  ."]
            #[inline(always)]
            pub fn wait_tap_init(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                fir_cfg::WaitTapInit,
                fir_cfg::WaitTapInit,
                FirCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    fir_cfg::WaitTapInit,
                    fir_cfg::WaitTapInit,
                    FirCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Range detection.  Select 1 of the 8 RANGE detection modules"]
            #[inline(always)]
            pub fn range_sel(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                fir_cfg::RangeSel,
                fir_cfg::RangeSel,
                FirCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    fir_cfg::RangeSel,
                    fir_cfg::RangeSel,
                    FirCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "FIFO selections.  Select 1 of the 4 for FIFOs for data storage\nThere is a global setting for the number of FIFOs to be configured in LPPASS_MMIO/FIFO_CFG/CFG.  If te indicated FIFO in this field is not configured, this setting will be ignored."]
            #[inline(always)]
            pub fn fifo_sel(
                self,
            ) -> crate::common::RegisterField<
                28,
                0x7,
                1,
                0,
                fir_cfg::FifoSel,
                fir_cfg::FifoSel,
                FirCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0x7,
                    1,
                    0,
                    fir_cfg::FifoSel,
                    fir_cfg::FifoSel,
                    FirCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for FirCfg {
            #[inline(always)]
            fn default() -> FirCfg {
                <crate::RegValueT<FirCfg_SPEC> as RegisterValue<_>>::new(256)
            }
        }
        pub mod fir_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ChannelSel_SPEC;
            pub type ChannelSel = crate::EnumBitfieldStruct<u8, ChannelSel_SPEC>;
            impl ChannelSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const CHANNEL_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const CHANNEL_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const CHANNEL_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const CHANNEL_3: Self = Self::new(4);

                #[doc = "N/A"]
                pub const CHANNEL_4: Self = Self::new(5);

                #[doc = "N/A"]
                pub const CHANNEL_5: Self = Self::new(6);

                #[doc = "N/A"]
                pub const CHANNEL_6: Self = Self::new(7);

                #[doc = "N/A"]
                pub const CHANNEL_7: Self = Self::new(8);

                #[doc = "N/A"]
                pub const CHANNEL_8: Self = Self::new(9);

                #[doc = "N/A"]
                pub const CHANNEL_9: Self = Self::new(10);

                #[doc = "N/A"]
                pub const CHANNEL_10: Self = Self::new(11);

                #[doc = "N/A"]
                pub const CHANNEL_11: Self = Self::new(12);

                #[doc = "N/A"]
                pub const CHANNEL_12: Self = Self::new(13);

                #[doc = "N/A"]
                pub const CHANNEL_13: Self = Self::new(14);

                #[doc = "N/A"]
                pub const CHANNEL_14: Self = Self::new(15);

                #[doc = "N/A"]
                pub const CHANNEL_15: Self = Self::new(16);

                #[doc = "N/A"]
                pub const CHANNEL_16: Self = Self::new(17);

                #[doc = "N/A"]
                pub const CHANNEL_17: Self = Self::new(18);

                #[doc = "N/A"]
                pub const CHANNEL_18: Self = Self::new(19);

                #[doc = "N/A"]
                pub const CHANNEL_19: Self = Self::new(20);

                #[doc = "N/A"]
                pub const CHANNEL_20: Self = Self::new(21);

                #[doc = "N/A"]
                pub const CHANNEL_21: Self = Self::new(22);

                #[doc = "N/A"]
                pub const CHANNEL_22: Self = Self::new(23);

                #[doc = "N/A"]
                pub const CHANNEL_23: Self = Self::new(24);

                #[doc = "N/A"]
                pub const CHANNEL_24: Self = Self::new(25);

                #[doc = "N/A"]
                pub const CHANNEL_25: Self = Self::new(26);

                #[doc = "N/A"]
                pub const CHANNEL_26: Self = Self::new(27);

                #[doc = "N/A"]
                pub const CHANNEL_27: Self = Self::new(28);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct WaitTapInit_SPEC;
            pub type WaitTapInit = crate::EnumBitfieldStruct<u8, WaitTapInit_SPEC>;
            impl WaitTapInit {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct RangeSel_SPEC;
            pub type RangeSel = crate::EnumBitfieldStruct<u8, RangeSel_SPEC>;
            impl RangeSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const RANGE_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const RANGE_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RANGE_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const RANGE_3: Self = Self::new(4);

                #[doc = "N/A"]
                pub const RANGE_4: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RANGE_5: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RANGE_6: Self = Self::new(7);

                #[doc = "N/A"]
                pub const RANGE_7: Self = Self::new(8);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct FifoSel_SPEC;
            pub type FifoSel = crate::EnumBitfieldStruct<u8, FifoSel_SPEC>;
            impl FifoSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const FIFO_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const FIFO_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const FIFO_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const FIFO_3: Self = Self::new(4);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ChanCfg_SPEC;
        impl crate::sealed::RegSpec for ChanCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Channel configuration register"]
        pub type ChanCfg = crate::RegValueT<ChanCfg_SPEC>;

        impl ChanCfg {
            #[doc = "Differential Enable."]
            #[inline(always)]
            pub fn differential_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                chan_cfg::DifferentialEn,
                chan_cfg::DifferentialEn,
                ChanCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    chan_cfg::DifferentialEn,
                    chan_cfg::DifferentialEn,
                    ChanCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Signed Data Option"]
            #[inline(always)]
            pub fn signed(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1,
                1,
                0,
                chan_cfg::Signed,
                chan_cfg::Signed,
                ChanCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1,
                    1,
                    0,
                    chan_cfg::Signed,
                    chan_cfg::Signed,
                    ChanCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rsvd_11_8(
                self,
            ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, ChanCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xf,1,0,u8,u8,ChanCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn rsvd_15_12(
                self,
            ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, ChanCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<12,0xf,1,0,u8,u8,ChanCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable and select a RANGE resource for this channel"]
            #[inline(always)]
            pub fn range_sel(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                chan_cfg::RangeSel,
                chan_cfg::RangeSel,
                ChanCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    chan_cfg::RangeSel,
                    chan_cfg::RangeSel,
                    ChanCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable averaging for this channel.  This implementation is accumulation only. There is no hardware shift option.  For example, if AVG_2 is selected, the RESULT register (or FIFO) will contain a 13-bit result, for AVG_4 the RESULT register will contain a 14-bit result, etc."]
            #[inline(always)]
            pub fn avg_sel(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x7,
                1,
                0,
                chan_cfg::AvgSel,
                chan_cfg::AvgSel,
                ChanCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x7,
                    1,
                    0,
                    chan_cfg::AvgSel,
                    chan_cfg::AvgSel,
                    ChanCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "FIFO Select.  Select 1 of the 4 for FIFO data storage.\nThere is a global setting for the number of FIFOs to be configured in LPPASS_MMIO/FIFO_CFG/CFG.  If te indicated FIFO in this field is not configured, this setting will be ignored."]
            #[inline(always)]
            pub fn fifo_sel(
                self,
            ) -> crate::common::RegisterField<
                28,
                0x7,
                1,
                0,
                chan_cfg::FifoSel,
                chan_cfg::FifoSel,
                ChanCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0x7,
                    1,
                    0,
                    chan_cfg::FifoSel,
                    chan_cfg::FifoSel,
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
            pub struct DifferentialEn_SPEC;
            pub type DifferentialEn = crate::EnumBitfieldStruct<u8, DifferentialEn_SPEC>;
            impl DifferentialEn {
                #[doc = "Single Ended operation"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "Pseudo Differential operation\n\nNOTE: Averaging (AVG_SEL below) is not available for this channel if Pseudo Differential is enabled. AVG_SEL must be set to the default DISABLED.\n\nPOS and NEG inputs are simultaneously sampled, and then subtracted in hardware. Result is stored in the associated POS Channel RESULT reg\n\nChannels 0 - 11:  There are 6 differential (even, odd) pairs.\n\nExample: Setting DIFFERENTIAL_EN in CHAN CFG 0 configures Sampler 0 as the POS input, and then Channel 1/Sampler 1 is automatically set as the NEG input. The result is stored in CHAN_RESULT 0.\n\nChannels 12 - 27:  These are muxed channels which operate with 4 Samplers. so there are two differential pair groups\n   Pair 1: CHAN 12-15, Sampler 12 (POS), CHAN 16-19, Sampler 13 (NEG)\n   Pair 2: CHAN 20-23, Sampler 14 (POS), CHAN 24-27, Sampler 15 (NEG)\nAny channel of the even sampler could be PD-paired with any channel from the odd sampler\n\nExample: Setting DIFFERENTIAL_EN in CHAN_CFG 14, implies that Sampler 12 is the POS input where the SEQ_ENTRY.MUX0_SEL select must be set to 2 in the Entry configuration (see SEQ_ENTRY.MUXED_SAMPLER_EN for this mapping).  Sampler 13 is automatically configured as the NEG input where input selection/routing is controlled by the SEQ_ENTRY.MUX1_SEL .The result is stored in CHAN_RESULT 14.\n\nThis setting will be ignored for the NEG input channels 1,3,5,7,9,11, 16-19, 24-28"]
                pub const ENABLED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Signed_SPEC;
            pub type Signed = crate::EnumBitfieldStruct<u8, Signed_SPEC>;
            impl Signed {
                #[doc = "Result data unsigned"]
                pub const UNSIGNED: Self = Self::new(0);

                #[doc = "Result data is signed (sign extended if needed)"]
                pub const SIGNED: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct RangeSel_SPEC;
            pub type RangeSel = crate::EnumBitfieldStruct<u8, RangeSel_SPEC>;
            impl RangeSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const RANGE_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const RANGE_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RANGE_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const RANGE_3: Self = Self::new(4);

                #[doc = "N/A"]
                pub const RANGE_4: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RANGE_5: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RANGE_6: Self = Self::new(7);

                #[doc = "N/A"]
                pub const RANGE_7: Self = Self::new(8);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct AvgSel_SPEC;
            pub type AvgSel = crate::EnumBitfieldStruct<u8, AvgSel_SPEC>;
            impl AvgSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const AVG_2: Self = Self::new(1);

                #[doc = "N/A"]
                pub const AVG_4: Self = Self::new(2);

                #[doc = "N/A"]
                pub const AVG_8: Self = Self::new(3);

                #[doc = "N/A"]
                pub const AVG_16: Self = Self::new(4);

                #[doc = "N/A"]
                pub const RSVD_5: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RSVD_6: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RSVD_7: Self = Self::new(7);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct FifoSel_SPEC;
            pub type FifoSel = crate::EnumBitfieldStruct<u8, FifoSel_SPEC>;
            impl FifoSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const FIFO_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const FIFO_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const FIFO_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const FIFO_3: Self = Self::new(4);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RangeCfg_SPEC;
        impl crate::sealed::RegSpec for RangeCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Range detect configuration register."]
        pub type RangeCfg = crate::RegValueT<RangeCfg_SPEC>;

        impl RangeCfg {
            #[doc = "Range condition select."]
            #[inline(always)]
            pub fn range_cond(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                range_cfg::RangeCond,
                range_cfg::RangeCond,
                RangeCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    range_cfg::RangeCond,
                    range_cfg::RangeCond,
                    RangeCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RangeCfg {
            #[inline(always)]
            fn default() -> RangeCfg {
                <crate::RegValueT<RangeCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod range_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct RangeCond_SPEC;
            pub type RangeCond = crate::EnumBitfieldStruct<u8, RangeCond_SPEC>;
            impl RangeCond {
                #[doc = "result < RANGE_LOW"]
                pub const BELOW: Self = Self::new(0);

                #[doc = "RANGE_LOW <= result < RANGE_HIGH"]
                pub const INSIDE: Self = Self::new(1);

                #[doc = "result > RANGE_HIGH"]
                pub const ABOVE: Self = Self::new(2);

                #[doc = "result < RANGE_LOW || result >= RANGE_HIGH"]
                pub const OUTSIDE: Self = Self::new(3);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RangeLow_SPEC;
        impl crate::sealed::RegSpec for RangeLow_SPEC {
            type DataType = u32;
        }

        #[doc = "Range detect low value register."]
        pub type RangeLow = crate::RegValueT<RangeLow_SPEC>;

        impl RangeLow {
            #[doc = "Low threshold for range detect\nNOTE on unsigned/signed\nADC RESULT RANGE (inclding averaging): If the channel that is selecting a given RANGE is declared as signed (CHAN_CFG.SIGNED), then the RANGE_HIGH and RANGE_LOW will be considered as signed 16-bit values, otherwise they will be considered as unsigned 16-bit values.\nFIR RESULT RANGE:The FIR output is considered as signed, therefore the RANGE_HIGH and RANGE_LOW for FIR comparison are always considered as signed 16-bit values."]
            #[inline(always)]
            pub fn range_low(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                RangeLow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RangeLow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RangeLow {
            #[inline(always)]
            fn default() -> RangeLow {
                <crate::RegValueT<RangeLow_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RangeHigh_SPEC;
        impl crate::sealed::RegSpec for RangeHigh_SPEC {
            type DataType = u32;
        }

        #[doc = "Range detect high value register."]
        pub type RangeHigh = crate::RegValueT<RangeHigh_SPEC>;

        impl RangeHigh {
            #[doc = "High threshold for range detect\nSee RANGE_LOW for signed/unsigned usage rules"]
            #[inline(always)]
            pub fn range_high(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                RangeHigh_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    RangeHigh_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RangeHigh {
            #[inline(always)]
            fn default() -> RangeHigh {
                <crate::RegValueT<RangeHigh_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ChanResult_SPEC;
        impl crate::sealed::RegSpec for ChanResult_SPEC {
            type DataType = u32;
        }

        #[doc = "Channel result register"]
        pub type ChanResult = crate::RegValueT<ChanResult_SPEC>;

        impl ChanResult {
            #[doc = "SAR conversion working data of the channel. The data is written here if the corresponding bit if RESULT_MASK is set. (default is to write to CHAN_RESULT).  The RESULT_MASK may be cleared if the channel data is targeted for the FIFO."]
            #[inline(always)]
            pub fn result(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                ChanResult_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    ChanResult_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ChanResult {
            #[inline(always)]
            fn default() -> ChanResult {
                <crate::RegValueT<ChanResult_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct FirResult_SPEC;
        impl crate::sealed::RegSpec for FirResult_SPEC {
            type DataType = u32;
        }

        #[doc = "FIR result register"]
        pub type FirResult = crate::RegValueT<FirResult_SPEC>;

        impl FirResult {
            #[doc = "FIR output data. The data is written here if the corresponding bit in RESULT_MASK is set. (default is to write to FIR_RESULT) . The RESULT_MASK may be cleared if the FIR data is targeted for the FIFO."]
            #[inline(always)]
            pub fn result(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                FirResult_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    FirResult_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for FirResult {
            #[inline(always)]
            fn default() -> FirResult {
                <crate::RegValueT<FirResult_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ResultMask_SPEC;
        impl crate::sealed::RegSpec for ResultMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Channel result mask"]
        pub type ResultMask = crate::RegValueT<ResultMask_SPEC>;

        impl ResultMask {
            #[doc = "If set (default) the CHAN_RESULT register will be used to store SAR conversion data for a given Entry and the associated ENTRY_DONE Interrupt will be generated.   If this bit isn\'t set, the channel must be configured to store the result in a FIFO and the ENTRY_DONE Interrupt will not be generated."]
            #[inline(always)]
            pub fn chan_result_mask(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                ResultMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    ResultMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "If set (default) the FIR_RESULT register will be used to store SAR conversion data for a given Entry and the associated ENTRY_DONE Interrupt will be generated.   If this bit isn\'t set, the channel must be configured to store the result in a FIFO and the ENTRY_DONE Interrupt will not be generated."]
            #[inline(always)]
            pub fn fir_result_mask(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                ResultMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ResultMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ResultMask {
            #[inline(always)]
            fn default() -> ResultMask {
                <crate::RegValueT<ResultMask_SPEC> as RegisterValue<_>>::new(3489660927)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ResultUpdated_SPEC;
        impl crate::sealed::RegSpec for ResultUpdated_SPEC {
            type DataType = u32;
        }

        #[doc = "Channel result register status"]
        pub type ResultUpdated = crate::RegValueT<ResultUpdated_SPEC>;

        impl ResultUpdated {
            #[doc = "Each bit will be set when the corresponding CHAN_RESULT register is updated with a new result.   Write 1 to clear."]
            #[inline(always)]
            pub fn chan_result_updated(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                ResultUpdated_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    ResultUpdated_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Each bit will be set when the corresponding FIR_RESULT register is updated with a new result.   Write 1 to clear."]
            #[inline(always)]
            pub fn fir_result_updated(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                ResultUpdated_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ResultUpdated_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ResultUpdated {
            #[inline(always)]
            fn default() -> ResultUpdated {
                <crate::RegValueT<ResultUpdated_SPEC> as RegisterValue<_>>::new(0)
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
            #[doc = "A given bit in this register will be set if the conversion result (after averaging) of that channel met the condition specified by the selected RANGE registers. Write with \'1\' to clear bit."]
            #[inline(always)]
            pub fn chan_range(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                RangeStatus_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RangeStatus_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "A given bit in this register will be set if the conversion result (after averaging) of that channel met the condition specified by the selected RANGE registers. Write with \'1\' to clear bit."]
            #[inline(always)]
            pub fn fir_range(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                RangeStatus_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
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

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarStatus_SPEC;
        impl crate::sealed::RegSpec for SarStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR status register"]
        pub type SarStatus = crate::RegValueT<SarStatus_SPEC>;

        impl SarStatus {
            #[doc = "If high then the SAR is busy with a conversion. This bit is always high when CONTINUOUS is set. Firmware should wait for this bit to be low before putting the SAR in power down."]
            #[inline(always)]
            pub fn busy(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, SarStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,SarStatus_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for SarStatus {
            #[inline(always)]
            fn default() -> SarStatus {
                <crate::RegValueT<SarStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ResultOverflow_SPEC;
        impl crate::sealed::RegSpec for ResultOverflow_SPEC {
            type DataType = u32;
        }

        #[doc = "Entry overflow status"]
        pub type ResultOverflow = crate::RegValueT<ResultOverflow_SPEC>;

        impl ResultOverflow {
            #[doc = "The associated bit is set in this register if the new Entry results are written before the associated SAR_RESULT_INTR/ENTRY_DONE bit has been cleared from the previous trigger.  This bit may be cleared by writing a \'1\' to the associated bit.\nAny bit set in this register will cause the MCPASS_INTR.RESULT_OVF bit to be set and this may be confgured to generate an interrupt (see MCPASS_MMIO)."]
            #[inline(always)]
            pub fn entry_result_ovf(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ResultOverflow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    ResultOverflow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "The associated bit is set in this register if the new FIR results are written before the associated SAR_RESULT_INTR/FIR_DONE bit has been cleared from the previous trigger.. This bit may be cleared by writing a \'1\' to the associated bit.\nAny bit set in this register will cause the MCPASS_INTR.RESULT_OVF bit to be set and this may be confgured to generate an interrupt (see MCPASS_MMIO)."]
            #[inline(always)]
            pub fn fir_result_ovf(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                ResultOverflow_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ResultOverflow_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ResultOverflow {
            #[inline(always)]
            fn default() -> ResultOverflow {
                <crate::RegValueT<ResultOverflow_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct EntryTrCollision_SPEC;
        impl crate::sealed::RegSpec for EntryTrCollision_SPEC {
            type DataType = u32;
        }

        #[doc = "Entry trigger collision status"]
        pub type EntryTrCollision = crate::RegValueT<EntryTrCollision_SPEC>;

        impl EntryTrCollision {
            #[doc = "The associated bit is set in this register if an Entry is triggered while processing for the previous trigger is still in progress, including sampling, conversion and post processing.\nWrite a \'1\' to clear status in this register.\nAny bit set in this register will sety the MCPASS_INTR.ENTRY_TR_COLLISION to be set and this may be configured to generate an interrupt (see MCPASS_MMIO/MCPASS_INTR register)."]
            #[inline(always)]
            pub fn entry_col(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                EntryTrCollision_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    EntryTrCollision_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for EntryTrCollision {
            #[inline(always)]
            fn default() -> EntryTrCollision {
                <crate::RegValueT<EntryTrCollision_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct EntryHoldViolation_SPEC;
        impl crate::sealed::RegSpec for EntryHoldViolation_SPEC {
            type DataType = u32;
        }

        #[doc = "Entry hold violation status"]
        pub type EntryHoldViolation = crate::RegValueT<EntryHoldViolation_SPEC>;

        impl EntryHoldViolation {
            #[doc = "The associated bit is set in this register if an Entry (and it\'s associated samplers) are in HOLD state greater than the ENTRY_HOLD_CNT value (see directly below), which indicates the associated channel results may not meet ADC accuracy specs.  Write a \'1\' to clear status in this register.\nAny bit set in this register will sety the MCPASS_INTR.ENTRY_HOLD_VIOLATION to be set and this may be configured to generate an interrupt (see MCPASS_MMIO/MCPASS_INTR register)."]
            #[inline(always)]
            pub fn hold_viol(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                EntryHoldViolation_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    EntryHoldViolation_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for EntryHoldViolation {
            #[inline(always)]
            fn default() -> EntryHoldViolation {
                <crate::RegValueT<EntryHoldViolation_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct EntryHoldCnt_SPEC;
        impl crate::sealed::RegSpec for EntryHoldCnt_SPEC {
            type DataType = u32;
        }

        #[doc = "Entry hold violation count"]
        pub type EntryHoldCnt = crate::RegValueT<EntryHoldCnt_SPEC>;

        impl EntryHoldCnt {
            #[doc = "This is the a global max HOLD count applied to all Entries. (See ENTRY_HOLD_VIOLATION above).\n\nThe resolution of each count is 16 high frequency clock counts.\nFor example, in PSOC C3 the high frequency clock is 160MHz, so each count will be 16/160MHz = 100ns.\nThe default max HOLD time is 3us, thus the default value for this register is 29 (30 counts)\n\nNOTE: The violation can be asserted in the range of HOLD_CNT and HOLD_CNT+1"]
            #[inline(always)]
            pub fn hold_cnt(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                EntryHoldCnt_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    EntryHoldCnt_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for EntryHoldCnt {
            #[inline(always)]
            fn default() -> EntryHoldCnt {
                <crate::RegValueT<EntryHoldCnt_SPEC> as RegisterValue<_>>::new(29)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarResultIntr_SPEC;
        impl crate::sealed::RegSpec for SarResultIntr_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Interrupt register"]
        pub type SarResultIntr = crate::RegValueT<SarResultIntr_SPEC>;

        impl SarResultIntr {
            #[doc = "The associated ENTRY_DONE(N) status is set.  The CHAN_RESULT registers for channels in this entry are ready for reading."]
            #[inline(always)]
            pub fn entry_done(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarResultIntr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "The associated FIR_DONE(N) status is set.  The FIR_RESULT registers for the FIR modules are ready for reading"]
            #[inline(always)]
            pub fn fir_done(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                SarResultIntr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarResultIntr {
            #[inline(always)]
            fn default() -> SarResultIntr {
                <crate::RegValueT<SarResultIntr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarResultIntrSet_SPEC;
        impl crate::sealed::RegSpec for SarResultIntrSet_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Interrupt request set register"]
        pub type SarResultIntrSet = crate::RegValueT<SarResultIntrSet_SPEC>;

        impl SarResultIntrSet {
            #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn entry_done_set(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarResultIntrSet_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntrSet_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fir_done_set(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                SarResultIntrSet_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntrSet_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarResultIntrSet {
            #[inline(always)]
            fn default() -> SarResultIntrSet {
                <crate::RegValueT<SarResultIntrSet_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarResultIntrMask_SPEC;
        impl crate::sealed::RegSpec for SarResultIntrMask_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Interrupt request mask"]
        pub type SarResultIntrMask = crate::RegValueT<SarResultIntrMask_SPEC>;

        impl SarResultIntrMask {
            #[doc = "Mask bit for corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn entry_done_mask(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarResultIntrMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntrMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mask bit for corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn fir_done_mask(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                SarResultIntrMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntrMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarResultIntrMask {
            #[inline(always)]
            fn default() -> SarResultIntrMask {
                <crate::RegValueT<SarResultIntrMask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarResultIntrMasked_SPEC;
        impl crate::sealed::RegSpec for SarResultIntrMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Interrupt request masked"]
        pub type SarResultIntrMasked = crate::RegValueT<SarResultIntrMasked_SPEC>;

        impl SarResultIntrMasked {
            #[doc = "Logical and of corresponding request and mask bits."]
            #[inline(always)]
            pub fn entry_done_masked(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarResultIntrMasked_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntrMasked_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Logical and of corresponding request and mask bits."]
            #[inline(always)]
            pub fn fir_done_masked(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                SarResultIntrMasked_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    SarResultIntrMasked_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarResultIntrMasked {
            #[inline(always)]
            fn default() -> SarResultIntrMasked {
                <crate::RegValueT<SarResultIntrMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarRangeIntr_SPEC;
        impl crate::sealed::RegSpec for SarRangeIntr_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Range Interrupt register"]
        pub type SarRangeIntr = crate::RegValueT<SarRangeIntr_SPEC>;

        impl SarRangeIntr {
            #[doc = "The associated RANGE(N) status is set. The associated RANGE_STATUS is also set and available for reading."]
            #[inline(always)]
            pub fn range(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarRangeIntr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarRangeIntr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarRangeIntr {
            #[inline(always)]
            fn default() -> SarRangeIntr {
                <crate::RegValueT<SarRangeIntr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarRangeIntrSet_SPEC;
        impl crate::sealed::RegSpec for SarRangeIntrSet_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Range Interrupt request set register"]
        pub type SarRangeIntrSet = crate::RegValueT<SarRangeIntrSet_SPEC>;

        impl SarRangeIntrSet {
            #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn range_set(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarRangeIntrSet_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarRangeIntrSet_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarRangeIntrSet {
            #[inline(always)]
            fn default() -> SarRangeIntrSet {
                <crate::RegValueT<SarRangeIntrSet_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarRangeIntrMask_SPEC;
        impl crate::sealed::RegSpec for SarRangeIntrMask_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Range Interrupt request mask"]
        pub type SarRangeIntrMask = crate::RegValueT<SarRangeIntrMask_SPEC>;

        impl SarRangeIntrMask {
            #[doc = "Mask bit for corresponding bit in interrupt request register."]
            #[inline(always)]
            pub fn range_set_mask(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarRangeIntrMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarRangeIntrMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarRangeIntrMask {
            #[inline(always)]
            fn default() -> SarRangeIntrMask {
                <crate::RegValueT<SarRangeIntrMask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SarRangeIntrMasked_SPEC;
        impl crate::sealed::RegSpec for SarRangeIntrMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "SAR Range Interrupt request masked"]
        pub type SarRangeIntrMasked = crate::RegValueT<SarRangeIntrMasked_SPEC>;

        impl SarRangeIntrMasked {
            #[doc = "Logical and of corresponding request and mask bits."]
            #[inline(always)]
            pub fn range_set_masked(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SarRangeIntrMasked_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    SarRangeIntrMasked_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SarRangeIntrMasked {
            #[inline(always)]
            fn default() -> SarRangeIntrMasked {
                <crate::RegValueT<SarRangeIntrMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ChanResultPacked_SPEC;
        impl crate::sealed::RegSpec for ChanResultPacked_SPEC {
            type DataType = u32;
        }

        #[doc = "Channel result register packed with 2 results per register"]
        pub type ChanResultPacked = crate::RegValueT<ChanResultPacked_SPEC>;

        impl ChanResultPacked {
            #[doc = "Even numbered channel results (e.g. 0, 2, 4, ... , 26)"]
            #[inline(always)]
            pub fn result_even(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                ChanResultPacked_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    ChanResultPacked_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Odd numbered channel results. (e.g. 1, 3, 5, ... , 27)"]
            #[inline(always)]
            pub fn result_odd(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                ChanResultPacked_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    ChanResultPacked_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for ChanResultPacked {
            #[inline(always)]
            fn default() -> ChanResultPacked {
                <crate::RegValueT<ChanResultPacked_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ArouteCtrlMode_SPEC;
        impl crate::sealed::RegSpec for ArouteCtrlMode_SPEC {
            type DataType = u32;
        }

        #[doc = "AROUTE control mode"]
        pub type ArouteCtrlMode = crate::RegValueT<ArouteCtrlMode_SPEC>;

        impl ArouteCtrlMode {
            #[doc = "The associated AROUTE MUX is controlled by the SAR sequencer by static FW setting, or AC\n\n0 (default) - Controlled by SAR sequencer using values in SEQ_ENTRY table  MUXi_SEL fields or ENTRY_MUX_SEL_ALIAS register. This programming is explicit and easy to use and is intended for the majority of applications\n\nSetting 1 and 2 below are for advanced usage only.  These settings override any SEQ_ENTRY setting. Therefore care must be taken to program SEQ_ENTRYs to NOT mix AROUTE_CTRL_MODE settings for the MUXes used in a given ENTRY.  Also, for a given MUX using any of these below modes, only 1 ENTRY should specify the usage of that MUX.\n\n1 - Controlled by FW using AROUTE_FW_SET and AROUTE_FW_CLR registers below.  This mode must be used with care.  Configuration is by individual switch control - buy only 1 switch may be set for each MUX, otherwise the routes will be shorted to each other.\n2 - Controlled by AC using ACTRLR/TIMER_TABLE/TT_CFG3/SAR_AROUTE_TR and SAR_AROUTE_SEL fields.  When this mode is used, the AC must be programmed to fully control that ENTRY.  In that case, for example, the external trigger will be routed to the AC code that sets the MUX, triggers that ENTRY, waits for the ENTRY to be completed, switched the MUX to the next selection, triggers that ENTRY again, etc."]
            #[inline(always)]
            pub fn mux0_ctrl(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                u8,
                u8,
                ArouteCtrlMode_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ArouteCtrlMode_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "The associated AROUTE MUX is controlled by the SAR sequencer or by FW, or AC"]
            #[inline(always)]
            pub fn mux1_ctrl(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3,
                1,
                0,
                u8,
                u8,
                ArouteCtrlMode_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ArouteCtrlMode_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "The associated AROUTE MUX is controlled by the SAR sequencer or by FW, or AC"]
            #[inline(always)]
            pub fn mux2_ctrl(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                u8,
                u8,
                ArouteCtrlMode_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ArouteCtrlMode_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "The associated AROUTE MUX is controlled by the SAR sequencer or by FW, or AC"]
            #[inline(always)]
            pub fn mux3_ctrl(
                self,
            ) -> crate::common::RegisterField<
                6,
                0x3,
                1,
                0,
                u8,
                u8,
                ArouteCtrlMode_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    6,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    ArouteCtrlMode_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "NOTE: This register field has been depricated and no longer in use.  It may be left at the default value of \'1\' or it may be cleared to \'0\'."]
            #[inline(always)]
            pub fn tempsense_enabled(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, ArouteCtrlMode_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,ArouteCtrlMode_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Global AROUTE Enable\n1: Enabled (default), controlled using selected MUXn_CTRL method\n0: Disabled, all switches open, overrides all other switch controls."]
            #[inline(always)]
            pub fn aroute_enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, ArouteCtrlMode_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,ArouteCtrlMode_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for ArouteCtrlMode {
            #[inline(always)]
            fn default() -> ArouteCtrlMode {
                <crate::RegValueT<ArouteCtrlMode_SPEC> as RegisterValue<_>>::new(3221225472)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ArouteFwCtrl_SPEC;
        impl crate::sealed::RegSpec for ArouteFwCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "AROUTE firmware switch control set (individual)"]
        pub type ArouteFwCtrl = crate::RegValueT<ArouteFwCtrl_SPEC>;

        impl ArouteFwCtrl {
            #[doc = "Firmware control: 0=open, 1=close switch. Write with \'1\' to set bit.\nTo clear this bit write a \'1\' to the associated bit in AROUTE_FW_CLR register"]
            #[inline(always)]
            pub fn mux0_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, ArouteFwCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,ArouteFwCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for ArouteFwCtrl {
            #[inline(always)]
            fn default() -> ArouteFwCtrl {
                <crate::RegValueT<ArouteFwCtrl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ArouteFwCtrlClr_SPEC;
        impl crate::sealed::RegSpec for ArouteFwCtrlClr_SPEC {
            type DataType = u32;
        }

        #[doc = "AROUTE firmware switch control clear (individual)"]
        pub type ArouteFwCtrlClr = crate::RegValueT<ArouteFwCtrlClr_SPEC>;

        impl ArouteFwCtrlClr {
            #[doc = "Write \'1\' to clear corresponding bit in AROUTE_FW_CTRL.  A read of this register returns the values of AROUTE_FW_CTRL."]
            #[inline(always)]
            pub fn mux0_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<3,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<10,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<11,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, ArouteFwCtrlClr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,ArouteFwCtrlClr_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for ArouteFwCtrlClr {
            #[inline(always)]
            fn default() -> ArouteFwCtrlClr {
                <crate::RegValueT<ArouteFwCtrlClr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ArouteStatus_SPEC;
        impl crate::sealed::RegSpec for ArouteStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "AROUTE switch status"]
        pub type ArouteStatus = crate::RegValueT<ArouteStatus_SPEC>;

        impl ArouteStatus {
            #[doc = "Read back the current state of the associated switch control (regardless of mode)"]
            #[inline(always)]
            pub fn mux0_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux0_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<3, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<3,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<4,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<5,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<6,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux1_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<7,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<9,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<10, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<10,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux2_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<11, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<11,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw0(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<12,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw1(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<13,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw2(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<14,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn mux3_sw3(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, ArouteStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<15,1,0,ArouteStatus_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for ArouteStatus {
            #[inline(always)]
            fn default() -> ArouteStatus {
                <crate::RegValueT<ArouteStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TempsenseCtrl_SPEC;
        impl crate::sealed::RegSpec for TempsenseCtrl_SPEC {
            type DataType = u32;
        }

        #[doc = "Temperture Sensor Control"]
        pub type TempsenseCtrl = crate::RegValueT<TempsenseCtrl_SPEC>;

        impl TempsenseCtrl {
            #[doc = "Used for Delta Vbe Temperature Sensor Algoritm (see BROS for full details)\n0: BJT current is 1uA (default)\n1: Add 8uA to BJT current"]
            #[inline(always)]
            pub fn tempsense_current_sel(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, TempsenseCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,TempsenseCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for TempsenseCtrl {
            #[inline(always)]
            fn default() -> TempsenseCtrl {
                <crate::RegValueT<TempsenseCtrl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "SAR FIR coefficient and tap registers"]
    #[non_exhaustive]
    pub struct _Fir;

    #[doc = "SAR FIR coefficient and tap registers"]
    pub type Fir = &'static _Fir;

    unsafe impl ::core::marker::Sync for _Fir {}
    impl _Fir {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "FIR Coeffecients"]
        #[inline(always)]
        pub const fn fir_coefs(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<fir::FirCoefs_SPEC, crate::common::RW>,
            16,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
            }
        }

        #[doc = "FIR Taps"]
        #[inline(always)]
        pub const fn fir_taps(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<fir::FirTaps_SPEC, crate::common::RW>,
            16,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x40usize))
            }
        }
    }

    unsafe impl AsPtr for _Fir {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod fir {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct FirCoefs_SPEC;
        impl crate::sealed::RegSpec for FirCoefs_SPEC {
            type DataType = u32;
        }

        #[doc = "FIR Coeffecients"]
        pub type FirCoefs = crate::RegValueT<FirCoefs_SPEC>;

        impl FirCoefs {
            #[doc = "FIR Coefficient Value\nThe coefficient values can range from -1+1/215 to 1-1/215 with a resolution of 1/215. The coefficient uses twos-complement notation and the decimal point is fixed to the right of the most significant bit.\nExamples: -0.25 = 0xE000 and 0.25 = 0x2000\n\nNOTE: The max absolute value of the FIR gain must be less than 8 (sum of the coeffients), otherwise the result may overflow the allocated 16-bits."]
            #[inline(always)]
            pub fn coef(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                FirCoefs_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    FirCoefs_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for FirCoefs {
            #[inline(always)]
            fn default() -> FirCoefs {
                <crate::RegValueT<FirCoefs_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct FirTaps_SPEC;
        impl crate::sealed::RegSpec for FirTaps_SPEC {
            type DataType = u32;
        }

        #[doc = "FIR Taps"]
        pub type FirTaps = crate::RegValueT<FirTaps_SPEC>;

        impl FirTaps {
            #[doc = "FIR Tap Value\nIn normal operation R/W by hardware\nOnly when MCPASS IP is enabled and SAR is enabled - these registers may be written to and read by software, typically for debug puposes."]
            #[inline(always)]
            pub fn tap(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                FirTaps_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    FirTaps_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for FirTaps {
            #[inline(always)]
            fn default() -> FirTaps {
                <crate::RegValueT<FirTaps_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "Comparator Slope Generator"]
#[non_exhaustive]
pub struct _Csg;

#[doc = "Comparator Slope Generator"]
pub type Csg = &'static _Csg;

unsafe impl ::core::marker::Sync for _Csg {}
impl _Csg {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "CSG control register"]
    #[inline(always)]
    pub const fn csg_ctrl(
        &self,
    ) -> &'static crate::common::Reg<csg::CsgCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::CsgCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2560usize),
            )
        }
    }

    #[doc = "DAC Interrupt register"]
    #[inline(always)]
    pub const fn dac_intr(
        &self,
    ) -> &'static crate::common::Reg<csg::DacIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::DacIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2816usize),
            )
        }
    }

    #[doc = "DAC Interrupt request set register"]
    #[inline(always)]
    pub const fn dac_intr_set(
        &self,
    ) -> &'static crate::common::Reg<csg::DacIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::DacIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2820usize),
            )
        }
    }

    #[doc = "DAC Interrupt request mask"]
    #[inline(always)]
    pub const fn dac_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<csg::DacIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::DacIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2824usize),
            )
        }
    }

    #[doc = "DAC Interrupt request masked"]
    #[inline(always)]
    pub const fn dac_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<csg::DacIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<csg::DacIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(2828usize),
            )
        }
    }

    #[doc = "CMP Interrupt register"]
    #[inline(always)]
    pub const fn cmp_intr(
        &self,
    ) -> &'static crate::common::Reg<csg::CmpIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::CmpIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2832usize),
            )
        }
    }

    #[doc = "CMP Interrupt request set register"]
    #[inline(always)]
    pub const fn cmp_intr_set(
        &self,
    ) -> &'static crate::common::Reg<csg::CmpIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::CmpIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2836usize),
            )
        }
    }

    #[doc = "CMP Interrupt request mask"]
    #[inline(always)]
    pub const fn cmp_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<csg::CmpIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::CmpIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2840usize),
            )
        }
    }

    #[doc = "CMP Interrupt request masked"]
    #[inline(always)]
    pub const fn cmp_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<csg::CmpIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<csg::CmpIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(2844usize),
            )
        }
    }

    #[doc = "Blanking control for DAC Observability"]
    #[inline(always)]
    pub const fn vdac_out_blank(
        &self,
    ) -> &'static crate::common::Reg<csg::VdacOutBlank_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::VdacOutBlank_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2848usize),
            )
        }
    }

    #[doc = "CSG Sync Enable register"]
    #[inline(always)]
    pub const fn csg_sync(
        &self,
    ) -> &'static crate::common::Reg<csg::CsgSync_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<csg::CsgSync_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2864usize),
            )
        }
    }

    #[doc = "CSG Slice configuration registers"]
    #[inline(always)]
    pub fn slice(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::hppass::csg::_Slice, 5, 0x40> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }

    #[doc = "DAC LUT waveform data"]
    #[inline(always)]
    pub fn lut_cfg(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::hppass::csg::_LutCfg, 2, 0x200> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x400usize))
        }
    }
}

unsafe impl AsPtr for _Csg {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod csg {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CsgCtrl_SPEC;
    impl crate::sealed::RegSpec for CsgCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "CSG control register"]
    pub type CsgCtrl = crate::RegValueT<CsgCtrl_SPEC>;

    impl CsgCtrl {
        #[doc = "Select the DAC output for SAR conversion"]
        #[inline(always)]
        pub fn vdac_out_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            csg_ctrl::VdacOutSel,
            csg_ctrl::VdacOutSel,
            CsgCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                csg_ctrl::VdacOutSel,
                csg_ctrl::VdacOutSel,
                CsgCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn csg_clk_div_byp(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, CsgCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,CsgCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CsgCtrl {
        #[inline(always)]
        fn default() -> CsgCtrl {
            <crate::RegValueT<CsgCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod csg_ctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct VdacOutSel_SPEC;
        pub type VdacOutSel = crate::EnumBitfieldStruct<u8, VdacOutSel_SPEC>;
        impl VdacOutSel {
            #[doc = "Hi-Z (Disabled)"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Connect DAC0 to ADC input"]
            pub const DAC_0: Self = Self::new(1);

            #[doc = "Connect DAC1 to ADC input"]
            pub const DAC_1: Self = Self::new(2);

            #[doc = "Connect DAC2 to ADC input"]
            pub const DAC_2: Self = Self::new(3);

            #[doc = "Connect DAC3 to ADC input"]
            pub const DAC_3: Self = Self::new(4);

            #[doc = "Connect DAC4 to ADC input"]
            pub const DAC_4: Self = Self::new(5);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DacIntr_SPEC;
    impl crate::sealed::RegSpec for DacIntr_SPEC {
        type DataType = u32;
    }

    #[doc = "DAC Interrupt register"]
    pub type DacIntr = crate::RegValueT<DacIntr_SPEC>;

    impl DacIntr {
        #[doc = "This DAC_MODE operation was started with a HW START trigger."]
        #[inline(always)]
        pub fn dac_hw_start(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DacIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,DacIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "When SLOPE or LUT mode is enabled, this interrupt is set when the SLOPE (or LUT waveform) has completed.\nThis interrupt is also set periodically on the last value of a DAC SLOPE in continuous mode"]
        #[inline(always)]
        pub fn dac_slope_done(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, DacIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,DacIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "When BUFFERED or HYSTERETIC mode is enabled, this interrupt is set when there is a DAC UPDATE trigger that transfers the buffered value(s) to active value(s) (see mode operation) and it means that the user may write new values to the buffer registers."]
        #[inline(always)]
        pub fn dac_buf_empty(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, DacIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,DacIntr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DacIntr {
        #[inline(always)]
        fn default() -> DacIntr {
            <crate::RegValueT<DacIntr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DacIntrSet_SPEC;
    impl crate::sealed::RegSpec for DacIntrSet_SPEC {
        type DataType = u32;
    }

    #[doc = "DAC Interrupt request set register"]
    pub type DacIntrSet = crate::RegValueT<DacIntrSet_SPEC>;

    impl DacIntrSet {
        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dac_hw_start(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DacIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,DacIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dac_slope_done(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, DacIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,DacIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dac_buf_empty(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, DacIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,DacIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DacIntrSet {
        #[inline(always)]
        fn default() -> DacIntrSet {
            <crate::RegValueT<DacIntrSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DacIntrMask_SPEC;
    impl crate::sealed::RegSpec for DacIntrMask_SPEC {
        type DataType = u32;
    }

    #[doc = "DAC Interrupt request mask"]
    pub type DacIntrMask = crate::RegValueT<DacIntrMask_SPEC>;

    impl DacIntrMask {
        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dac_hw_start(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DacIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,DacIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dac_slope_done(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, DacIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,DacIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dac_buf_empty(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, DacIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DacIntrMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DacIntrMask {
        #[inline(always)]
        fn default() -> DacIntrMask {
            <crate::RegValueT<DacIntrMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DacIntrMasked_SPEC;
    impl crate::sealed::RegSpec for DacIntrMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "DAC Interrupt request masked"]
    pub type DacIntrMasked = crate::RegValueT<DacIntrMasked_SPEC>;

    impl DacIntrMasked {
        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dac_hw_start(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DacIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DacIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dac_slope_done(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, DacIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DacIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dac_buf_empty(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DacIntrMasked_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DacIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DacIntrMasked {
        #[inline(always)]
        fn default() -> DacIntrMasked {
            <crate::RegValueT<DacIntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CmpIntr_SPEC;
    impl crate::sealed::RegSpec for CmpIntr_SPEC {
        type DataType = u32;
    }

    #[doc = "CMP Interrupt register"]
    pub type CmpIntr = crate::RegValueT<CmpIntr_SPEC>;

    impl CmpIntr {
        #[doc = "This CMP(n) state has generated an interrupt request (see CSG_SLICE.CMP_CTRL.CMP_MODE)"]
        #[inline(always)]
        pub fn cmp(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CmpIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,CmpIntr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CmpIntr {
        #[inline(always)]
        fn default() -> CmpIntr {
            <crate::RegValueT<CmpIntr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CmpIntrSet_SPEC;
    impl crate::sealed::RegSpec for CmpIntrSet_SPEC {
        type DataType = u32;
    }

    #[doc = "CMP Interrupt request set register"]
    pub type CmpIntrSet = crate::RegValueT<CmpIntrSet_SPEC>;

    impl CmpIntrSet {
        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn cmp(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CmpIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,CmpIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CmpIntrSet {
        #[inline(always)]
        fn default() -> CmpIntrSet {
            <crate::RegValueT<CmpIntrSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CmpIntrMask_SPEC;
    impl crate::sealed::RegSpec for CmpIntrMask_SPEC {
        type DataType = u32;
    }

    #[doc = "CMP Interrupt request mask"]
    pub type CmpIntrMask = crate::RegValueT<CmpIntrMask_SPEC>;

    impl CmpIntrMask {
        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn cmp(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CmpIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,CmpIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CmpIntrMask {
        #[inline(always)]
        fn default() -> CmpIntrMask {
            <crate::RegValueT<CmpIntrMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CmpIntrMasked_SPEC;
    impl crate::sealed::RegSpec for CmpIntrMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "CMP Interrupt request masked"]
    pub type CmpIntrMasked = crate::RegValueT<CmpIntrMasked_SPEC>;

    impl CmpIntrMasked {
        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn cmp(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CmpIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                CmpIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CmpIntrMasked {
        #[inline(always)]
        fn default() -> CmpIntrMasked {
            <crate::RegValueT<CmpIntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VdacOutBlank_SPEC;
    impl crate::sealed::RegSpec for VdacOutBlank_SPEC {
        type DataType = u32;
    }

    #[doc = "Blanking control for DAC Observability"]
    pub type VdacOutBlank = crate::RegValueT<VdacOutBlank_SPEC>;

    impl VdacOutBlank {
        #[doc = "This field enables blanking iin CLK_CSG cycles of the Comparator output when one of the DACs in a CSG SLICE is connected as an input for SAR conversion  (See CTRL.VDAC_OUT_SEL)\nDisabled: BLANK_CNT = 0\nEnabled : BLANK_CNT is between 1 and 31\n\nWhen the DAC output is first connected to the SAR sampler input, the DAC may have a short transient (50ns). If the DAC is also an active input to the Comparator, this transient may cause false transitions on the Comparator output.  To mitigate this, the Comparator output is latched for the duration of the BLANK_CNT value.   This 5-bit value is the number of clock cycles to blank (latch) the Comparator output.  This count is in CLK_CSG cycles as programmed in the MXPERI divider.  The recommended value is 50ns blanking.\nExamples are:\nCLK_CSG @40MHz, use 2 cycles\nCLK_CSG @80MHz, use 4 cycles\nCLK_CSG @120MHz, use 8 cycles"]
        #[inline(always)]
        pub fn blank_cnt(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, VdacOutBlank_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0x1f,
                1,
                0,
                u8,
                u8,
                VdacOutBlank_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for VdacOutBlank {
        #[inline(always)]
        fn default() -> VdacOutBlank {
            <crate::RegValueT<VdacOutBlank_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CsgSync_SPEC;
    impl crate::sealed::RegSpec for CsgSync_SPEC {
        type DataType = u32;
    }

    #[doc = "CSG Sync Enable register"]
    pub type CsgSync = crate::RegValueT<CsgSync_SPEC>;

    impl CsgSync {
        #[doc = "Risk Mitigation only.  By default the CSG Hard IP and comparator output is synchronous to CLK_CSG.  When this bit is set to \'1\', the CSG comparator output is double synced."]
        #[inline(always)]
        pub fn sync_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CsgSync_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,CsgSync_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CsgSync {
        #[inline(always)]
        fn default() -> CsgSync {
            <crate::RegValueT<CsgSync_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc = "CSG Slice configuration registers"]
    #[non_exhaustive]
    pub struct _Slice;

    #[doc = "CSG Slice configuration registers"]
    pub type Slice = &'static _Slice;

    unsafe impl ::core::marker::Sync for _Slice {}
    impl _Slice {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Comparator Control Register"]
        #[inline(always)]
        pub const fn cmp_cfg(
            &self,
        ) -> &'static crate::common::Reg<slice::CmpCfg_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::CmpCfg_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "DAC Control Register"]
        #[inline(always)]
        pub const fn dac_cfg(
            &self,
        ) -> &'static crate::common::Reg<slice::DacCfg_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacCfg_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "DAC Parameter Synchronized Update"]
        #[inline(always)]
        pub const fn dac_param_sync(
            &self,
        ) -> &'static crate::common::Reg<slice::DacParamSync_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacParamSync_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "DAC Mode Start"]
        #[inline(always)]
        pub const fn dac_mode_start(
            &self,
        ) -> &'static crate::common::Reg<slice::DacModeStart_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacModeStart_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "DAC Vaue A Buffer"]
        #[inline(always)]
        pub const fn dac_val_a(
            &self,
        ) -> &'static crate::common::Reg<slice::DacValA_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacValA_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "DAC Value B Buffer"]
        #[inline(always)]
        pub const fn dac_val_b(
            &self,
        ) -> &'static crate::common::Reg<slice::DacValB_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacValB_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "DAC Period Buffer"]
        #[inline(always)]
        pub const fn dac_period(
            &self,
        ) -> &'static crate::common::Reg<slice::DacPeriod_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacPeriod_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(24usize),
                )
            }
        }

        #[doc = "DAC FW write"]
        #[inline(always)]
        pub const fn dac_val(
            &self,
        ) -> &'static crate::common::Reg<slice::DacVal_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<slice::DacVal_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(28usize),
                )
            }
        }

        #[doc = "Read of Current DAC Value"]
        #[inline(always)]
        pub const fn dac_status(
            &self,
        ) -> &'static crate::common::Reg<slice::DacStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<slice::DacStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "Read of Comparator Value"]
        #[inline(always)]
        pub const fn cmp_status(
            &self,
        ) -> &'static crate::common::Reg<slice::CmpStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<slice::CmpStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Slice {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod slice {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CmpCfg_SPEC;
        impl crate::sealed::RegSpec for CmpCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "Comparator Control Register"]
        pub type CmpCfg = crate::RegValueT<CmpCfg_SPEC>;

        impl CmpCfg {
            #[doc = "Comparator Positive Input Select (Select negative input from CMP_NEG_SEL)"]
            #[inline(always)]
            pub fn cmp_pos_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1,
                1,
                0,
                cmp_cfg::CmpPosSel,
                cmp_cfg::CmpPosSel,
                CmpCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1,
                    1,
                    0,
                    cmp_cfg::CmpPosSel,
                    cmp_cfg::CmpPosSel,
                    CmpCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Comparator Negative Input Select (Select positive input from CMP_POS_SEL)"]
            #[inline(always)]
            pub fn cmp_neg_sel(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3,
                1,
                0,
                cmp_cfg::CmpNegSel,
                cmp_cfg::CmpNegSel,
                CmpCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3,
                    1,
                    0,
                    cmp_cfg::CmpNegSel,
                    cmp_cfg::CmpNegSel,
                    CmpCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Comparator Blanking Mode.  Select a level input trigger from CMP_BLANK_TR_SEL to gate the comparators output of this slice to 0.  Polarity of active signal is selectable."]
            #[inline(always)]
            pub fn cmp_blank_mode(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                cmp_cfg::CmpBlankMode,
                cmp_cfg::CmpBlankMode,
                CmpCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    cmp_cfg::CmpBlankMode,
                    cmp_cfg::CmpBlankMode,
                    CmpCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Copmarator Blank Trigger Select.  Select one of the available input MCPASS HW/FW LEVEL mode triggers."]
            #[inline(always)]
            pub fn cmp_blank_tr_sel(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                cmp_cfg::CmpBlankTrSel,
                cmp_cfg::CmpBlankTrSel,
                CmpCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    cmp_cfg::CmpBlankTrSel,
                    cmp_cfg::CmpBlankTrSel,
                    CmpCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Comparator signal mode for Interrupt generation and AC status"]
            #[inline(always)]
            pub fn cmp_edge_mode(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3,
                1,
                0,
                cmp_cfg::CmpEdgeMode,
                cmp_cfg::CmpEdgeMode,
                CmpCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3,
                    1,
                    0,
                    cmp_cfg::CmpEdgeMode,
                    cmp_cfg::CmpEdgeMode,
                    CmpCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Comparator Polarity"]
            #[inline(always)]
            pub fn cmp_polarity(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1,
                1,
                0,
                cmp_cfg::CmpPolarity,
                cmp_cfg::CmpPolarity,
                CmpCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1,
                    1,
                    0,
                    cmp_cfg::CmpPolarity,
                    cmp_cfg::CmpPolarity,
                    CmpCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CmpCfg {
            #[inline(always)]
            fn default() -> CmpCfg {
                <crate::RegValueT<CmpCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod cmp_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmpPosSel_SPEC;
            pub type CmpPosSel = crate::EnumBitfieldStruct<u8, CmpPosSel_SPEC>;
            impl CmpPosSel {
                #[doc = "Analog input PA"]
                pub const AIN_PA: Self = Self::new(0);

                #[doc = "Analog input PB"]
                pub const AIN_PB: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmpNegSel_SPEC;
            pub type CmpNegSel = crate::EnumBitfieldStruct<u8, CmpNegSel_SPEC>;
            impl CmpNegSel {
                #[doc = "DAC is negative input"]
                pub const DAC: Self = Self::new(0);

                #[doc = "N/A"]
                pub const RSVD_1: Self = Self::new(1);

                #[doc = "Analog input NA"]
                pub const AIN_NA: Self = Self::new(2);

                #[doc = "Analog input NB"]
                pub const AIN_NB: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmpBlankMode_SPEC;
            pub type CmpBlankMode = crate::EnumBitfieldStruct<u8, CmpBlankMode_SPEC>;
            impl CmpBlankMode {
                #[doc = "Comparator output is not gated"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "Comparator output is gated to 0 by a \'1\' level"]
                pub const GATE_ON_ONE: Self = Self::new(1);

                #[doc = "Comparator output is gated to 0 by a \'0\' level"]
                pub const GATE_ON_ZERO: Self = Self::new(2);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmpBlankTrSel_SPEC;
            pub type CmpBlankTrSel = crate::EnumBitfieldStruct<u8, CmpBlankTrSel_SPEC>;
            impl CmpBlankTrSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const TR_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const TR_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const TR_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const TR_3: Self = Self::new(4);

                #[doc = "N/A"]
                pub const TR_4: Self = Self::new(5);

                #[doc = "N/A"]
                pub const TR_5: Self = Self::new(6);

                #[doc = "N/A"]
                pub const TR_6: Self = Self::new(7);

                #[doc = "N/A"]
                pub const TR_7: Self = Self::new(8);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmpEdgeMode_SPEC;
            pub type CmpEdgeMode = crate::EnumBitfieldStruct<u8, CmpEdgeMode_SPEC>;
            impl CmpEdgeMode {
                #[doc = "Disabled, no interrupts will be asserted"]
                pub const DISABLE: Self = Self::new(0);

                #[doc = "Rising edge"]
                pub const RISING: Self = Self::new(1);

                #[doc = "Falling edge"]
                pub const FALLING: Self = Self::new(2);

                #[doc = "Both rising and falling edges"]
                pub const BOTH: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct CmpPolarity_SPEC;
            pub type CmpPolarity = crate::EnumBitfieldStruct<u8, CmpPolarity_SPEC>;
            impl CmpPolarity {
                #[doc = "Comparator output is not intverted"]
                pub const TRUE: Self = Self::new(0);

                #[doc = "Comparator output is inverted"]
                pub const INV: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacCfg_SPEC;
        impl crate::sealed::RegSpec for DacCfg_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC Control Register"]
        pub type DacCfg = crate::RegValueT<DacCfg_SPEC>;

        impl DacCfg {
            #[doc = "DAC Trigger Start Select.  Select one of the MCPASS HW or FW triggers. Trigger must be PULSE mode (see INFRA). See DAC_MODE_START register to select this as the DAC start trigger."]
            #[inline(always)]
            pub fn dac_tr_start_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                dac_cfg::DacTrStartSel,
                dac_cfg::DacTrStartSel,
                DacCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    dac_cfg::DacTrStartSel,
                    dac_cfg::DacTrStartSel,
                    DacCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "DAC Trigger Update Select.  Select one of the triggers or internal events. See DAC_MODE for detailed operation. If one of the MCPASS HW or FW triggers are selected (see INFRA), then the trigger must be PULSE mode.  In addition, the maximum frequency of the active trigger edge must be less than or equal to CSG CLOCK/2 (every other clock)."]
            #[inline(always)]
            pub fn dac_tr_update_sel(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                dac_cfg::DacTrUpdateSel,
                dac_cfg::DacTrUpdateSel,
                DacCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    dac_cfg::DacTrUpdateSel,
                    dac_cfg::DacTrUpdateSel,
                    DacCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "DAC Operating Mode.  This setting may only be changed when the mode is disabled. See DAC_MODE_START."]
            #[inline(always)]
            pub fn dac_mode(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x7,
                1,
                0,
                dac_cfg::DacMode,
                dac_cfg::DacMode,
                DacCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x7,
                    1,
                    0,
                    dac_cfg::DacMode,
                    dac_cfg::DacMode,
                    DacCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "DAC Continuous Mode (Only valid for Slope and LUT modes)\n0: Slope/LUT operation is One-Shot, last output value is held\n1: Slope/LUT operation is Continuous, operation is restarted when end value is reached"]
            #[inline(always)]
            pub fn dac_cont(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, DacCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,DacCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Skip the first DAC hardware update trigger afer a mode is enabled.  Allows for a minimum of a full trigger period before the first hardware update occurs.\n0: First trigger following DAC_MODE_EN updates the DAC value.\n1: First trigger following DAC_MODE_EN is skipped.  Following trigger updates the DAC value."]
            #[inline(always)]
            pub fn dac_skip_tr_en(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, DacCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,DacCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Cascade Enable.  Synchronize parameter update with previous CSG slice in the case of multi-phase operation.\n0: Disabled.\n1: Enabled. This CSG updates it\'s parameters on a DAC trigger only after the previous numbered CSG has updated it\'s parameters."]
            #[inline(always)]
            pub fn dac_cascade_en(
                self,
            ) -> crate::common::RegisterFieldBool<14, 1, 0, DacCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<14,1,0,DacCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Parameter Sync Enable.\n0: Disabled.  Always update parameters on DAC trigger (as defined by DAC_MODE)\n1: Enabled.   Only update parameters on DAC trigger if DAC_PARAM_SYNC.READY is set."]
            #[inline(always)]
            pub fn dac_param_sync_en(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, DacCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,DacCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Static value of 6 bit DAC step size. Step size is DAC_STEP +1 (default is \'1\') , range is 1 - 64, only valid in SLOPE/LUT modes.\nNOTE: In LUT mode each step jumps to a new LUT value on WORD boundaries.\nSo for example:\nDAC_STEP = 0  (default Step size of 1) advances the LUT address by 4 (LUT WORD boundary)\nDAC_STEP = 1 (Step size of 2) advances the LUT address by 8, etc"]
            #[inline(always)]
            pub fn dac_step(
                self,
            ) -> crate::common::RegisterField<20, 0x3f, 1, 0, u8, u8, DacCfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<20,0x3f,1,0,u8,u8,DacCfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "DAC Deglitch Configuration.  Default is disabled.  If enabled, on any DAC value update,the CMP output is latched in it\'s current state for the number of cycles indicated."]
            #[inline(always)]
            pub fn dac_deglitch(
                self,
            ) -> crate::common::RegisterField<
                28,
                0x7,
                1,
                0,
                dac_cfg::DacDeglitch,
                dac_cfg::DacDeglitch,
                DacCfg_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0x7,
                    1,
                    0,
                    dac_cfg::DacDeglitch,
                    dac_cfg::DacDeglitch,
                    DacCfg_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DacCfg {
            #[inline(always)]
            fn default() -> DacCfg {
                <crate::RegValueT<DacCfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod dac_cfg {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DacTrStartSel_SPEC;
            pub type DacTrStartSel = crate::EnumBitfieldStruct<u8, DacTrStartSel_SPEC>;
            impl DacTrStartSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "HW (or FW) input triggers"]
                pub const TR_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const TR_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const TR_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const TR_3: Self = Self::new(4);

                #[doc = "N/A"]
                pub const TR_4: Self = Self::new(5);

                #[doc = "N/A"]
                pub const TR_5: Self = Self::new(6);

                #[doc = "N/A"]
                pub const TR_6: Self = Self::new(7);

                #[doc = "N/A"]
                pub const TR_7: Self = Self::new(8);

                #[doc = "AC trigger"]
                pub const AC: Self = Self::new(9);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DacTrUpdateSel_SPEC;
            pub type DacTrUpdateSel = crate::EnumBitfieldStruct<u8, DacTrUpdateSel_SPEC>;
            impl DacTrUpdateSel {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "HW (or FW) input triggers"]
                pub const TR_0: Self = Self::new(1);

                #[doc = "N/A"]
                pub const TR_1: Self = Self::new(2);

                #[doc = "N/A"]
                pub const TR_2: Self = Self::new(3);

                #[doc = "N/A"]
                pub const TR_3: Self = Self::new(4);

                #[doc = "N/A"]
                pub const TR_4: Self = Self::new(5);

                #[doc = "N/A"]
                pub const TR_5: Self = Self::new(6);

                #[doc = "N/A"]
                pub const TR_6: Self = Self::new(7);

                #[doc = "N/A"]
                pub const TR_7: Self = Self::new(8);

                #[doc = "AC trigger"]
                pub const AC: Self = Self::new(9);

                #[doc = "Period terminal count. Period divider value is programmed in DAC_PERIOD register"]
                pub const DAC_PERIOD_TC: Self = Self::new(10);

                #[doc = "Use comparator output as Update Trigger: (Used only in Hysteretic Mode )\nWith DAC_VAL_A as high threshold and DAC_VAL_B as low threshold,\nCMP 0 to 1 transition (voltage high) outputs DAC_VAL_B\nCMP 1 to 0 transition (voltage low) outputs DAC_VAL_A"]
                pub const CMP_LEVEL: Self = Self::new(11);

                #[doc = "Use inverted comparator output as Update Trigger (Used only in Hysteretic Mode )\n(e.g. in the case CMP_POLARITY is set)"]
                pub const CMP_LEVEL_INV: Self = Self::new(12);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DacMode_SPEC;
            pub type DacMode = crate::EnumBitfieldStruct<u8, DacMode_SPEC>;
            impl DacMode {
                #[doc = "Single Value Buffered Mode\n\nTransfer data from DAC_VAL_A to DAC_VAL and assert DAC_BUF_EMPTY interrupt.\n\nThe first transfer occurs when the mode is started (see DAC_MODE_START).\nSubsequent transfers occur on the DAC_TR_UPDATE trigger.\n\nThis mode will stay in effect until the mode is stopped."]
                pub const BUFFERED: Self = Self::new(0);

                #[doc = "Two Value Hysteretic Buffered Mode\n\nToggle DAC_VAL between a high threshold (DAC_VAL_A)  and a low threshold (DAC_VAL_B) on DAC_TR_UPDATE trigger level..\n\nThe first transfer occurs from DAC_VAL_A (high threshold) to DAC_VAL when the mode is started (see DAC_MODE_START).\n\nWhen the trigger transitions from 0 to 1 (e.g. rising voltage), DAC_VAL_B is output (low threshold)\nWhen the trigger transitions from 1 to 0 (e.g. falling voltage), DAC_VAL_A is output (high threshold)\n\nOn the DAC_VAL_B update a DAC_BUF_EMPTY interrupt and both the A and B values are buffered and may be updated. (See DAC_PARAM_SYNC_EN to enable synchronized parameter updates.)\n\nThis mode will stay in effect until the mode is stopped.\n\nNOTE: The comparator may be used in this mode as an UPDATE trigger - which may also be inverted to provide flexibility."]
                pub const HYSTERETIC: Self = Self::new(1);

                #[doc = "Rising Slope Mode\n\nDAC_VAL_A is the start value, DAC_VAL_B is the end value.  Configure DAC_STEP if needed and DAC_PERIOD if selected as the DAC_TR_UPDATE trigger.  It is assumed that DAC_VAL_A < DAC_VAL_B for Rising Slope Mode.\n\nDAC_VAL_A (start value) is transferred to DAC_VAL when the mode is started (see DAC_MODE_START) and a DAC_SLOPE_START interrupt is generated.\n\nOn the UPDATE trigger, DAC_VAL is incremented by DAC_STEP\n\nThis continues until DAC_VAL >= DAC_VAL_B, at which point the operation completes and a DAC_SLOPE_DONE interrupt is generated.\n\nIf DAC_OONT is \'0\', operation is stopped on slope done and DAC_MODE_EN is reset to \'0\'\nIf DAC_CONT is \'1\' then the slope operation will continuously repeat.\nIn continuous mode, buffered parameters will be updated at the start of the ramp (see DAC_PARAM_SYNC_EN)"]
                pub const SLOPE_RISING: Self = Self::new(2);

                #[doc = "Falling Slope Mode\n\nSame operation as Rising Slope Mode, but DAC_VAL is decremented.  It is assumed that DAC_VAL_A is greater than DAC_VAL_B for Falling Slope Mode.\n\nFor other details - see Rising Slope Mode description"]
                pub const SLOPE_FALLING: Self = Self::new(3);

                #[doc = "Triangular Slope Mode\n\nThis mode combines Rising and Falling Slope Modes.  It first generates a Rising Slope, then when DAC_VAL >= DAC_VAL_B, a Falling Slope is generated.  Then when DAC_VAL <= DAC_VAL_A the operation is completed.\n\nFor other details - see Rising Slope Mode description"]
                pub const SLOPE_TRIANGULAR: Self = Self::new(4);

                #[doc = "LUT Forward Mode\n\nLUT waveform is output with incrementing addresses.  DAC_VAL_A is start address and DAC_VAL_B is end address. DAC_STEP is the address step size.  It is assumed that DAC_VAL_A < DAC_VAL_B.\nNOTE: For LUT mode, the maximum update rate is limited to CLK_CSG/2 (i.e. Need at least 1 cycle gap between triggers)\nFor other details see Slope Rising Mode description"]
                pub const LUT_FORWARD: Self = Self::new(5);

                #[doc = "LUT Reverse Mode\n\nLUT waveform is output with decrementing addresses.  DAC_VAL_A is start address and DAC_VAL_B is end address. DAC_STEP is the address step size. It is assumed that DAC_VAL_A > DAC_VAL_B.\nNOTE: For LUT mode, the maximum update rate is limited to CLK_CSG/2 (i.e. Need at least 1 cycle gap between triggers)\nFor other details see Slope Rising Mode description"]
                pub const LUT_REVERSE: Self = Self::new(6);

                #[doc = "LUT Forward Reverse Mode\n\nLUT waveform is output first with incrementing address, then when the address is >= DAC_VAL_B, a decrementint address is generated.  When the address <= DAC_VAL_A, the operation is completed.\nNOTE: For LUT mode, the maximum update rate is limited to CLK_CSG/2 (i.e. Need at least 1 cycle gap between triggers)\nFor other details see Slope Rising Mode description"]
                pub const LUT_FWD_REV: Self = Self::new(7);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct DacDeglitch_SPEC;
            pub type DacDeglitch = crate::EnumBitfieldStruct<u8, DacDeglitch_SPEC>;
            impl DacDeglitch {
                #[doc = "N/A"]
                pub const DISABLED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const ONE_CYCLE: Self = Self::new(1);

                #[doc = "N/A"]
                pub const TWO_CYCLES: Self = Self::new(2);

                #[doc = "N/A"]
                pub const THREE_CYCLES: Self = Self::new(3);

                #[doc = "N/A"]
                pub const FOUR_CYCLES: Self = Self::new(4);

                #[doc = "N/A"]
                pub const FIVE_CYCLES: Self = Self::new(5);

                #[doc = "N/A"]
                pub const SIX_CYCLES: Self = Self::new(6);

                #[doc = "N/A"]
                pub const SEVEN_CYCLES: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacParamSync_SPEC;
        impl crate::sealed::RegSpec for DacParamSync_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC Parameter Synchronized Update"]
        pub type DacParamSync = crate::RegValueT<DacParamSync_SPEC>;

        impl DacParamSync {
            #[doc = "Use this bit to synchronize the update of multiple DAC parameters.\n\nIf DAC_PARAM_SYNC_EN bit is \'1\', then set this bit after writes to all parameter registers (VAL_A, VAL_B, DAC_PERIOD, DAC_STEP) are complete to synchronize parameter update on a subsequent DAC trigger This allows for writes to multiple registers to be written before new parameters are updated to avoid partial updates.\n\nThis bit is cleared by HW on the parameter update event.\n\nif DAC_PARAM_SYNC_EN is \'0\', this bit is ignored and parameters are updated on the following UPDATE trigger.\n\nNOTE: This bit can be used in conjunction with DAC_CASCADE_EN to synchronize the parameter update of multiple CSG slices."]
            #[inline(always)]
            pub fn ready(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DacParamSync_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DacParamSync_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DacParamSync {
            #[inline(always)]
            fn default() -> DacParamSync {
                <crate::RegValueT<DacParamSync_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacModeStart_SPEC;
        impl crate::sealed::RegSpec for DacModeStart_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC Mode Start"]
        pub type DacModeStart = crate::RegValueT<DacModeStart_SPEC>;

        impl DacModeStart {
            #[doc = "Read only bit to indicate that a DAC MODE has been enabled and is currently in progress.\nIf FW_START is used to start the mode, then the FW_START bit is equivalent to this bit and low when the mode is completed or stopped.\nIf HW_START is used to start the mode, then this status bit goes high on the DAC_START_TR event, and low when the mode is completed or stopped.\n\nNOTE: This read only bit refects the state of the DAC controller which is reset in DeepSleep and therefore this bit is not a retention bit."]
            #[inline(always)]
            pub fn busy(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DacModeStart_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,DacModeStart_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "1: Wait for subsequent DAC_START_TR  to start the selected mode.\n0: Stops the selected mode.  When this bit is cleared, the current DAC_VAL will not change unless it is over-written directly - or a new DAC mode is started.\nThis field is automatically reset to \'0\' on DAC_SLOPE_DONE event (unless DAC_CONT is set for continous mode)."]
            #[inline(always)]
            pub fn hw_start(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, DacModeStart_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,DacModeStart_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "1: Starts the selected mode on this FW write.\n0: Stops the selected mode.  When this bit is cleared, the current DAC_VAL will not change unless it is over-written directly - or a new DAC mode is started.\nThis field is automatically reset to \'0\' on DAC_SLOPE_DONE event (unless DAC_CONT is set for continous mode)."]
            #[inline(always)]
            pub fn fw_start(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, DacModeStart_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,DacModeStart_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DacModeStart {
            #[inline(always)]
            fn default() -> DacModeStart {
                <crate::RegValueT<DacModeStart_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacValA_SPEC;
        impl crate::sealed::RegSpec for DacValA_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC Vaue A Buffer"]
        pub type DacValA = crate::RegValueT<DacValA_SPEC>;

        impl DacValA {
            #[doc = "DAC A Value, usage is mode dependent (see DAC_MODE)\n\nNOTE: In LUT modes this is the Start Address of the LUT waveform in byte address format (e.g. 0, 4, 8, ... 1F8, 1FC)"]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DacValA_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    DacValA_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DacValA {
            #[inline(always)]
            fn default() -> DacValA {
                <crate::RegValueT<DacValA_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacValB_SPEC;
        impl crate::sealed::RegSpec for DacValB_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC Value B Buffer"]
        pub type DacValB = crate::RegValueT<DacValB_SPEC>;

        impl DacValB {
            #[doc = "DAC B Value, usage is mode dependent (see DAC_MODE)\n\nNOTE: In LUT modes this is the End Address of the LUT waveform in byte address format (e.g. 0, 4, 8, ... 1F8, 1FC)"]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DacValB_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    DacValB_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DacValB {
            #[inline(always)]
            fn default() -> DacValB {
                <crate::RegValueT<DacValB_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacPeriod_SPEC;
        impl crate::sealed::RegSpec for DacPeriod_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC Period Buffer"]
        pub type DacPeriod = crate::RegValueT<DacPeriod_SPEC>;

        impl DacPeriod {
            #[doc = "5-bit Fractional Divide Value. Allows for fractional count in the range \\[0, 31/32\\]"]
            #[inline(always)]
            pub fn period_frac(
                self,
            ) -> crate::common::RegisterField<
                3,
                0x1f,
                1,
                0,
                u8,
                u8,
                DacPeriod_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    3,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    DacPeriod_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "12-bit Integer Divide Value.\nInteger count  by (1+PERIOD_INT). Allows for integer counts in the range \\[1, 4096\\]."]
            #[inline(always)]
            pub fn period_int(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xfff,
                1,
                0,
                u16,
                u16,
                DacPeriod_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    DacPeriod_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DacPeriod {
            #[inline(always)]
            fn default() -> DacPeriod {
                <crate::RegValueT<DacPeriod_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacVal_SPEC;
        impl crate::sealed::RegSpec for DacVal_SPEC {
            type DataType = u32;
        }

        #[doc = "DAC FW write"]
        pub type DacVal = crate::RegValueT<DacVal_SPEC>;

        impl DacVal {
            #[doc = "Direct drive to DAC Hard IP for output.\nWhen DAC_MODE_EN is \'0\', the value in this register is output.  A write to this register also STOPs the current DAC_MODE operation, and subsequent DAC triggers are ignored."]
            #[inline(always)]
            pub fn value(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DacVal_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    DacVal_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DacVal {
            #[inline(always)]
            fn default() -> DacVal {
                <crate::RegValueT<DacVal_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DacStatus_SPEC;
        impl crate::sealed::RegSpec for DacStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Read of Current DAC Value"]
        pub type DacStatus = crate::RegValueT<DacStatus_SPEC>;

        impl DacStatus {
            #[doc = "Read Only value of current digital DAC output"]
            #[inline(always)]
            pub fn dac_val(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                DacStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    DacStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for DacStatus {
            #[inline(always)]
            fn default() -> DacStatus {
                <crate::RegValueT<DacStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CmpStatus_SPEC;
        impl crate::sealed::RegSpec for CmpStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Read of Comparator Value"]
        pub type CmpStatus = crate::RegValueT<CmpStatus_SPEC>;

        impl CmpStatus {
            #[doc = "Read Only value of comparator output"]
            #[inline(always)]
            pub fn cmp_val(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, CmpStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,CmpStatus_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for CmpStatus {
            #[inline(always)]
            fn default() -> CmpStatus {
                <crate::RegValueT<CmpStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "DAC LUT waveform data"]
    #[non_exhaustive]
    pub struct _LutCfg;

    #[doc = "DAC LUT waveform data"]
    pub type LutCfg = &'static _LutCfg;

    unsafe impl ::core::marker::Sync for _LutCfg {}
    impl _LutCfg {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "LUT Waveform Data"]
        #[inline(always)]
        pub const fn lut_data(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<lut_cfg::LutData_SPEC, crate::common::RW>,
            128,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
            }
        }
    }

    unsafe impl AsPtr for _LutCfg {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod lut_cfg {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct LutData_SPEC;
        impl crate::sealed::RegSpec for LutData_SPEC {
            type DataType = u32;
        }

        #[doc = "LUT Waveform Data"]
        pub type LutData = crate::RegValueT<LutData_SPEC>;

        impl LutData {
            #[doc = "DAC waveform"]
            #[inline(always)]
            pub fn data(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                LutData_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3ff,
                    1,
                    0,
                    u16,
                    u16,
                    LutData_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for LutData {
            #[inline(always)]
            fn default() -> LutData {
                <crate::RegValueT<LutData_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "Autonomnous Controller"]
#[non_exhaustive]
pub struct _Actrlr;

#[doc = "Autonomnous Controller"]
pub type Actrlr = &'static _Actrlr;

unsafe impl ::core::marker::Sync for _Actrlr {}
impl _Actrlr {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Control register"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<actrlr::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<actrlr::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Run Command register"]
    #[inline(always)]
    pub const fn cmd_run(
        &self,
    ) -> &'static crate::common::Reg<actrlr::CmdRun_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<actrlr::CmdRun_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "State Override register"]
    #[inline(always)]
    pub const fn cmd_state(
        &self,
    ) -> &'static crate::common::Reg<actrlr::CmdState_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<actrlr::CmdState_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Block Ready status register"]
    #[inline(always)]
    pub const fn block_status(
        &self,
    ) -> &'static crate::common::Reg<actrlr::BlockStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<actrlr::BlockStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "AC Status register"]
    #[inline(always)]
    pub const fn status(
        &self,
    ) -> &'static crate::common::Reg<actrlr::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<actrlr::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "AC Config register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<actrlr::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<actrlr::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Loop/Interval counter status register"]
    #[inline(always)]
    pub const fn cntr_status(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<actrlr::CntrStatus_SPEC, crate::common::R>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x100usize))
        }
    }

    #[doc = "Timer Table Structure"]
    #[inline(always)]
    pub fn ttcfg(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::hppass::actrlr::_Ttcfg, 16, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }
}

unsafe impl AsPtr for _Actrlr {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod actrlr {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Control register"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "0: MCPASS IP disabled - All mision logic and status is reset, all analog controls are disabled, all clocking is disabled (only available function is AHB access).\nNOTE: The SARADC trim is also reset and therefore the SAR needs to be re-calibrated, or previously saved trim values re-written if the IP is disabled.\nThe only functioing system is the AHB register access when the IP is disabled.\n\n1: MCPASS IP enabled. Clocks ungated, Reset negated"]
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
    pub struct CmdRun_SPEC;
    impl crate::sealed::RegSpec for CmdRun_SPEC {
        type DataType = u32;
    }

    #[doc = "Run Command register"]
    pub type CmdRun = crate::RegValueT<CmdRun_SPEC>;

    impl CmdRun {
        #[doc = "When firmware writes a \'1\' here it will trigger the Autonomous Controller to run, hardware clears this bit when the Autonomous Controller acknowledges the run command.  This command has no action if the Autonomous Controller is already running.\nWhen the AC is stopped, the AC may be set back into running state by setting the CMD STATE to the address ofone ore more instructions and by setting this RUN bit to \'1\'"]
        #[inline(always)]
        pub fn run(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CmdRun_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,CmdRun_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CmdRun {
        #[inline(always)]
        fn default() -> CmdRun {
            <crate::RegValueT<CmdRun_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CmdState_SPEC;
    impl crate::sealed::RegSpec for CmdState_SPEC {
        type DataType = u32;
    }

    #[doc = "State Override register"]
    pub type CmdState = crate::RegValueT<CmdState_SPEC>;

    impl CmdState {
        #[doc = "Autonomous Controller CMD_STATE register.  This register indicates which instruction the AC will start execution from when it receives a RUN command.  Software can overrwrite this field only when STATUS.STATUS=STOPPED to set the AC to execute from a specific STATE when triggered by the RUN command.\n\nWhen first enabled, this register is reset to 0, so by default the AC starts executing at state 0."]
        #[inline(always)]
        pub fn state(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, CmdState_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,CmdState_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CmdState {
        #[inline(always)]
        fn default() -> CmdState {
            <crate::RegValueT<CmdState_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlockStatus_SPEC;
    impl crate::sealed::RegSpec for BlockStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Block Ready status register"]
    pub type BlockStatus = crate::RegValueT<BlockStatus_SPEC>;

    impl BlockStatus {
        #[doc = "This bit reflects the AC BLOCK_READY condition, which can be polled by SW to determine if all the enabled blocks have settled and are ready for use"]
        #[inline(always)]
        pub fn ready(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, BlockStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,BlockStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for BlockStatus {
        #[inline(always)]
        fn default() -> BlockStatus {
            <crate::RegValueT<BlockStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Status register"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "This register indicates where in memory the AC is currently executing instructions."]
        #[inline(always)]
        pub fn cur_state(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This field indicates if the Autonomous Controller is busy"]
        #[inline(always)]
        pub fn status(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            status::Status,
            status::Status,
            Status_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                status::Status,
                status::Status,
                Status_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod status {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Status_SPEC;
        pub type Status = crate::EnumBitfieldStruct<u8, Status_SPEC>;
        impl Status {
            #[doc = "Autonomous Controller is stopped"]
            pub const STOPPED: Self = Self::new(0);

            #[doc = "Autonomous Controller is running"]
            pub const RUNNING: Self = Self::new(1);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfg_SPEC;
    impl crate::sealed::RegSpec for Cfg_SPEC {
        type DataType = u32;
    }

    #[doc = "AC Config register"]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "DOUT_EN controls the GPIO output drive mode though the HSIOM\nThis register enables the DOUT feature, where up to 5 GPIOs can be controlled programatically with the AC (ACTRLR.TIMER_TABLE.TT_CFG0.DOUT).\nTo use this feature:\n1) The HSIOM (High Speed I/O Mux) device configuration must be set to select one or more DOUT/DOUT_EN bits to drive the associated GPIOs.\n2) The associated bit(s) in this register must be set to enable the GPIO for output drive mode.\n0 :DOUT\\[n\\] GPIO output disabled\n1: DOUT\\[n\\] GPIO output enabled"]
        #[inline(always)]
        pub fn dout_en(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cfg {
        #[inline(always)]
        fn default() -> Cfg {
            <crate::RegValueT<Cfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CntrStatus_SPEC;
    impl crate::sealed::RegSpec for CntrStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Loop/Interval counter status register"]
    pub type CntrStatus = crate::RegValueT<CntrStatus_SPEC>;

    impl CntrStatus {
        #[doc = "This field indicates which Timer Table State the counter is assigned.  Valid numbers are 0-15"]
        #[inline(always)]
        pub fn cur_state(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, CntrStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,CntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This field indicates the count value for the given counter."]
        #[inline(always)]
        pub fn cur_cnt(
            self,
        ) -> crate::common::RegisterField<8, 0xfff, 1, 0, u16, u16, CntrStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                8,
                0xfff,
                1,
                0,
                u16,
                u16,
                CntrStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "This field indicates if the counter is busy"]
        #[inline(always)]
        pub fn busy(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, CntrStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,CntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CntrStatus {
        #[inline(always)]
        fn default() -> CntrStatus {
            <crate::RegValueT<CntrStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc = "Timer Table Structure"]
    #[non_exhaustive]
    pub struct _Ttcfg;

    #[doc = "Timer Table Structure"]
    pub type Ttcfg = &'static _Ttcfg;

    unsafe impl ::core::marker::Sync for _Ttcfg {}
    impl _Ttcfg {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "AC Configuration 0"]
        #[inline(always)]
        pub const fn tt_cfg0(
            &self,
        ) -> &'static crate::common::Reg<ttcfg::TtCfg0_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<ttcfg::TtCfg0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "AC Configuration 1"]
        #[inline(always)]
        pub const fn tt_cfg1(
            &self,
        ) -> &'static crate::common::Reg<ttcfg::TtCfg1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<ttcfg::TtCfg1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "AC Configuration 2"]
        #[inline(always)]
        pub const fn tt_cfg2(
            &self,
        ) -> &'static crate::common::Reg<ttcfg::TtCfg2_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<ttcfg::TtCfg2_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "AC Configuration 3"]
        #[inline(always)]
        pub const fn tt_cfg3(
            &self,
        ) -> &'static crate::common::Reg<ttcfg::TtCfg3_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<ttcfg::TtCfg3_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Ttcfg {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod ttcfg {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TtCfg0_SPEC;
        impl crate::sealed::RegSpec for TtCfg0_SPEC {
            type DataType = u32;
        }

        #[doc = "AC Configuration 0"]
        pub type TtCfg0 = crate::RegValueT<TtCfg0_SPEC>;

        impl TtCfg0 {
            #[doc = "SAR Unlock\n0: Lock: SAR fields: EN does NOT get updated\n1: Unlock: SAR fields: EN does get updated\n\nThese fields are used to prevent unintentional mode transitions.  For example, when you wish to enable the SAR, you set this SAR_UNLOCK bit to \'1\' in that state.  As other states will have a \'0\' for this field, and therefore the SAR_EN will not be inadvertantly be set to \'0\' in other states.  If you want to disable the SAR, set this SAR_UNLOCK bit to \'1\' again and the SAR_EN to \'0\' for the disable to take effect."]
            #[inline(always)]
            pub fn sar_unlock(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, TtCfg0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "CSG Unlock\n0: Lock: CSG fields: EN does NOT get updated\n1: Unlock: CSG fields: EN does get updated"]
            #[inline(always)]
            pub fn csg_unlock(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TtCfg0_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "DOUT Unlock\n0: Lock: DOUT does NOT get updated\n1: Unlock: DOUT does get updated"]
            #[inline(always)]
            pub fn dout_unlock(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, TtCfg0_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "MCPASS data out generation\nWhen this function is enabled (see ACTRLR.CFG.DOUT_EN), any enabled bits in this field will be driven through HSIOM to the associated GPIO pads for output.  This allows the AC to digital control to an off chip  resource (e.g. enable a sensor) as part of AC programming."]
            #[inline(always)]
            pub fn dout(
                self,
            ) -> crate::common::RegisterField<20, 0x1f, 1, 0, u8, u8, TtCfg0_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<20,0x1f,1,0,u8,u8,TtCfg0_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for TtCfg0 {
            #[inline(always)]
            fn default() -> TtCfg0 {
                <crate::RegValueT<TtCfg0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TtCfg1_SPEC;
        impl crate::sealed::RegSpec for TtCfg1_SPEC {
            type DataType = u32;
        }

        #[doc = "AC Configuration 1"]
        pub type TtCfg1 = crate::RegValueT<TtCfg1_SPEC>;

        impl TtCfg1 {
            #[doc = "Absolute address of the branch if taken (0-15 possible)"]
            #[inline(always)]
            pub fn br_addr(
                self,
            ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, TtCfg1_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xf,1,0,u8,u8,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn nc_7_4(
                self,
            ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, TtCfg1_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0xf,1,0,u8,u8,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Autonomous Controller Condition"]
            #[inline(always)]
            pub fn cond(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x3f,
                1,
                0,
                tt_cfg1::Cond,
                tt_cfg1::Cond,
                TtCfg1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x3f,
                    1,
                    0,
                    tt_cfg1::Cond,
                    tt_cfg1::Cond,
                    TtCfg1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn nc_15_14(
                self,
            ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, TtCfg1_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<14,0x3,1,0,u8,u8,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Autonomous Controller Action"]
            #[inline(always)]
            pub fn action(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x7,
                1,
                0,
                tt_cfg1::Action,
                tt_cfg1::Action,
                TtCfg1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x7,
                    1,
                    0,
                    tt_cfg1::Action,
                    tt_cfg1::Action,
                    TtCfg1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "AC Interrupt Set.  This will generate a CPU interrupt or Hardware Trigger output if configured.  If ACTION=WAIT_FOR, the interrupt is generated after the COND occurs.\nThe AC Interrupt may be configured in MCPASS_MMIO.MCPASS_INTR.\nThe AC Hardware trigger may be configured in MCPASS_MMIO.TR_PULSE_OUT"]
            #[inline(always)]
            pub fn intr_set(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, TtCfg1_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,TtCfg1_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field is used to set the timer/counter values for either interval and loop counts.  The actual count is CNT value + 1.  Therefore, the range is 1 to 4096.  The value of 1 is degenerate."]
            #[inline(always)]
            pub fn cnt(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xfff,
                1,
                0,
                u16,
                u16,
                TtCfg1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xfff,
                    1,
                    0,
                    u16,
                    u16,
                    TtCfg1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TtCfg1 {
            #[inline(always)]
            fn default() -> TtCfg1 {
                <crate::RegValueT<TtCfg1_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod tt_cfg1 {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Cond_SPEC;
            pub type Cond = crate::EnumBitfieldStruct<u8, Cond_SPEC>;
            impl Cond {
                #[doc = "Hardcoded FALSE value"]
                pub const FALSE: Self = Self::new(0);

                #[doc = "Hardcoded TRUE value"]
                pub const TRUE: Self = Self::new(1);

                #[doc = "Enabled block(s) are ready for use."]
                pub const BLOCK_READY: Self = Self::new(2);

                #[doc = "if the ACTION is WAIT_FOR - this is an interval timer.\nIf the ACTION is BRANCH IF - this is a loop counter."]
                pub const CNT_DONE: Self = Self::new(3);

                #[doc = "SAR Sequencer Entry Done"]
                pub const SAR_ENTRY_0_DONE: Self = Self::new(4);

                #[doc = "N/A"]
                pub const SAR_ENTRY_1_DONE: Self = Self::new(5);

                #[doc = "N/A"]
                pub const SAR_ENTRY_2_DONE: Self = Self::new(6);

                #[doc = "N/A"]
                pub const SAR_ENTRY_3_DONE: Self = Self::new(7);

                #[doc = "N/A"]
                pub const SAR_ENTRY_4_DONE: Self = Self::new(8);

                #[doc = "N/A"]
                pub const SAR_ENTRY_5_DONE: Self = Self::new(9);

                #[doc = "N/A"]
                pub const SAR_ENTRY_6_DONE: Self = Self::new(10);

                #[doc = "N/A"]
                pub const SAR_ENTRY_7_DONE: Self = Self::new(11);

                #[doc = "SAR Range Detected"]
                pub const SAR_RANGE_0: Self = Self::new(12);

                #[doc = "N/A"]
                pub const SAR_RANGE_1: Self = Self::new(13);

                #[doc = "N/A"]
                pub const SAR_RANGE_2: Self = Self::new(14);

                #[doc = "N/A"]
                pub const SAR_RANGE_3: Self = Self::new(15);

                #[doc = "N/A"]
                pub const SAR_RANGE_4: Self = Self::new(16);

                #[doc = "N/A"]
                pub const SAR_RANGE_5: Self = Self::new(17);

                #[doc = "N/A"]
                pub const SAR_RANGE_6: Self = Self::new(18);

                #[doc = "N/A"]
                pub const SAR_RANGE_7: Self = Self::new(19);

                #[doc = "SAR Busy"]
                pub const SAR_BUSY: Self = Self::new(20);

                #[doc = "SAR FIR0 Done. All FIR outputs, that is, not gated by FIR_CFG/TAP_WAIT_INIT"]
                pub const SAR_FIR_0_DONE: Self = Self::new(21);

                #[doc = "SAR FIR1 Done. All FIR outputs, that is, not gated by FIR_CFG/TAP_WAIT_INIT"]
                pub const SAR_FIR_1_DONE: Self = Self::new(22);

                #[doc = "SAR Hi priority Queue is empty"]
                pub const SAR_QUEUE_HI_EMPTY: Self = Self::new(23);

                #[doc = "SAR Lo priority Queue is empty"]
                pub const SAR_QUEUE_LO_EMPTY: Self = Self::new(24);

                #[doc = "Both Queues are empty"]
                pub const SAR_QUEUES_EMPTY: Self = Self::new(25);

                #[doc = "N/A"]
                pub const RSVD_26: Self = Self::new(26);

                #[doc = "N/A"]
                pub const RSVD_27: Self = Self::new(27);

                #[doc = "N/A"]
                pub const RSVD_28: Self = Self::new(28);

                #[doc = "N/A"]
                pub const RSVD_29: Self = Self::new(29);

                #[doc = "N/A"]
                pub const RSVD_30: Self = Self::new(30);

                #[doc = "N/A"]
                pub const RSVD_31: Self = Self::new(31);

                #[doc = "HW/FW Trigger from INFRA"]
                pub const HW_TR_0_IN: Self = Self::new(32);

                #[doc = "N/A"]
                pub const HW_TR_1_IN: Self = Self::new(33);

                #[doc = "N/A"]
                pub const HW_TR_2_IN: Self = Self::new(34);

                #[doc = "N/A"]
                pub const HW_TR_3_IN: Self = Self::new(35);

                #[doc = "N/A"]
                pub const HW_TR_4_IN: Self = Self::new(36);

                #[doc = "N/A"]
                pub const HW_TR_5_IN: Self = Self::new(37);

                #[doc = "N/A"]
                pub const HW_TR_6_IN: Self = Self::new(38);

                #[doc = "N/A"]
                pub const HW_TR_7_IN: Self = Self::new(39);

                #[doc = "N/A"]
                pub const RSVD_40: Self = Self::new(40);

                #[doc = "N/A"]
                pub const RSVD_41: Self = Self::new(41);

                #[doc = "FIFO Level"]
                pub const FIFO_LEVEL_0: Self = Self::new(42);

                #[doc = "N/A"]
                pub const FIFO_LEVEL_1: Self = Self::new(43);

                #[doc = "N/A"]
                pub const FIFO_LEVEL_2: Self = Self::new(44);

                #[doc = "N/A"]
                pub const FIFO_LEVEL_3: Self = Self::new(45);

                #[doc = "N/A"]
                pub const RSVD_46: Self = Self::new(46);

                #[doc = "N/A"]
                pub const RSVD_47: Self = Self::new(47);

                #[doc = "CSG Slope/LUT waveform Done"]
                pub const CSG_0_SLOPE_DONE: Self = Self::new(48);

                #[doc = "N/A"]
                pub const CSG_1_SLOPE_DONE: Self = Self::new(49);

                #[doc = "N/A"]
                pub const CSG_2_SLOPE_DONE: Self = Self::new(50);

                #[doc = "N/A"]
                pub const CSG_3_SLOPE_DONE: Self = Self::new(51);

                #[doc = "N/A"]
                pub const CSG_4_SLOPE_DONE: Self = Self::new(52);

                #[doc = "N/A"]
                pub const CSG_5_SLOPE_DONE: Self = Self::new(53);

                #[doc = "N/A"]
                pub const CSG_6_SLOPE_DONE: Self = Self::new(54);

                #[doc = "N/A"]
                pub const CSG_7_SLOPE_DONE: Self = Self::new(55);

                #[doc = "CSG Comparator Trip. Condition is set by CSG.CSG_SLICE.CMP_CFG.CMP_EDGE_MODE"]
                pub const CSG_0_CMP_TR: Self = Self::new(56);

                #[doc = "N/A"]
                pub const CSG_1_CMP_TR: Self = Self::new(57);

                #[doc = "N/A"]
                pub const CSG_2_CMP_TR: Self = Self::new(58);

                #[doc = "N/A"]
                pub const CSG_3_CMP_TR: Self = Self::new(59);

                #[doc = "N/A"]
                pub const CSG_4_CMP_TR: Self = Self::new(60);

                #[doc = "N/A"]
                pub const CSG_5_CMP_TR: Self = Self::new(61);

                #[doc = "N/A"]
                pub const CSG_6_CMP_TR: Self = Self::new(62);

                #[doc = "N/A"]
                pub const CSG_7_CMP_TR: Self = Self::new(63);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Action_SPEC;
            pub type Action = crate::EnumBitfieldStruct<u8, Action_SPEC>;
            impl Action {
                #[doc = "Stop the autonomous controller"]
                pub const STOP: Self = Self::new(0);

                #[doc = "Execute the current state and proceed to the next state"]
                pub const NEXT: Self = Self::new(1);

                #[doc = "Wait for the associated COND to occur before moving to the next state\n\nIf COND=FALSE, stay in the present state indefinitely.  If COND=TRUE, move to the next state."]
                pub const WAIT_FOR: Self = Self::new(2);

                #[doc = "Check if COND has occurred, If it has, take the indicated branch (BR ADDR), if not, proceed to the next state.\n\nIf COND=FALSE, proceed to the next state.  If COND=TRUE, take the indicated branch (BR_ADDR)."]
                pub const BRANCH_IF_TRUE: Self = Self::new(3);

                #[doc = "Check if COND has occurred, If it has proceed to the next state, if not, take the indicated branch (BR ADDR)\n\nIf COND=FALSE,  take the indicated branch (BR_ADDR).  If COND=TRUE, proceed to the next state."]
                pub const BRANCH_IF_FALSE: Self = Self::new(4);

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
        pub struct TtCfg2_SPEC;
        impl crate::sealed::RegSpec for TtCfg2_SPEC {
            type DataType = u32;
        }

        #[doc = "AC Configuration 2"]
        pub type TtCfg2 = crate::RegValueT<TtCfg2_SPEC>;

        impl TtCfg2 {
            #[doc = "CSG Slice Enables.  The CSG UNLOCK bits must be set in the same state as these bits (see TT_CFG0) to enable or disable. These bits are normally used in conjunction with ACTION=WAIT_FOR and COND=BLOCK_READY"]
            #[inline(always)]
            pub fn csg_en(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TtCfg2_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "CSG Slice Triggers.  After the block is ready for use - these bits may be used for CSG DAC START and UPDATE triggers.  The type of trigger is programmed in the CSG_SLICE register block.\n If ACTION=WAIT_FOR, the trigger always occurs in the fir cycle of that state"]
            #[inline(always)]
            pub fn csg_dac_tr(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TtCfg2_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0xff,1,0,u8,u8,TtCfg2_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn nc_31_16(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                TtCfg2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    TtCfg2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TtCfg2 {
            #[inline(always)]
            fn default() -> TtCfg2 {
                <crate::RegValueT<TtCfg2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TtCfg3_SPEC;
        impl crate::sealed::RegSpec for TtCfg3_SPEC {
            type DataType = u32;
        }

        #[doc = "AC Configuration 3"]
        pub type TtCfg3 = crate::RegValueT<TtCfg3_SPEC>;

        impl TtCfg3 {
            #[doc = "SAR Table Entry Triggers.  After the block is ready for use - these bits may be used to trigger one ore more SAR Entries.  If ACTION=WAIT_FOR, the trigger always occurs in the fir cycle of that state"]
            #[inline(always)]
            pub fn sar_tr(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SARADC Enable   The SAR UNLOCK bit must be set in the same state as this bit (see TT_CFG0) to enable or disable. This bit is normally used in conjunction with ACTION=WAIT_FOR and COND=BLOCK_READY"]
            #[inline(always)]
            pub fn sar_en(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, TtCfg3_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn nc_11_9(
                self,
            ) -> crate::common::RegisterField<9, 0x7, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<9,0x7,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SAR Aroute Trigger (1 bit per mux) to change Route setting for one or more AROUTE MUXes.  Set this bit in conjuction with a new SAR_AROUTE_SEL value."]
            #[inline(always)]
            pub fn sar_aroute_tr(
                self,
            ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<12,0xf,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "SAR Route setting (2 bits per mux) to select the routing input.  The routing bits in this field are only valid if the associated SAR_ROUTE_TR is set."]
            #[inline(always)]
            pub fn sar_aroute_sel(
                self,
            ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<16,0xff,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn nc_31_24(
                self,
            ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, TtCfg3_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<24,0xff,1,0,u8,u8,TtCfg3_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for TtCfg3 {
            #[inline(always)]
            fn default() -> TtCfg3 {
                <crate::RegValueT<TtCfg3_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}

#[doc = "MCPASS infrastructure"]
#[non_exhaustive]
pub struct _Infra;

#[doc = "MCPASS infrastructure"]
pub type Infra = &'static _Infra;

unsafe impl ::core::marker::Sync for _Infra {}
impl _Infra {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Trigger Input Select"]
    #[inline(always)]
    pub const fn tr_in_sel(
        &self,
    ) -> &'static crate::common::Reg<infra::TrInSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::TrInSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "HW Trigger Mode"]
    #[inline(always)]
    pub const fn hw_tr_mode(
        &self,
    ) -> &'static crate::common::Reg<infra::HwTrMode_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::HwTrMode_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "FW Pulse Mode Trigger"]
    #[inline(always)]
    pub const fn fw_tr_pulse(
        &self,
    ) -> &'static crate::common::Reg<infra::FwTrPulse_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::FwTrPulse_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "FW Level Mode Trigger"]
    #[inline(always)]
    pub const fn fw_tr_level(
        &self,
    ) -> &'static crate::common::Reg<infra::FwTrLevel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::FwTrLevel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Startup Clock Divder"]
    #[inline(always)]
    pub const fn clock_startup_div(
        &self,
    ) -> &'static crate::common::Reg<infra::ClockStartupDiv_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::ClockStartupDiv_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Startup configuration"]
    #[inline(always)]
    pub const fn startup_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<infra::StartupCfg_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x30usize))
        }
    }

    #[doc = "Analog Voltage Status"]
    #[inline(always)]
    pub const fn vdda_status(
        &self,
    ) -> &'static crate::common::Reg<infra::VddaStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<infra::VddaStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Analog Control"]
    #[inline(always)]
    pub const fn ana_ctrl(
        &self,
    ) -> &'static crate::common::Reg<infra::AnaCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::AnaCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim0(
        &self,
    ) -> &'static crate::common::Reg<infra::VrefTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::VrefTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3840usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim1(
        &self,
    ) -> &'static crate::common::Reg<infra::VrefTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::VrefTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3844usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim2(
        &self,
    ) -> &'static crate::common::Reg<infra::VrefTrim2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::VrefTrim2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3848usize),
            )
        }
    }

    #[doc = "VREF Trim bits"]
    #[inline(always)]
    pub const fn vref_trim3(
        &self,
    ) -> &'static crate::common::Reg<infra::VrefTrim3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::VrefTrim3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3852usize),
            )
        }
    }

    #[doc = "IZTAT Trim bits"]
    #[inline(always)]
    pub const fn iztat_trim0(
        &self,
    ) -> &'static crate::common::Reg<infra::IztatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::IztatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3856usize),
            )
        }
    }

    #[doc = "IZTAT Trim bits"]
    #[inline(always)]
    pub const fn iztat_trim1(
        &self,
    ) -> &'static crate::common::Reg<infra::IztatTrim1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::IztatTrim1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3860usize),
            )
        }
    }

    #[doc = "IPTAT Trim bits"]
    #[inline(always)]
    pub const fn iptat_trim0(
        &self,
    ) -> &'static crate::common::Reg<infra::IptatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::IptatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3864usize),
            )
        }
    }

    #[doc = "ICTAT Trim bits"]
    #[inline(always)]
    pub const fn ictat_trim0(
        &self,
    ) -> &'static crate::common::Reg<infra::IctatTrim0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<infra::IctatTrim0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3868usize),
            )
        }
    }

    #[doc = "AREF Configuration"]
    #[inline(always)]
    pub const fn arefv2(self) -> crate::hppass::infra::Arefv2 {
        unsafe {
            crate::hppass::infra::_Arefv2::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3584usize))
        }
    }
}

unsafe impl AsPtr for _Infra {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod infra {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrInSel_SPEC;
    impl crate::sealed::RegSpec for TrInSel_SPEC {
        type DataType = u32;
    }

    #[doc = "Trigger Input Select"]
    pub type TrInSel = crate::RegValueT<TrInSel_SPEC>;

    impl TrInSel {
        #[doc = "Trigger selection.\nNOTE: ALL TRIGGERS ARE GATED (DISABLED) BY HARDWARE UNTIL BLOCK READY IS \'1\'"]
        #[inline(always)]
        pub fn tr0_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            tr_in_sel::Tr0Sel,
            tr_in_sel::Tr0Sel,
            TrInSel_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                tr_in_sel::Tr0Sel,
                tr_in_sel::Tr0Sel,
                TrInSel_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr1_sel(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr2_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr3_sel(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr4_sel(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr5_sel(
            self,
        ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr6_sel(
            self,
        ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr7_sel(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, TrInSel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,TrInSel_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TrInSel {
        #[inline(always)]
        fn default() -> TrInSel {
            <crate::RegValueT<TrInSel_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod tr_in_sel {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Tr0Sel_SPEC;
        pub type Tr0Sel = crate::EnumBitfieldStruct<u8, Tr0Sel_SPEC>;
        impl Tr0Sel {
            #[doc = "Trigger is off"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Select an external HW trigger from A trigger inputs.  For additional options see HW_TR_MODE"]
            pub const HW_TR_A: Self = Self::new(1);

            #[doc = "Select the external HW trigger from B trigger inputs. For additional options see HW_TR_MODE"]
            pub const HW_TR_B: Self = Self::new(2);

            #[doc = "Select FW PULSE trigger.  See FW_TR_IN_PULSE."]
            pub const FW_PULSE: Self = Self::new(3);

            #[doc = "Select FW LEVEL trigger.  See FW_TR_IN_LEVEL."]
            pub const FW_LEVEL: Self = Self::new(4);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HwTrMode_SPEC;
    impl crate::sealed::RegSpec for HwTrMode_SPEC {
        type DataType = u32;
    }

    #[doc = "HW Trigger Mode"]
    pub type HwTrMode = crate::RegValueT<HwTrMode_SPEC>;

    impl HwTrMode {
        #[doc = "If HW trigger is selected, this controls the trigger mode."]
        #[inline(always)]
        pub fn hw_tr0_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            hw_tr_mode::HwTr0Mode,
            hw_tr_mode::HwTr0Mode,
            HwTrMode_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                hw_tr_mode::HwTr0Mode,
                hw_tr_mode::HwTr0Mode,
                HwTrMode_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr1_mode(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr2_mode(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr3_mode(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr4_mode(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr5_mode(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr6_mode(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hw_tr7_mode(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, HwTrMode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,HwTrMode_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HwTrMode {
        #[inline(always)]
        fn default() -> HwTrMode {
            <crate::RegValueT<HwTrMode_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod hw_tr_mode {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct HwTr0Mode_SPEC;
        pub type HwTr0Mode = crate::EnumBitfieldStruct<u8, HwTr0Mode_SPEC>;
        impl HwTr0Mode {
            #[doc = "HW trigger is assumed to be async in FC, it is double synced and converted to pulse on positive edge."]
            pub const PULSE_ON_POS_DOUBLE_SYNC: Self = Self::new(0);

            #[doc = "HW trigger is assumed to be async in FC, it is double synced and converted to synchronous pulse on negative edge."]
            pub const PULSE_ON_NEG_DOUBLE_SYNC: Self = Self::new(1);

            #[doc = "HW trigger is assumed to be async in FC, it is double synced and converted to synchronous pulse on both edges."]
            pub const PULSE_ON_BOTH_DOUBLE_SYNC: Self = Self::new(2);

            #[doc = "HW trigger is assumed to be async in FC, it is double synced and used as a level trigger.\nNOTE: Level trigger selection is only for use by a CSG Slice in Hyteretic Mode and the minimum duration of the high or low level must be greater than or equal to the CSG clock period."]
            pub const LEVEL_DOUBLE_SYNC: Self = Self::new(3);

            #[doc = "HW trigger is assumed to sync in FC, captured in a register, and then converted to pulse on positive edge"]
            pub const PULSE_ON_POS_SINGLE_SYNC: Self = Self::new(4);

            #[doc = "HW trigger is assumed to sync in FC, captured in a register, and then converted to pulse on negative edge"]
            pub const PULSE_ON_NEG_SINGLE_SYNC: Self = Self::new(5);

            #[doc = "HW trigger is assumed to sync in FC, captured in a register, and then converted to pulse on both edges"]
            pub const PULSE_ON_BOTH_SINGLE_SYNC: Self = Self::new(6);

            #[doc = "HW trigger is assumed to be async in FC, captured in a register, and used as a level trigger.\nNOTE: Level trigger selection is only for use by a CSG Slice in Hyteretic Mode and the minimum duration of the high or low level must be greater than or equal to the CSG clock period."]
            pub const LEVEL_SINGLE_SYNC: Self = Self::new(7);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FwTrPulse_SPEC;
    impl crate::sealed::RegSpec for FwTrPulse_SPEC {
        type DataType = u32;
    }

    #[doc = "FW Pulse Mode Trigger"]
    pub type FwTrPulse = crate::RegValueT<FwTrPulse_SPEC>;

    impl FwTrPulse {
        #[doc = "If FW is selected in TR_IN_SEL, A write of \'1\' to this register will generate an internal PULSE trigger. These bits will be cleared automatically by HW."]
        #[inline(always)]
        pub fn fw_tr_pulse(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, FwTrPulse_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,FwTrPulse_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FwTrPulse {
        #[inline(always)]
        fn default() -> FwTrPulse {
            <crate::RegValueT<FwTrPulse_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FwTrLevel_SPEC;
    impl crate::sealed::RegSpec for FwTrLevel_SPEC {
        type DataType = u32;
    }

    #[doc = "FW Level Mode Trigger"]
    pub type FwTrLevel = crate::RegValueT<FwTrLevel_SPEC>;

    impl FwTrLevel {
        #[doc = "If FW is selected in TR_IN_SEL, Writes to this register will be passed to the internal trigger as a LEVEL \'1\' or \'0.\nNOTE: LEVEL mode trigger is only valid for CSG module,  Do not use for SAR Entry."]
        #[inline(always)]
        pub fn fw_tr_level(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, FwTrLevel_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,FwTrLevel_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FwTrLevel {
        #[inline(always)]
        fn default() -> FwTrLevel {
            <crate::RegValueT<FwTrLevel_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ClockStartupDiv_SPEC;
    impl crate::sealed::RegSpec for ClockStartupDiv_SPEC {
        type DataType = u32;
    }

    #[doc = "Startup Clock Divder"]
    pub type ClockStartupDiv = crate::RegValueT<ClockStartupDiv_SPEC>;

    impl ClockStartupDiv {
        #[doc = "Divide MCPASS a prescaled clock divide to generate block startup delays.  Actual divide value is DIV_VAL+1.\nTypically this register should be set to give a period of 200ns, so the count depends on CLK_HF.\nNOTE: This counter is clocked on CLK_HF/2\nExamples:\nFor CLK_HF = 80MHz (CLK_INFRA = 40MHz), set DIV_VAL to 7 (8 cycles * 25ns = 200ns, default)\nFor CLK_HF = 160MHz (CLK_INFRA = 80MHz) set DIV_VAL to 15 (16 cycles * 12.5ns = 200ns)\nFor CLK_HF = 240MHz (CLK_INFRA = 120MHz) set DIV_VAL to 23 (24 cycles * 8.33ns = 200ns"]
        #[inline(always)]
        pub fn div_val(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            ClockStartupDiv_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ClockStartupDiv_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ClockStartupDiv {
        #[inline(always)]
        fn default() -> ClockStartupDiv {
            <crate::RegValueT<ClockStartupDiv_SPEC> as RegisterValue<_>>::new(7)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct StartupCfg_SPEC;
    impl crate::sealed::RegSpec for StartupCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Startup configuration"]
    pub type StartupCfg = crate::RegValueT<StartupCfg_SPEC>;

    impl StartupCfg {
        #[doc = "Actual count value is COUNT_VAL+1"]
        #[inline(always)]
        pub fn count_val(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, StartupCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,StartupCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SAR startup"]
        #[inline(always)]
        pub fn sar_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, StartupCfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,StartupCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CSG Channel Enable startup"]
        #[inline(always)]
        pub fn csg_ch_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, StartupCfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,StartupCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CSG Slice Enable startup"]
        #[inline(always)]
        pub fn csg_pwr_en_slice(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, StartupCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,StartupCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CSG Auto Zero/Comparator gate startup\nWhen this bit is set, the associated COUNT_VAL must be calculated relative to the CLK_CSG divide and the resulting period must be 33 CLK_CSG periods\nExamples:\nAssuming we have 200ns prescale value programmed into CLOCK_STARTUP_DIV.DIV_VAL.\nWith the examples of CLK_CSG as configured by MXPERI at the following frequencies:\nFor CSG at 40 MHz, 25ns x 33 cycles = 825ns.  roundup(825/200) = 5 (COUNT_VAL = 4)\nFor CSG at 80 Mhz,  12.5ns x 33 cycles = 412ns  roundup(412/200) = 3 (COUNT_VAL = 2)\nFor CSG at 120 MHz, 8.33 ns x 33 cycles = 275ns roundup(275/200) = 2 (COUNT_VAL = 1)"]
        #[inline(always)]
        pub fn csg_ready(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, StartupCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,StartupCfg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for StartupCfg {
        #[inline(always)]
        fn default() -> StartupCfg {
            <crate::RegValueT<StartupCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VddaStatus_SPEC;
    impl crate::sealed::RegSpec for VddaStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Analog Voltage Status"]
    pub type VddaStatus = crate::RegValueT<VddaStatus_SPEC>;

    impl VddaStatus {
        #[doc = "Read only status bit to determine the presence of VDDA.  This bit is set by HW and it must be 1 prior to enabling the SAR or CSG.\n0: VDDA is below minimum threshold\n1: VDDA is at or above minimum threhold"]
        #[inline(always)]
        pub fn vdda_ok(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, VddaStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,VddaStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for VddaStatus {
        #[inline(always)]
        fn default() -> VddaStatus {
            <crate::RegValueT<VddaStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AnaCtrl_SPEC;
    impl crate::sealed::RegSpec for AnaCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Analog Control"]
    pub type AnaCtrl = crate::RegValueT<AnaCtrl_SPEC>;

    impl AnaCtrl {
        #[doc = "Override for Analog POR Hardware circuit.\n0: (default) POR is controlled by analog hardware\n1: Force POR asserted (POR is an active low signal)\nIf the MCPASS is not in use, set this bit to \'1\' to achieve the lowest level of IP leakage\nNOTE: If this bit is set to 1, FORCE_POR_1 must be 0."]
        #[inline(always)]
        pub fn force_por_0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, AnaCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,AnaCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Override for Analog POR Hardware circuit.\n0: (default) POR is controlled by analog hardware\n1: Force POR negated (POR is an active low signal)\nNOTE: If this bit is set to 1, FORCE_POR_0 must be 0."]
        #[inline(always)]
        pub fn force_por_1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, AnaCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,AnaCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Override for Analog OVERLOAD Hardware circuit.\n0: (default) OVERLOAD enable is controlled by ACTRL.CTRL.ENABLED bit\n1: Force OVERLOAD enable off\nNOTE: If this bit is set to 1, FORCE_OVERLOAD_EN_1 must be 0"]
        #[inline(always)]
        pub fn force_overload_en_0(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, AnaCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,AnaCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Override for Analog OVERLOAD Hardware circuit\n0: (default) OVERLOAD enable is controlled by ACTRL.CTRL.ENABLED bit\n1: Force OVERLOAD enable on\nNOTE:  If this bit is set to 1, FORCE_OVERLOAD_EN_0 must be 0"]
        #[inline(always)]
        pub fn force_overload_en_1(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, AnaCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,AnaCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AnaCtrl {
        #[inline(always)]
        fn default() -> AnaCtrl {
            <crate::RegValueT<AnaCtrl_SPEC> as RegisterValue<_>>::new(0)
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
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, VrefTrim3_SPEC, crate::common::RW>
        {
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

    #[doc = "IZTAT Trim bits"]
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

    #[doc = "AREF Configuration"]
    #[non_exhaustive]
    pub struct _Arefv2;

    #[doc = "AREF Configuration"]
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

        #[doc = "AREF control"]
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

        #[doc = "AREF control"]
        pub type ArefCtrl = crate::RegValueT<ArefCtrl_SPEC>;

        impl ArefCtrl {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn aref_mode(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, ArefCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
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

            #[doc = "N/A"]
            #[inline(always)]
            pub fn ctb_iptat_scale(
                self,
            ) -> crate::common::RegisterFieldBool<7, 1, 0, ArefCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<7,1,0,ArefCtrl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn ctb_iptat_redirect(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, ArefCtrl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    ArefCtrl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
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

            #[doc = "- 0: AREF disabled\n- 1: AREF enabled"]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, ArefCtrl_SPEC, crate::common::RW>
            {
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
            pub struct IztatSel_SPEC;
            pub type IztatSel = crate::EnumBitfieldStruct<u8, IztatSel_SPEC>;
            impl IztatSel {
                #[doc = "N/A"]
                pub const RSVD: Self = Self::new(0);

                #[doc = "Use locally generated 250nA"]
                pub const LOCAL: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct VrefSel_SPEC;
            pub type VrefSel = crate::EnumBitfieldStruct<u8, VrefSel_SPEC>;
            impl VrefSel {
                #[doc = "N/A"]
                pub const RSVD: Self = Self::new(0);

                #[doc = "Use locally generated Vref"]
                pub const LOCAL: Self = Self::new(1);

                #[doc = "Use externally supplied Vref (aref_ext_vref)"]
                pub const EXTERNAL: Self = Self::new(2);
            }
        }
    }
}

#[doc = "MCPASS top-level MMIO"]
#[non_exhaustive]
pub struct _Mmio;

#[doc = "MCPASS top-level MMIO"]
pub type Mmio = &'static _Mmio;

unsafe impl ::core::marker::Sync for _Mmio {}
impl _Mmio {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "FIFO Interrupt request register"]
    #[inline(always)]
    pub const fn fifo_intr(
        &self,
    ) -> &'static crate::common::Reg<mmio::FifoIntr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mmio::FifoIntr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "FIFO Interrupt set request register"]
    #[inline(always)]
    pub const fn fifo_intr_set(
        &self,
    ) -> &'static crate::common::Reg<mmio::FifoIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mmio::FifoIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "FIFO Interrupt mask register"]
    #[inline(always)]
    pub const fn fifo_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<mmio::FifoIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mmio::FifoIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "FIFO Interrupt masked request register"]
    #[inline(always)]
    pub const fn fifo_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<mmio::FifoIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mmio::FifoIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "MCPASS Interrupt request register"]
    #[inline(always)]
    pub const fn hppass_intr(
        &self,
    ) -> &'static crate::common::Reg<mmio::HppassIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mmio::HppassIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "MCPASS Interrupt set request register"]
    #[inline(always)]
    pub const fn hppass_intr_set(
        &self,
    ) -> &'static crate::common::Reg<mmio::HppassIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mmio::HppassIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "MCPASS Interrupt mask register"]
    #[inline(always)]
    pub const fn hppass_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<mmio::HppassIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mmio::HppassIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "MCPASS Interrupt masked request register"]
    #[inline(always)]
    pub const fn hppass_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<mmio::HppassIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mmio::HppassIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "LEVEL Trigger out configuration"]
    #[inline(always)]
    pub const fn tr_level_cfg(
        &self,
    ) -> &'static crate::common::Reg<mmio::TrLevelCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mmio::TrLevelCfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "LEVEL Trigger out select register"]
    #[inline(always)]
    pub const fn tr_level_out(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<mmio::TrLevelOut_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x60usize))
        }
    }

    #[doc = "PULSE Trigger out select register"]
    #[inline(always)]
    pub const fn tr_pulse_out(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<mmio::TrPulseOut_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x80usize))
        }
    }

    #[doc = "FIFO Configuration"]
    #[inline(always)]
    pub const fn fifo(self) -> crate::hppass::mmio::Fifo {
        unsafe {
            crate::hppass::mmio::_Fifo::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(256usize))
        }
    }
}

unsafe impl AsPtr for _Mmio {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod mmio {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FifoIntr_SPEC;
    impl crate::sealed::RegSpec for FifoIntr_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO Interrupt request register"]
    pub type FifoIntr = crate::RegValueT<FifoIntr_SPEC>;

    impl FifoIntr {
        #[doc = "This field will be \'1\', when STATUS.USED >= CTRL.LEVEL+1 and \'0\' when STATUS.USED < CTRL.LEVEL+1 for the indicated FIFO. This interrupt is level based."]
        #[inline(always)]
        pub fn fifo_level(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FifoIntr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,FifoIntr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FifoIntr {
        #[inline(always)]
        fn default() -> FifoIntr {
            <crate::RegValueT<FifoIntr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FifoIntrSet_SPEC;
    impl crate::sealed::RegSpec for FifoIntrSet_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO Interrupt set request register"]
    pub type FifoIntrSet = crate::RegValueT<FifoIntrSet_SPEC>;

    impl FifoIntrSet {
        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register.\nWrite with \'0\' to clear corresponding bit in interrupt request register.\nNOTE: This register has different functionality than normal event based interrupt register as this interrupt is LEVEL based"]
        #[inline(always)]
        pub fn fifo_level_set(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FifoIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FifoIntrSet {
        #[inline(always)]
        fn default() -> FifoIntrSet {
            <crate::RegValueT<FifoIntrSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FifoIntrMask_SPEC;
    impl crate::sealed::RegSpec for FifoIntrMask_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO Interrupt mask register"]
    pub type FifoIntrMask = crate::RegValueT<FifoIntrMask_SPEC>;

    impl FifoIntrMask {
        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn fifo_level_mask(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FifoIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FifoIntrMask {
        #[inline(always)]
        fn default() -> FifoIntrMask {
            <crate::RegValueT<FifoIntrMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FifoIntrMasked_SPEC;
    impl crate::sealed::RegSpec for FifoIntrMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO Interrupt masked request register"]
    pub type FifoIntrMasked = crate::RegValueT<FifoIntrMasked_SPEC>;

    impl FifoIntrMasked {
        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn fifo_level_masked(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FifoIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                FifoIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FifoIntrMasked {
        #[inline(always)]
        fn default() -> FifoIntrMasked {
            <crate::RegValueT<FifoIntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HppassIntr_SPEC;
    impl crate::sealed::RegSpec for HppassIntr_SPEC {
        type DataType = u32;
    }

    #[doc = "MCPASS Interrupt request register"]
    pub type HppassIntr = crate::RegValueT<HppassIntr_SPEC>;

    impl HppassIntr {
        #[doc = "HW sets this field to \'1\', when writing to a full FIFO. See FIFO_CFG/STATUS (read and write pointers) and FIFO_CFG/USED register for detailed infomration.\nWrite with \'1\' to clear bit."]
        #[inline(always)]
        pub fn fifo_overflow(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, HppassIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,HppassIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1\', when reading from an empty FIFO.. See FIFO_CFG/STATUS (read and write pointers) and FIFO_CFG/USED register for detailed infomration.\nWrite with \'1\' to clear bit."]
        #[inline(always)]
        pub fn fifo_underflow(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, HppassIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,HppassIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1 on RESULT overflow.  This bit is set when new SAR Entry or FIR results are written and the associated bit the the INTR_SAR_RESULT register bit is set, implying the previous results have not been read.\nTo determine which Entry or FIR results caused this see SAR_CFG/RESULT_OVERFLOW.\nWrite a \'1\' to clear this bit."]
        #[inline(always)]
        pub fn result_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, HppassIntr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,HppassIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this bit if a SAR Entry trigger is asserted while that Entry is in progress, from triggering until conversion is complete.\nWrite a \'1\' to clear this bit."]
        #[inline(always)]
        pub fn entry_tr_collision(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, HppassIntr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,HppassIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this bit if the samplers in a SAR Entry are in HOLD state longer than the programmed count value .\nWrite a \'1\' to clear this bit."]
        #[inline(always)]
        pub fn entry_hold_violation(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, HppassIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,HppassIntr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HW sets this field to \'1\', when the AC generates a programmed interrupt.\nWrite with \'1\' to clear bit."]
        #[inline(always)]
        pub fn ac_int(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, HppassIntr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,HppassIntr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HppassIntr {
        #[inline(always)]
        fn default() -> HppassIntr {
            <crate::RegValueT<HppassIntr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HppassIntrSet_SPEC;
    impl crate::sealed::RegSpec for HppassIntrSet_SPEC {
        type DataType = u32;
    }

    #[doc = "MCPASS Interrupt set request register"]
    pub type HppassIntrSet = crate::RegValueT<HppassIntrSet_SPEC>;

    impl HppassIntrSet {
        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_overflow_set(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, HppassIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                HppassIntrSet_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn fifo_underflow_set(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, HppassIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                HppassIntrSet_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn result_overflow_set(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, HppassIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,HppassIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn entry_tr_collision_set(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, HppassIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,HppassIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn entry_hold_violation_set(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, HppassIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,HppassIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register. (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn ac_int_set(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, HppassIntrSet_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,HppassIntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HppassIntrSet {
        #[inline(always)]
        fn default() -> HppassIntrSet {
            <crate::RegValueT<HppassIntrSet_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HppassIntrMask_SPEC;
    impl crate::sealed::RegSpec for HppassIntrMask_SPEC {
        type DataType = u32;
    }

    #[doc = "MCPASS Interrupt mask register"]
    pub type HppassIntrMask = crate::RegValueT<HppassIntrMask_SPEC>;

    impl HppassIntrMask {
        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn fifo_overflow_mask(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            HppassIntrMask_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                HppassIntrMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn fifo_underflow_mask(
            self,
        ) -> crate::common::RegisterField<
            4,
            0xf,
            1,
            0,
            u8,
            u8,
            HppassIntrMask_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                HppassIntrMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn result_overflow_mask(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, HppassIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,HppassIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn entry_tr_collision_mask(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, HppassIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,HppassIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn entry_hold_violation_mask(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, HppassIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,HppassIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn ac_int_mask(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, HppassIntrMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,HppassIntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HppassIntrMask {
        #[inline(always)]
        fn default() -> HppassIntrMask {
            <crate::RegValueT<HppassIntrMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HppassIntrMasked_SPEC;
    impl crate::sealed::RegSpec for HppassIntrMasked_SPEC {
        type DataType = u32;
    }

    #[doc = "MCPASS Interrupt masked request register"]
    pub type HppassIntrMasked = crate::RegValueT<HppassIntrMasked_SPEC>;

    impl HppassIntrMasked {
        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn fifo_overflow_masked(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            HppassIntrMasked_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                HppassIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn fifo_underflow_masked(
            self,
        ) -> crate::common::RegisterField<
            4,
            0xf,
            1,
            0,
            u8,
            u8,
            HppassIntrMasked_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                HppassIntrMasked_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn result_overflow_masked(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, HppassIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<8,1,0,HppassIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn entry_tr_collision_masked(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, HppassIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<9,1,0,HppassIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn entry_hold_violation_masked(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, HppassIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<10,1,0,HppassIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn ac_int_masked(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, HppassIntrMasked_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<12,1,0,HppassIntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HppassIntrMasked {
        #[inline(always)]
        fn default() -> HppassIntrMasked {
            <crate::RegValueT<HppassIntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrLevelCfg_SPEC;
    impl crate::sealed::RegSpec for TrLevelCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "LEVEL Trigger out configuration"]
    pub type TrLevelCfg = crate::RegValueT<TrLevelCfg_SPEC>;

    impl TrLevelCfg {
        #[doc = "When this bit is set, the output flip-flop for the given TR_LEVEL_OUT is bypassed.\nThis option may only be used if the trigger is considered asynchronous and the destination has double sync input."]
        #[inline(always)]
        pub fn bypass_sync(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrLevelCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrLevelCfg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TrLevelCfg {
        #[inline(always)]
        fn default() -> TrLevelCfg {
            <crate::RegValueT<TrLevelCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrLevelOut_SPEC;
    impl crate::sealed::RegSpec for TrLevelOut_SPEC {
        type DataType = u32;
    }

    #[doc = "LEVEL Trigger out select register"]
    pub type TrLevelOut = crate::RegValueT<TrLevelOut_SPEC>;

    impl TrLevelOut {
        #[doc = "Enable the selected CMP outputs which are then ORed and routed to the associated trigger"]
        #[inline(always)]
        pub fn cmp_tr(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrLevelOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrLevelOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable the selected SAR_RANGE output which are then ORed and routed to the associated trigger"]
        #[inline(always)]
        pub fn sar_range_tr(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TrLevelOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,TrLevelOut_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TrLevelOut {
        #[inline(always)]
        fn default() -> TrLevelOut {
            <crate::RegValueT<TrLevelOut_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrPulseOut_SPEC;
    impl crate::sealed::RegSpec for TrPulseOut_SPEC {
        type DataType = u32;
    }

    #[doc = "PULSE Trigger out select register"]
    pub type TrPulseOut = crate::RegValueT<TrPulseOut_SPEC>;

    impl TrPulseOut {
        #[doc = "Enable one of the available pulse trigger outputs for the associated trigger"]
        #[inline(always)]
        pub fn sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            tr_pulse_out::Sel,
            tr_pulse_out::Sel,
            TrPulseOut_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                tr_pulse_out::Sel,
                tr_pulse_out::Sel,
                TrPulseOut_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TrPulseOut {
        #[inline(always)]
        fn default() -> TrPulseOut {
            <crate::RegValueT<TrPulseOut_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod tr_pulse_out {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Sel_SPEC;
        pub type Sel = crate::EnumBitfieldStruct<u8, Sel_SPEC>;
        impl Sel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Entry results are ready for reading in the CHAN_RESULT registers"]
            pub const SAR_ENTRY_0_DONE: Self = Self::new(1);

            #[doc = "N/A"]
            pub const SAR_ENTRY_1_DONE: Self = Self::new(2);

            #[doc = "N/A"]
            pub const SAR_ENTRY_2_DONE: Self = Self::new(3);

            #[doc = "N/A"]
            pub const SAR_ENTRY_3_DONE: Self = Self::new(4);

            #[doc = "N/A"]
            pub const SAR_ENTRY_4_DONE: Self = Self::new(5);

            #[doc = "N/A"]
            pub const SAR_ENTRY_5_DONE: Self = Self::new(6);

            #[doc = "N/A"]
            pub const SAR_ENTRY_6_DONE: Self = Self::new(7);

            #[doc = "N/A"]
            pub const SAR_ENTRY_7_DONE: Self = Self::new(8);

            #[doc = "FIR results are ready for reading in the FIR_RESULT registers"]
            pub const SAR_FIR_0_DONE: Self = Self::new(9);

            #[doc = "N/A"]
            pub const SAR_FIR_1_DONE: Self = Self::new(10);

            #[doc = "N/A"]
            pub const AC_TR: Self = Self::new(11);
        }
    }

    #[doc = "FIFO Configuration"]
    #[non_exhaustive]
    pub struct _Fifo;

    #[doc = "FIFO Configuration"]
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

        #[doc = "FIFO configuration register."]
        #[inline(always)]
        pub const fn cfg(&self) -> &'static crate::common::Reg<fifo::Cfg_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<fifo::Cfg_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "FIFO FW clear register"]
        #[inline(always)]
        pub const fn clr(&self) -> &'static crate::common::Reg<fifo::Clr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<fifo::Clr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "FIFO level register."]
        #[inline(always)]
        pub const fn level(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<fifo::Level_SPEC, crate::common::RW>,
            4,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10usize))
            }
        }

        #[doc = "FIFO 32-bit read data register"]
        #[inline(always)]
        pub const fn rd_data(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<fifo::RdData_SPEC, crate::common::R>,
            4,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x30usize))
            }
        }

        #[doc = "FIFO used register"]
        #[inline(always)]
        pub const fn used(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<fifo::Used_SPEC, crate::common::R>,
            4,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x50usize))
            }
        }

        #[doc = "FIFO status register"]
        #[inline(always)]
        pub const fn status(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<fifo::Status_SPEC, crate::common::R>,
            4,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x70usize))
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
        pub struct Cfg_SPEC;
        impl crate::sealed::RegSpec for Cfg_SPEC {
            type DataType = u32;
        }

        #[doc = "FIFO configuration register."]
        pub type Cfg = crate::RegValueT<Cfg_SPEC>;

        impl Cfg {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn sel(
                self,
            ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x3,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Enable associated FIFO trigger"]
            #[inline(always)]
            pub fn fifo_tr_en(
                self,
            ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<4,0xf,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Cfg {
            #[inline(always)]
            fn default() -> Cfg {
                <crate::RegValueT<Cfg_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Clr_SPEC;
        impl crate::sealed::RegSpec for Clr_SPEC {
            type DataType = u32;
        }

        #[doc = "FIFO FW clear register"]
        pub type Clr = crate::RegValueT<Clr_SPEC>;

        impl Clr {
            #[doc = "Write a \'1\' to clear status for associtaed FIFO.  This doesn\'t actually clear the data, it just resets the pointers.\nHW write a \'1\' to clear the bit when the reset is completed."]
            #[inline(always)]
            pub fn clr(
                self,
            ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Clr_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xf,1,0,u8,u8,Clr_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Clr {
            #[inline(always)]
            fn default() -> Clr {
                <crate::RegValueT<Clr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Level_SPEC;
        impl crate::sealed::RegSpec for Level_SPEC {
            type DataType = u32;
        }

        #[doc = "FIFO level register."]
        pub type Level = crate::RegValueT<Level_SPEC>;

        impl Level {
            #[doc = "FIFO level set.  A trigger (and optional interrupt) event occurs when USED.USED = LEVEL+1."]
            #[inline(always)]
            pub fn level(
                self,
            ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Level_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Level_SPEC,crate::common::RW>::from_register(self,0)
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
        pub struct RdData_SPEC;
        impl crate::sealed::RegSpec for RdData_SPEC {
            type DataType = u32;
        }

        #[doc = "FIFO 32-bit read data register"]
        pub type RdData = crate::RegValueT<RdData_SPEC>;

        impl RdData {
            #[doc = "5-bit Channel ID (upper bits), 16-bit SAR/FIR result (lower bits)\nSee SAR_CFG.CHAN_CFG.FIFO_SEL and SAR_CFG.FIR_CFG.FIFO_SEL registers to select a target FIFO.\nSee SAR_CFG.CTRL.CHAN_ID_EN to optionally include a channel ID, otherwise these bits are 0"]
            #[inline(always)]
            pub fn result(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1fffff,
                1,
                0,
                u32,
                u32,
                RdData_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1fffff,
                    1,
                    0,
                    u32,
                    u32,
                    RdData_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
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
        pub struct Used_SPEC;
        impl crate::sealed::RegSpec for Used_SPEC {
            type DataType = u32;
        }

        #[doc = "FIFO used register"]
        pub type Used = crate::RegValueT<Used_SPEC>;

        impl Used {
            #[doc = "Number of used/occupied entries in the FIFO."]
            #[inline(always)]
            pub fn used(
                self,
            ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Used_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Used_SPEC,crate::common::R>::from_register(self,0)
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
            #[doc = "FIFO read pointer: FIFO location from which a data is read.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn rd_ptr(
                self,
            ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "FIFO write pointer: FIFO location at which a new data is written by the hardware.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn wr_ptr(
                self,
            ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, Status_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<16,0x1f,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Status {
            #[inline(always)]
            fn default() -> Status {
                <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}
