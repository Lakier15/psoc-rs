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
#[doc = r"SAR"]
unsafe impl ::core::marker::Send for super::Sar {}
unsafe impl ::core::marker::Sync for super::Sar {}
impl super::Sar {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "SAR Sequencer High Speed Data (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn seq_hs_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::SeqHsData_SPEC, crate::common::RW>,
        32,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x100usize))
        }
    }

    #[doc = "SAR Sequencer Low Power Data (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn seq_lp_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::SeqLpData_SPEC, crate::common::RW>,
        32,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x180usize))
        }
    }

    #[doc = "SAR static configuration registers"]
    #[inline(always)]
    pub const fn sta(self) -> crate::sar::Sta {
        unsafe { crate::sar::_Sta::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(1024usize)) }
    }

    #[doc = "SAR FIR0 registers (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub fn fir0(self) -> &'static crate::common::ClusterRegisterArray<crate::sar::_Fir0, 64, 0x8> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x600usize))
        }
    }

    #[doc = "SAR FIR1 registers (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub fn fir1(self) -> &'static crate::common::ClusterRegisterArray<crate::sar::_Fir1, 64, 0x8> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }

    #[doc = "SAR HS Core Calibration Memory (only accessible when the SAR is disabled (AC.SAR_EN=0) and ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn hs_cal_mem(self) -> crate::sar::HsCalMem {
        unsafe { crate::sar::_HsCalMem::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3072usize)) }
    }

    #[doc = "SAR LP Core Calibration Memory (only accessible when the SAR is disabled (AC.SAR_EN=0) and ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn lp_cal_mem(self) -> crate::sar::LpCalMem {
        unsafe { crate::sar::_LpCalMem::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3200usize)) }
    }

    #[doc = "SAR Trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn trim(self) -> crate::sar::Trim {
        unsafe { crate::sar::_Trim::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(3840usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SeqHsData_SPEC;
impl crate::sealed::RegSpec for SeqHsData_SPEC {
    type DataType = u32;
}

#[doc = "SAR Sequencer High Speed Data (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type SeqHsData = crate::RegValueT<SeqHsData_SPEC>;

impl SeqHsData {
    #[doc = "Enables for HS GPIO SAR Channels\n\nFor each bit in this field:\n0- HS GPIO SAR Channel is disabled\n1- HS GPIO SAR Channel is enabled\n\n\\[0\\]: Channel 0, configured by SAR_STA_CFG.GPIO_CHAN_CFG0\n\\[1\\]: Channel 1, configured by SAR_STA_CFG.GPIO_CHAN_CFG1\n\\[2\\]: Channel 2, configured by SAR_STA_CFG.GPIO_CHAN_CFG2\n\\[3\\]: Channel 3, configured by SAR_STA_CFG.GPIO_CHAN_CFG3\n\\[4\\]: Channel 4, configured by SAR_STA_CFG.GPIO_CHAN_CFG4\n\\[5\\]: Channel 5, configured by SAR_STA_CFG.GPIO_CHAN_CFG5\n\\[6\\]: Channel 6, configured by SAR_STA_CFG.GPIO_CHAN_CFG6\n\\[7\\]: Channel 7, configured by SAR_STA_CFG.GPIO_CHAN_CFG7"]
    #[inline(always)]
    pub fn hs_gpio_chan_en(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, SeqHsData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable and Selection for HS Muxed SAR Channels"]
    #[inline(always)]
    pub fn hs_mux_chan_en_sel(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x7,
        1,
        0,
        seq_hs_data::HsMuxChanEnSel,
        seq_hs_data::HsMuxChanEnSel,
        SeqHsData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x7,
            1,
            0,
            seq_hs_data::HsMuxChanEnSel,
            seq_hs_data::HsMuxChanEnSel,
            SeqHsData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_0(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, SeqHsData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "MUX0 Channel Sel\n(This field is not used if HS_MUX_CHAN_EN_SEL = DISABLED or MUX1_SINGLE_ENDED)"]
    #[inline(always)]
    pub fn mux0_chan_sel(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xf,
        1,
        0,
        seq_hs_data::Mux0ChanSel,
        seq_hs_data::Mux0ChanSel,
        SeqHsData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xf,
            1,
            0,
            seq_hs_data::Mux0ChanSel,
            seq_hs_data::Mux0ChanSel,
            SeqHsData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "MUX1 Channel Sel\n(See MUX0_CHAN_SEL)\n(This field is not used if HS_MUX_CHAN_EN_SEL = DISABLED or MUX0_SINGLE_ENDED or MUX0_PSEUDO_DIFF)"]
    #[inline(always)]
    pub fn mux1_chan_sel(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, SeqHsData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sample Time Select.  Choose from 1 of 4 available Sample Times in SAR_STA_CFG.SAMPLE_TIME registers"]
    #[inline(always)]
    pub fn sample_time_sel(
        self,
    ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, SeqHsData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0x3,1,0,u8,u8,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sample Time Enable.  If this bit is set, then the start of conversion for this SAR table entry will be delayed by the sample time pointed to in SAMPLE_TIME_SEL"]
    #[inline(always)]
    pub fn sample_time_en(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, SeqHsData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Trigger Sample Time Enable.  \n\nThis field must always remain 0.  \n\nFor risk mitigation purposes only: this bit only applies to the first SAR table entry pointed to by the Autonomous Controller on a trigger if additional  sample time is required.  When this bit is set, the sample time on this first triggered table entry is SAR_STA_CFG.TR_SAMPLE_TIME.HS_SAMPLE_TIME.  This only applies to when the table entry is first triggered.  In continuous mode, when this table entry is executed again, the SAMPLE_TIME_EN/SAMPLE_TIME_SEL will be used."]
    #[inline(always)]
    pub fn tr_sample_time_en(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, SeqHsData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Averaging Count for channels that have averaging enabled (AVG_EN). A channel will be sampled and accumulated (1<<(AVG_CNT+1)) = \\[2..256\\] times.\n\nIf SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.AVG_SHIFT for an enabled channel is set, the accumulated samples are right shifted based on the value of  SAR_STA_CFG.CTRL.SHIFT_MODE:\nSAR_STA_CFG.CTRL.SHIFT_MODE=TWELVE: After the last accumulation, the result is shifted back to 12 bits\nSAR_STA_CFG.CTRL.SHIFT_MODE=SIXTEEN: After the last accumulation, if avg_cnt >=32 the result will be shifted back to 16-bits, if avg_cnt < 32, no shift will be done as the result already is guaranteed to fit in 16 bits."]
    #[inline(always)]
    pub fn avg_cnt(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, SeqHsData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Average Enable\n\nThis field is ignored if SAR_STA_CFG.CTRL.AVG_MODE=DISABLED.  \n\nThis field applies to all enabled channels (HS_GPIO_CHAN_EN and HS_MUX_CHAN_EN_SEL).\n\n0 = averaging disabled\n\n1 = averaging enabled\n\nIf SAR_STA_CFG.CTRL.AVG_MODE=ACCUNDUMP, the enabled channels will be sampled, converted, and accumulated back to back (amount set by AVG_CNT).  After AVG_CNT times, the accumulated results for each enabled channels are optionally shifted (set by SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.AVG_SHIFT and SAR_STA_CFG.CTRL.SHIFT_MODE).\n\nIf SAR_STA_CFG.CTRL.AVG_MODE=INTERLEAVED, the enabled channels will be sampled, converted, and accumulated once per scan (amount set by AVG_CNT).  After AVG_CNT scans, the accumulated results for each enabled channels are optionally shifted (set by SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.AVG_SHIFT and SAR_STA_CFG.CTRL.SHIFT_MODE).\n\nRequirements for using interleaved averaging:\n\n1.  The Entry Address state must have AVG_EN set.\n2.  The same value for AVG_CNT must be used across all states with AVG_EN set.\n3.  The AC cannot trigger the ADC with different multiple Entry Addresses (scans).\n4.  The SAR generates a SAR_DONE status at the end of every scan (unless confgured for continuous operation at which point only a SAR_EOS is generated), regardless of the value of AVG_CNT.  If all channels in the scan are averaged, the AC can poll the SAR_RESULT or any of the SAR_(FIR)_FIFO_DONE triggers to determine when the averaged results are available.  If only a subset of channels are averaged in a scan, it is up to the AC to count the number of scans to determine when the averaged results are available."]
    #[inline(always)]
    pub fn avg_en(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, SeqHsData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,SeqHsData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Real Time Calibration Request.  \n\nThis signals the ADC to initiate a real-time calibration process during an ADC scan."]
    #[inline(always)]
    pub fn calibrate(
        self,
    ) -> crate::common::RegisterField<
        28,
        0x3,
        1,
        0,
        seq_hs_data::Calibrate,
        seq_hs_data::Calibrate,
        SeqHsData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            28,
            0x3,
            1,
            0,
            seq_hs_data::Calibrate,
            seq_hs_data::Calibrate,
            SeqHsData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Next Addr Field"]
    #[inline(always)]
    pub fn next_action(
        self,
    ) -> crate::common::RegisterField<
        30,
        0x3,
        1,
        0,
        seq_hs_data::NextAction,
        seq_hs_data::NextAction,
        SeqHsData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            30,
            0x3,
            1,
            0,
            seq_hs_data::NextAction,
            seq_hs_data::NextAction,
            SeqHsData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SeqHsData {
    #[inline(always)]
    fn default() -> SeqHsData {
        <crate::RegValueT<SeqHsData_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod seq_hs_data {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct HsMuxChanEnSel_SPEC;
    pub type HsMuxChanEnSel = crate::EnumBitfieldStruct<u8, HsMuxChanEnSel_SPEC>;
    impl HsMuxChanEnSel {
        #[doc = "Disabled"]
        pub const DISABLED: Self = Self::new(0);

        #[doc = "One Single Ended Conversion (configured by MUX0_CHAN_SEL)"]
        pub const MUX_0_SINGLE_ENDED: Self = Self::new(1);

        #[doc = "One Single Ended Conversion (configured by MUX1_CHAN_SEL)"]
        pub const MUX_1_SINGLE_ENDED: Self = Self::new(2);

        #[doc = "Two Simultaneously Sampled Single Ended Conversions (configured by MUX0_CHAN_SEL and MUX1_CHAN_SEL)"]
        pub const MUX_0_AND_MUX_1_SINGLE_ENDED: Self = Self::new(3);

        #[doc = "One Pseudo differential conversion (configured by MUX0_CHAN_SEL)"]
        pub const MUX_0_PSEUDO_DIFF: Self = Self::new(4);

        #[doc = "N/A"]
        pub const RSVD_0: Self = Self::new(5);

        #[doc = "N/A"]
        pub const RSVD_1: Self = Self::new(6);

        #[doc = "N/A"]
        pub const RSVD_2: Self = Self::new(7);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mux0ChanSel_SPEC;
    pub type Mux0ChanSel = crate::EnumBitfieldStruct<u8, Mux0ChanSel_SPEC>;
    impl Mux0ChanSel {
        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG0"]
        pub const MUX_CHANNEL_0: Self = Self::new(0);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG1"]
        pub const MUX_CHANNEL_1: Self = Self::new(1);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG2"]
        pub const MUX_CHANNEL_2: Self = Self::new(2);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG3"]
        pub const MUX_CHANNEL_3: Self = Self::new(3);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG4"]
        pub const MUX_CHANNEL_4: Self = Self::new(4);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG5"]
        pub const MUX_CHANNEL_5: Self = Self::new(5);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG6"]
        pub const MUX_CHANNEL_6: Self = Self::new(6);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG7"]
        pub const MUX_CHANNEL_7: Self = Self::new(7);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG8"]
        pub const MUX_CHANNEL_8: Self = Self::new(8);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG9"]
        pub const MUX_CHANNEL_9: Self = Self::new(9);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG10"]
        pub const MUX_CHANNEL_10: Self = Self::new(10);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG11"]
        pub const MUX_CHANNEL_11: Self = Self::new(11);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG12"]
        pub const MUX_CHANNEL_12: Self = Self::new(12);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG13"]
        pub const MUX_CHANNEL_13: Self = Self::new(13);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG14"]
        pub const MUX_CHANNEL_14: Self = Self::new(14);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG15"]
        pub const MUX_CHANNEL_15: Self = Self::new(15);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Calibrate_SPEC;
    pub type Calibrate = crate::EnumBitfieldStruct<u8, Calibrate_SPEC>;
    impl Calibrate {
        #[doc = "Calibration Disabled"]
        pub const DISABLED: Self = Self::new(0);

        #[doc = "Calibrate both Offset and Linearity"]
        pub const OFFSET_AND_LINEARITY: Self = Self::new(1);

        #[doc = "Callibrate Offset only"]
        pub const OFFSET: Self = Self::new(2);

        #[doc = "Callibrate Linearity only"]
        pub const LINEARITY: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct NextAction_SPEC;
    pub type NextAction = crate::EnumBitfieldStruct<u8, NextAction_SPEC>;
    impl NextAction {
        #[doc = "assert SAR_DONE and SAR_EOS condition and go to idle.  This action is used to indicate the end of a scan."]
        pub const STOP: Self = Self::new(0);

        #[doc = "assert SAR_EOS condition and jump to Entry Addr.  This action is used for continuous operation.  In continuous operation, disabling the SAR (AC.SAR_EN=0) is the only mechanism available to cease SAR operation (without disabling the entire AC)."]
        pub const GO_TO_ENTRY_ADDR: Self = Self::new(1);

        #[doc = "Go to next addr.  This action is used to continue to a next state in a given scan."]
        pub const GO_TO_NEXT: Self = Self::new(2);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SeqLpData_SPEC;
impl crate::sealed::RegSpec for SeqLpData_SPEC {
    type DataType = u32;
}

#[doc = "SAR Sequencer Low Power Data (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type SeqLpData = crate::RegValueT<SeqLpData_SPEC>;

impl SeqLpData {
    #[doc = "LP Channel Enable"]
    #[inline(always)]
    pub fn lp_chan_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SeqLpData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_1(
        self,
    ) -> crate::common::RegisterField<1, 0x7ff, 1, 0, u16, u16, SeqLpData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<1,0x7ff,1,0,u16,u16,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "LP Channel Select"]
    #[inline(always)]
    pub fn chan_sel(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xf,
        1,
        0,
        seq_lp_data::ChanSel,
        seq_lp_data::ChanSel,
        SeqLpData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xf,
            1,
            0,
            seq_lp_data::ChanSel,
            seq_lp_data::ChanSel,
            SeqLpData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, SeqLpData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sample Time Select.  Choose from 1 of 4 available Sample Times for the static config"]
    #[inline(always)]
    pub fn sample_time_sel(
        self,
    ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, SeqLpData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<20,0x3,1,0,u8,u8,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Sample Time Enable.  If this bit is set, then the start of conversion for this SAR table entry will be delayed by the sample time pointed to in SAMPLE_TIME_SEL"]
    #[inline(always)]
    pub fn sample_time_en(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, SeqLpData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Trigger Sample Time Enable.  \n\nThis field must always remain 0.  \n\nFor risk mitigation purposes only: this bit only applies to the first SAR table entry pointed to by the Autonomous Controller on a trigger if additional  sample time is required.  When this bit is set, the sample time on this first triggered table entry is SAR_STA_CFG.TR_SAMPLE_TIME.LP_SAMPLE_TIME.  This only applies to when the table entry is first triggered.  In continuous mode, when this table entry is executed again, the SAMPLE_TIME_EN/SAMPLE_TIME_SEL will be used."]
    #[inline(always)]
    pub fn tr_sample_time_en(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, SeqLpData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Averaging Count for channels that have averaging enabled (AVG_EN). A channel will be sampled and accumulated (1<<(AVG_CNT+1)) = \\[2..256\\] times.\n\nIf SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.AVG_SHIFT for an enabled channel is set, the accumulated samples are right shifted based on the value of  SAR_STA_CFG.CTRL.SHIFT_MODE:\nSAR_STA_CFG.CTRL.SHIFT_MODE=TWELVE: After the last accumulation, the result is shifted back to 12 bits\nSAR_STA_CFG.CTRL.SHIFT_MODE=SIXTEEN: After the last accumulation, if avg_cnt >=32 the result will be shifted back to 16-bits, if avg_cnt < 32, no shift will be done as the result already is guaranteed to fit in 16 bits."]
    #[inline(always)]
    pub fn avg_cnt(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, SeqLpData_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Average Enable\n\nThis field is ignored if SAR_STA_CFG.CTRL.AVG_MODE=DISABLED.  \n\nThis field applies to all enabled channels (HS_GPIO_CHAN_EN and HS_MUX_CHAN_EN_SEL).\n\n0 = averaging disabled\n\n1 = averaging enabled\n\nIf SAR_STA_CFG.CTRL.AVG_MODE=ACCUNDUMP, the enabled channels will be sampled, converted, and accumulated back to back (amount set by AVG_CNT).  After AVG_CNT times, the accumulated results for each enabled channels are optionally shifted (set by SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.AVG_SHIFT and SAR_STA_CFG.CTRL.SHIFT_MODE).\n\nIf SAR_STA_CFG.CTRL.AVG_MODE=INTERLEAVED, the enabled channels will be sampled, converted, and accumulated once per scan (amount set by AVG_CNT).  After AVG_CNT scans, the accumulated results for each enabled channels are optionally shifted (set by SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.AVG_SHIFT and SAR_STA_CFG.CTRL.SHIFT_MODE).\n\nRequirements for using interleaved averaging:\n\n1.  The Entry Address state must have AVG_EN set.\n2.  The same value for AVG_CNT must be used across all states with AVG_EN set.\n3.  The AC cannot trigger the ADC with different multiple Entry Addresses (scans).\n4.  The SAR generates a SAR_DONE status at the end of every scan (unless confgured for continuous operation at which point only a SAR_EOS is generated), regardless of the value of AVG_CNT.  If all channels in the scan are averaged, the AC can poll the SAR_RESULT or any of the SAR_(FIR)_FIFO_DONE triggers to determine when the averaged results are available.  If only a subset of channels are averaged in a scan, it is up to the AC to count the number of scans to determine when the averaged results are available."]
    #[inline(always)]
    pub fn avg_en(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, SeqLpData_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,SeqLpData_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Real Time Calibration Request.  \n\nThis signals the ADC to initiate a real-time calibration process during an ADC scan."]
    #[inline(always)]
    pub fn calibrate(
        self,
    ) -> crate::common::RegisterField<
        28,
        0x3,
        1,
        0,
        seq_lp_data::Calibrate,
        seq_lp_data::Calibrate,
        SeqLpData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            28,
            0x3,
            1,
            0,
            seq_lp_data::Calibrate,
            seq_lp_data::Calibrate,
            SeqLpData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Next Addr Field"]
    #[inline(always)]
    pub fn next_action(
        self,
    ) -> crate::common::RegisterField<
        30,
        0x3,
        1,
        0,
        seq_lp_data::NextAction,
        seq_lp_data::NextAction,
        SeqLpData_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            30,
            0x3,
            1,
            0,
            seq_lp_data::NextAction,
            seq_lp_data::NextAction,
            SeqLpData_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SeqLpData {
    #[inline(always)]
    fn default() -> SeqLpData {
        <crate::RegValueT<SeqLpData_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod seq_lp_data {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct ChanSel_SPEC;
    pub type ChanSel = crate::EnumBitfieldStruct<u8, ChanSel_SPEC>;
    impl ChanSel {
        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG0"]
        pub const MUX_CHANNEL_0: Self = Self::new(0);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG1"]
        pub const MUX_CHANNEL_1: Self = Self::new(1);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG2"]
        pub const MUX_CHANNEL_2: Self = Self::new(2);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG3"]
        pub const MUX_CHANNEL_3: Self = Self::new(3);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG4"]
        pub const MUX_CHANNEL_4: Self = Self::new(4);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG5"]
        pub const MUX_CHANNEL_5: Self = Self::new(5);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG6"]
        pub const MUX_CHANNEL_6: Self = Self::new(6);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG7"]
        pub const MUX_CHANNEL_7: Self = Self::new(7);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG8"]
        pub const MUX_CHANNEL_8: Self = Self::new(8);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG9"]
        pub const MUX_CHANNEL_9: Self = Self::new(9);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG10"]
        pub const MUX_CHANNEL_10: Self = Self::new(10);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG11"]
        pub const MUX_CHANNEL_11: Self = Self::new(11);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG12"]
        pub const MUX_CHANNEL_12: Self = Self::new(12);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG13"]
        pub const MUX_CHANNEL_13: Self = Self::new(13);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG14"]
        pub const MUX_CHANNEL_14: Self = Self::new(14);

        #[doc = "mux configured by settings in SAR_STA_CFG.MUX_CHAN_CFG15"]
        pub const MUX_CHANNEL_15: Self = Self::new(15);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Calibrate_SPEC;
    pub type Calibrate = crate::EnumBitfieldStruct<u8, Calibrate_SPEC>;
    impl Calibrate {
        #[doc = "Calibration Disabled"]
        pub const DISABLED: Self = Self::new(0);

        #[doc = "Calibrate both Offset and Linearity"]
        pub const OFFSET_AND_LINEARITY: Self = Self::new(1);

        #[doc = "Callibrate Offset only"]
        pub const OFFSET: Self = Self::new(2);

        #[doc = "Callibrate Linearity only"]
        pub const LINEARITY: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct NextAction_SPEC;
    pub type NextAction = crate::EnumBitfieldStruct<u8, NextAction_SPEC>;
    impl NextAction {
        #[doc = "assert SAR_DONE and SAR_EOS condition and go to idle.  This action is used to indicate the end of a scan."]
        pub const STOP: Self = Self::new(0);

        #[doc = "assert SAR_EOS condition and jump to Entry Addr.  This action is used for continuous operation.  In continuous operation, disabling the SAR (AC.SAR_EN=0) is the only mechanism available to cease SAR operation (without disabling the entire AC)."]
        pub const GO_TO_ENTRY_ADDR: Self = Self::new(1);

        #[doc = "Go to next addr.  This action is used to continue to a next state in a given scan."]
        pub const GO_TO_NEXT: Self = Self::new(2);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(3);
    }
}

#[doc = "SAR static configuration registers"]
#[non_exhaustive]
pub struct _Sta;

#[doc = "SAR static configuration registers"]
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

    #[doc = "SAR Control register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<sta::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "FIR Configuration register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn fir_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::FirCfg_SPEC, crate::common::RW>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8usize))
        }
    }

    #[doc = "SAR Trigger Sample Time (Risk Mitigation Only)"]
    #[inline(always)]
    pub const fn tr_sample_time(
        &self,
    ) -> &'static crate::common::Reg<sta::TrSampleTime_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::TrSampleTime_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Sample control register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn sample_time(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::SampleTime_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x20usize))
        }
    }

    #[doc = "High Speed GPIO Channel configuration register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn gpio_chan_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::GpioChanCfg_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x30usize))
        }
    }

    #[doc = "High Speed / Low Power Muxed Channel configuration register (Channel 0 routing is used for default routing (i.e. when the SAR gets enabled) (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn mux_chan_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::MuxChanCfg_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x50usize))
        }
    }

    #[doc = "Global range detect mode register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn status_cfg(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::StatusCfg_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x90usize))
        }
    }

    #[doc = "Global range detect low value register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn status_range_low(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::StatusRangeLow_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xa0usize))
        }
    }

    #[doc = "Global range detect high value register (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn status_range_high(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::StatusRangeHigh_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xb0usize))
        }
    }

    #[doc = "High Speed GPIO Channel result register"]
    #[inline(always)]
    pub const fn gpio_chan_result(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::GpioChanResult_SPEC, crate::common::R>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xc0usize))
        }
    }

    #[doc = "High Speed / Low Power Muxed Channel result register"]
    #[inline(always)]
    pub const fn mux_chan_result(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::MuxChanResult_SPEC, crate::common::R>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xe0usize))
        }
    }

    #[doc = "FIR result register"]
    #[inline(always)]
    pub const fn fir_result(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::FirResult_SPEC, crate::common::R>,
        2,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x120usize))
        }
    }

    #[doc = "Channel result mask (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn chan_result_mask(
        &self,
    ) -> &'static crate::common::Reg<sta::ChanResultMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::ChanResultMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(304usize),
            )
        }
    }

    #[doc = "FIR result mask (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn fir_result_mask(
        &self,
    ) -> &'static crate::common::Reg<sta::FirResultMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::FirResultMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(308usize),
            )
        }
    }

    #[doc = "Channel result register status"]
    #[inline(always)]
    pub const fn chan_result_updated(
        &self,
    ) -> &'static crate::common::Reg<sta::ChanResultUpdated_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::ChanResultUpdated_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(312usize),
            )
        }
    }

    #[doc = "FIR result register status"]
    #[inline(always)]
    pub const fn fir_result_updated(
        &self,
    ) -> &'static crate::common::Reg<sta::FirResultUpdated_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::FirResultUpdated_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(316usize),
            )
        }
    }

    #[doc = "SAR status register"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<sta::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<sta::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(320usize),
            )
        }
    }

    #[doc = "Range status register"]
    #[inline(always)]
    pub const fn range_status(
        &self,
    ) -> &'static crate::common::Reg<sta::RangeStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::RangeStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(324usize),
            )
        }
    }

    #[doc = "Channel correction coefficients (only accessible if ACTRLR.STATUS.MODE=0)"]
    #[inline(always)]
    pub const fn chan_coeff(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::ChanCoeff_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x150usize))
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

    #[doc = "SAR Control register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "ADC Core VREF selection"]
        #[inline(always)]
        pub fn hs_vref_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            ctrl::HsVrefSel,
            ctrl::HsVrefSel,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                ctrl::HsVrefSel,
                ctrl::HsVrefSel,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "See HS_VREF_SEL"]
        #[inline(always)]
        pub fn lp_vref_sel(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Ctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Low Power Differential Enable\n\nThis field is only used for LP mode and is applied to all Mux Channels."]
        #[inline(always)]
        pub fn lp_differential_en(
            self,
        ) -> crate::common::RegisterField<
            7,
            0x1,
            1,
            0,
            ctrl::LpDifferentialEn,
            ctrl::LpDifferentialEn,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                7,
                0x1,
                1,
                0,
                ctrl::LpDifferentialEn,
                ctrl::LpDifferentialEn,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Buffer zero power level"]
        #[inline(always)]
        pub fn buf0_pwr_mode(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            ctrl::Buf0PwrMode,
            ctrl::Buf0PwrMode,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                ctrl::Buf0PwrMode,
                ctrl::Buf0PwrMode,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Output buffer power level: see description of BUF0_PWR_MODE"]
        #[inline(always)]
        pub fn buf1_pwr_mode(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Ctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Averaging mode applied to all channels in a scan where averaging is enabled"]
        #[inline(always)]
        pub fn avg_mode(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3,
            1,
            0,
            ctrl::AvgMode,
            ctrl::AvgMode,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x3,
                1,
                0,
                ctrl::AvgMode,
                ctrl::AvgMode,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Startup calibration request\n\nThis field is used to request a calibration process whenever the SAR is powered up (i.e. when AC.SAR.EN toggles from 0 to 1)."]
        #[inline(always)]
        pub fn startup_cal_en(
            self,
        ) -> crate::common::RegisterField<
            18,
            0x3,
            1,
            0,
            ctrl::StartupCalEn,
            ctrl::StartupCalEn,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                18,
                0x3,
                1,
                0,
                ctrl::StartupCalEn,
                ctrl::StartupCalEn,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Channel Number Identifier Enable"]
        #[inline(always)]
        pub fn chan_id_en(
            self,
        ) -> crate::common::RegisterField<
            20,
            0x1,
            1,
            0,
            ctrl::ChanIdEn,
            ctrl::ChanIdEn,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                20,
                0x1,
                1,
                0,
                ctrl::ChanIdEn,
                ctrl::ChanIdEn,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "If GPIO(MUX)_CHAN_CFG.AVG_SHIFT is enabled for a given channel, shift the result to support 12 or 16-bit resolutions.  This field does not impact FIR outputs."]
        #[inline(always)]
        pub fn shift_mode(
            self,
        ) -> crate::common::RegisterField<
            21,
            0x1,
            1,
            0,
            ctrl::ShiftMode,
            ctrl::ShiftMode,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                21,
                0x1,
                1,
                0,
                ctrl::ShiftMode,
                ctrl::ShiftMode,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Request to disable Channel Buffer after sampling is done and SAR Macro after conversion is done. (Valid only in LP mode)."]
        #[inline(always)]
        pub fn lp_sar_pwr_mode(
            self,
        ) -> crate::common::RegisterField<
            22,
            0x3,
            1,
            0,
            ctrl::LpSarPwrMode,
            ctrl::LpSarPwrMode,
            Ctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                22,
                0x3,
                1,
                0,
                ctrl::LpSarPwrMode,
                ctrl::LpSarPwrMode,
                Ctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Ctrl {
        #[inline(always)]
        fn default() -> Ctrl {
            <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(128)
        }
    }
    pub mod ctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct HsVrefSel_SPEC;
        pub type HsVrefSel = crate::EnumBitfieldStruct<u8, HsVrefSel_SPEC>;
        impl HsVrefSel {
            #[doc = "VREF set to VDDA.  The internal reference buffer is off, and an external capacitor is not used."]
            pub const VDDA: Self = Self::new(0);

            #[doc = "VREF set to external reference (provided through GPIO).  The internal reference buffer is off, and an external capacitor is optional."]
            pub const VREF_EXT: Self = Self::new(1);

            #[doc = "VREF set to internal bandgap reference.  The internal reference buffer is on, and an external capacitor is mandatory for HS mode and optional for LP mode."]
            pub const VBGR: Self = Self::new(2);

            #[doc = "VREF set to internal VDDA divider (VDDA/2).  The internal reference buffer is on, and an external capacitor is not mandatory for HS mode and optional for LP mode."]
            pub const VDDA_BY_2: Self = Self::new(3);

            #[doc = "VREF set to internal PRB Reference 0.  The internal reference buffer is on, and an external capacitor is mandatory for both HS and LP modes."]
            pub const PRB_VREF_0: Self = Self::new(4);

            #[doc = "VREF set to internal PRB Reference 0.  The internal reference buffer is on, and an external capacitor is mandatory for both HS and LP modes."]
            pub const PRB_VREF_1: Self = Self::new(5);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct LpDifferentialEn_SPEC;
        pub type LpDifferentialEn = crate::EnumBitfieldStruct<u8, LpDifferentialEn_SPEC>;
        impl LpDifferentialEn {
            #[doc = "Single ended operation (MUX_CHAN_CFG\\[X\\].NEG_PIN_SEL and MUX_CHAN_CFG\\[X\\].NEG_COEFF_SEL are ignored)"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Differential operation MUX_CHAN_CFG\\[X\\].NEG_PIN_SEL and MUX_CHAN_CFG\\[X\\].NEG_COEFF_SEL are used."]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Buf0PwrMode_SPEC;
        pub type Buf0PwrMode = crate::EnumBitfieldStruct<u8, Buf0PwrMode_SPEC>;
        impl Buf0PwrMode {
            #[doc = "Off"]
            pub const OFF: Self = Self::new(0);

            #[doc = "Buffer quiscent current of 15uA, input common mode of 0.2V to VDDA-1V, gain bandwidth 30kHz"]
            pub const ULTRA_LOW: Self = Self::new(1);

            #[doc = "Buffer quiscent current of 35uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth 30kHz"]
            pub const ULTRA_LOW_RAIL: Self = Self::new(2);

            #[doc = "Do Not Use"]
            pub const LOW: Self = Self::new(3);

            #[doc = "Buffer quiscent current of 150uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth 350kHz"]
            pub const LOW_RAIL: Self = Self::new(4);

            #[doc = "Do Not Use"]
            pub const MEDIUM: Self = Self::new(5);

            #[doc = "Buffer quiscent current of 200uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth 700kHz"]
            pub const MEDIUM_RAIL: Self = Self::new(6);

            #[doc = "Do Not Use"]
            pub const HIGH: Self = Self::new(7);

            #[doc = "Buffer quiscent current of 600uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth 1.75MHz"]
            pub const HIGH_RAIL: Self = Self::new(8);

            #[doc = "Do Not Use"]
            pub const ULTRA_HIGH: Self = Self::new(9);

            #[doc = "Buffer quiscent current of 800uA, input common mode of 0.2V to VDDA-0.2V, gain bandwidth 2.8MHz"]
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
        pub struct AvgMode_SPEC;
        pub type AvgMode = crate::EnumBitfieldStruct<u8, AvgMode_SPEC>;
        impl AvgMode {
            #[doc = "Disabled"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Accumulate and Dump (1st order accumulate and dump filter): enabled channels for a given SEQ_HS(LP)_DATA state with AVG_EN set will be accumulated back to back and optionally shifted (if GPIO(MUX)_CHAN_CFG.SHIFT_EN is set).  The number of accumulations is set by SEQ_HS(LP)_DATA.AVG_CNT."]
            pub const ACCUNDUMP: Self = Self::new(1);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct StartupCalEn_SPEC;
        pub type StartupCalEn = crate::EnumBitfieldStruct<u8, StartupCalEn_SPEC>;
        impl StartupCalEn {
            #[doc = "Startup calibration Disabled"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "calibrate both Offset and Linearity"]
            pub const OFFSET_AND_LINEARITY: Self = Self::new(1);

            #[doc = "callibrate Offset only"]
            pub const OFFSET: Self = Self::new(2);

            #[doc = "callibrate Linearity only"]
            pub const LINEARITY: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct ChanIdEn_SPEC;
        pub type ChanIdEn = crate::EnumBitfieldStruct<u8, ChanIdEn_SPEC>;
        impl ChanIdEn {
            #[doc = "Data stored in FIFO (selected by GPIO_CHAN_CFG.FIFO_SEL or MUX_CHAN_CFG.FIFO_SEL) does not include Channel Number Identifier. FIFO data is SAR result sign extended to 32-bits."]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Data stored in FIFO (selected by GPIO_CHAN_CFG.FIFO_SEL ot MUX_CHAN_CFG.FIFO_SEL) does include Channel Number Identifier.  MSB of FIFO data (\\[31:24\\]) is defined as follows:"]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct ShiftMode_SPEC;
        pub type ShiftMode = crate::EnumBitfieldStruct<u8, ShiftMode_SPEC>;
        impl ShiftMode {
            #[doc = "TWELVE: After the last accumulation, the result is shifted back to 12 bits"]
            pub const TWELVE: Self = Self::new(0);

            #[doc = "SIXTEEN: After the last accumulation, if SEQ_HS(LP)_DATA.AVG_CNT >=32 the result will be shifted back to 16-bits, if SEQ_HS(LP)_DATA.AVG_CNT < 32, no shift will be done as the result already is guaranteed to fit in 16 bits."]
            pub const SIXTEEN: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct LpSarPwrMode_SPEC;
        pub type LpSarPwrMode = crate::EnumBitfieldStruct<u8, LpSarPwrMode_SPEC>;
        impl LpSarPwrMode {
            #[doc = "Buffer and Core are not disabled"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Disable both Buffer and Core"]
            pub const BUFFER_AND_CORE: Self = Self::new(1);

            #[doc = "Disable Buffer only"]
            pub const BUFFER: Self = Self::new(2);

            #[doc = "Disable Core only"]
            pub const CORE: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FirCfg_SPEC;
    impl crate::sealed::RegSpec for FirCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "FIR Configuration register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type FirCfg = crate::RegValueT<FirCfg_SPEC>;

    impl FirCfg {
        #[doc = "Channel selection for FIR input\n\nThe FIR input data is the final output of the selected channel (i.e. if a channel is configured for averaging, the FIR will only receive the final averaged value (no intermediate accumulated values are sent to the FIR))."]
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

        #[doc = "FIR Tap Select \nFIR Tap Select = TAP_SEL+1, range 1..64"]
        #[inline(always)]
        pub fn tap_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x3f, 1, 0, u8, u8, FirCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3f,1,0,u8,u8,FirCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FIR Shift Select\n\nShift the FIR output right by the number in this field"]
        #[inline(always)]
        pub fn shift_sel(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, FirCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,FirCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Wait for TAP_SEL number before outputing the first valid data"]
        #[inline(always)]
        pub fn wait_tap_init(
            self,
        ) -> crate::common::RegisterField<
            20,
            0x1,
            1,
            0,
            fir_cfg::WaitTapInit,
            fir_cfg::WaitTapInit,
            FirCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                20,
                0x1,
                1,
                0,
                fir_cfg::WaitTapInit,
                fir_cfg::WaitTapInit,
                FirCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Status selections."]
        #[inline(always)]
        pub fn status_sel(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            fir_cfg::StatusSel,
            fir_cfg::StatusSel,
            FirCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                fir_cfg::StatusSel,
                fir_cfg::StatusSel,
                FirCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIFO selections.  Select 1 of the 8 for FIFO data storage\n\nThe FIFO must be configured to support the number of desired FIFOs (LPPASS_MMIO.FIFO_STA_CFG.CFG.SEL)"]
        #[inline(always)]
        pub fn fifo_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0xf,
            1,
            0,
            fir_cfg::FifoSel,
            fir_cfg::FifoSel,
            FirCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0xf,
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
            <crate::RegValueT<FirCfg_SPEC> as RegisterValue<_>>::new(1048576)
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
            pub const GPIO_CHANNEL_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const GPIO_CHANNEL_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_0: Self = Self::new(9);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_1: Self = Self::new(10);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_2: Self = Self::new(11);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_3: Self = Self::new(12);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_4: Self = Self::new(13);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_5: Self = Self::new(14);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_6: Self = Self::new(15);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_7: Self = Self::new(16);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_8: Self = Self::new(17);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_9: Self = Self::new(18);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_10: Self = Self::new(19);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_11: Self = Self::new(20);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_12: Self = Self::new(21);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_13: Self = Self::new(22);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_14: Self = Self::new(23);

            #[doc = "N/A"]
            pub const MUX_CHANNEL_15: Self = Self::new(24);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(25);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(26);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(27);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(28);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(29);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(30);

            #[doc = "N/A"]
            pub const RSVD_6: Self = Self::new(31);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct WaitTapInit_SPEC;
        pub type WaitTapInit = crate::EnumBitfieldStruct<u8, WaitTapInit_SPEC>;
        impl WaitTapInit {
            #[doc = "The FIR will produce a SAR_FIR0(1)_DONE trigger after every update (regardless of the number of filled taps)"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "The FIR will wait for TAP_SEL+1 locations to be filled prior to producing a SAR_FIR0(1)_DONE trigger."]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct StatusSel_SPEC;
        pub type StatusSel = crate::EnumBitfieldStruct<u8, StatusSel_SPEC>;
        impl StatusSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(5);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(7);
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

            #[doc = "N/A"]
            pub const FIFO_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const FIFO_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const FIFO_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const FIFO_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(9);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_6: Self = Self::new(15);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrSampleTime_SPEC;
    impl crate::sealed::RegSpec for TrSampleTime_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR Trigger Sample Time (Risk Mitigation Only)"]
    pub type TrSampleTime = crate::RegValueT<TrSampleTime_SPEC>;

    impl TrSampleTime {
        #[doc = "High Speed (HS) Trigger Sample Time\n\nThis field is for risk mitigation purposes only.\n\nThis field is only applicable if TR_SAMPLE_TIME_EN is set by the Entry Address pointed to by the Autonomous Controller. HS_TR_SAMPLE_TIME sets the number of HS clock cycles to allow for sampling of the first address (Entry Address) of a scan.\n\nEntry Address Sample Time  = HS_TR_SAMPLE_TIME+1, range 1..1024"]
        #[inline(always)]
        pub fn hs_tr_sample_time(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            TrSampleTime_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3ff,
                1,
                0,
                u16,
                u16,
                TrSampleTime_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Low Power (LP) Trigger Sample Time\n\nThis field is for risk mitigation purposes only.\n\nThis field is only applicable if TR_SAMPLE_TIME_EN is set by the Entry Address pointed to by the Autonomous Controller. LP_TR_SAMPLE_TIME sets the number of LP clock cycles to allow for sampling.\n\nEntry Address Sample Time  = LP_TR_SAMPLE_TIME+1, range 1..1024"]
        #[inline(always)]
        pub fn lp_tr_sample_time(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3ff,
            1,
            0,
            u16,
            u16,
            TrSampleTime_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x3ff,
                1,
                0,
                u16,
                u16,
                TrSampleTime_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TrSampleTime {
        #[inline(always)]
        fn default() -> TrSampleTime {
            <crate::RegValueT<TrSampleTime_SPEC> as RegisterValue<_>>::new(327711)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SampleTime_SPEC;
    impl crate::sealed::RegSpec for SampleTime_SPEC {
        type DataType = u32;
    }

    #[doc = "Sample control register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type SampleTime = crate::RegValueT<SampleTime_SPEC>;

    impl SampleTime {
        #[doc = "Sample time (aperture) in HS clock cycles (nominally 80MHz). \nSample time = SAMPLE_TIME+1, range 1..1024"]
        #[inline(always)]
        pub fn hs_sample_time(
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

        #[doc = "Sample time (aperture) in LP clock cycles (4MHz). \nSample time = SAMPLE_TIME+1, range 1..1024"]
        #[inline(always)]
        pub fn lp_sample_time(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3ff,
            1,
            0,
            u16,
            u16,
            SampleTime_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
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
            <crate::RegValueT<SampleTime_SPEC> as RegisterValue<_>>::new(327711)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GpioChanCfg_SPEC;
    impl crate::sealed::RegSpec for GpioChanCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "High Speed GPIO Channel configuration register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type GpioChanCfg = crate::RegValueT<GpioChanCfg_SPEC>;

    impl GpioChanCfg {
        #[doc = "Positive Input Assignment"]
        #[inline(always)]
        pub fn pos_pin(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            gpio_chan_cfg::PosPin,
            gpio_chan_cfg::PosPin,
            GpioChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                gpio_chan_cfg::PosPin,
                gpio_chan_cfg::PosPin,
                GpioChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "High Speed Differential Enable"]
        #[inline(always)]
        pub fn hs_differential_en(
            self,
        ) -> crate::common::RegisterField<
            5,
            0x1,
            1,
            0,
            gpio_chan_cfg::HsDifferentialEn,
            gpio_chan_cfg::HsDifferentialEn,
            GpioChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                5,
                0x1,
                1,
                0,
                gpio_chan_cfg::HsDifferentialEn,
                gpio_chan_cfg::HsDifferentialEn,
                GpioChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Output data as a signed value"]
        #[inline(always)]
        pub fn signed(
            self,
        ) -> crate::common::RegisterField<
            6,
            0x1,
            1,
            0,
            gpio_chan_cfg::Signed,
            gpio_chan_cfg::Signed,
            GpioChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                6,
                0x1,
                1,
                0,
                gpio_chan_cfg::Signed,
                gpio_chan_cfg::Signed,
                GpioChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Positive Input Coefficient Select"]
        #[inline(always)]
        pub fn pos_coeff_sel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            gpio_chan_cfg::PosCoeffSel,
            gpio_chan_cfg::PosCoeffSel,
            GpioChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                gpio_chan_cfg::PosCoeffSel,
                gpio_chan_cfg::PosCoeffSel,
                GpioChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Negative Input Assignment see POS_PIN\nValid only in HS mode & HS_DIFFERENTIAL_EN enabled"]
        #[inline(always)]
        pub fn neg_pin(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, GpioChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,GpioChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Average Shift Enable\n\nThis field is only valid if the following conditions are met:\n\nAveraging is configured for accumulate and dump or interleaved: CTRL.AVG_MODE=1,2\nAveraging is enabled for particular state in the sequence table: SEQ_HS_DATA.AVG_EN=1\n\nThe amount of shifting is set by CTRL.SHIFT_MODE."]
        #[inline(always)]
        pub fn avg_shift(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, GpioChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<19,1,0,GpioChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See POS_COEFF_SEL\nValid only in HS mode & HS_DIFFERENTIAL_EN enabled"]
        #[inline(always)]
        pub fn neg_coeff_sel(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, GpioChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,GpioChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Status selections."]
        #[inline(always)]
        pub fn status_sel(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            gpio_chan_cfg::StatusSel,
            gpio_chan_cfg::StatusSel,
            GpioChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                gpio_chan_cfg::StatusSel,
                gpio_chan_cfg::StatusSel,
                GpioChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIFO selections.  Select 1 of the 8 for FIFO data storage\n\nThe FIFO must be configured to support the number of desired FIFOs (LPPASS_MMIO.FIFO_STA_CFG.CFG.SEL)"]
        #[inline(always)]
        pub fn fifo_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0xf,
            1,
            0,
            gpio_chan_cfg::FifoSel,
            gpio_chan_cfg::FifoSel,
            GpioChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0xf,
                1,
                0,
                gpio_chan_cfg::FifoSel,
                gpio_chan_cfg::FifoSel,
                GpioChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for GpioChanCfg {
        #[inline(always)]
        fn default() -> GpioChanCfg {
            <crate::RegValueT<GpioChanCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod gpio_chan_cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PosPin_SPEC;
        pub type PosPin = crate::EnumBitfieldStruct<u8, PosPin_SPEC>;
        impl PosPin {
            #[doc = "SAR/PTC GPIO Pin 0.  See product datasheet for specific pin number."]
            pub const P_0: Self = Self::new(0);

            #[doc = "SAR/PTC GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const P_1: Self = Self::new(1);

            #[doc = "SAR/PTC GPIO Pin 2.  See product datasheet for specific pin number."]
            pub const P_2: Self = Self::new(2);

            #[doc = "SAR/PTC GPIO Pin 3.  See product datasheet for specific pin number."]
            pub const P_3: Self = Self::new(3);

            #[doc = "SAR/PTC GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const P_4: Self = Self::new(4);

            #[doc = "SAR/PTC GPIO Pin 5.  See product datasheet for specific pin number."]
            pub const P_5: Self = Self::new(5);

            #[doc = "SAR/PTC GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const P_6: Self = Self::new(6);

            #[doc = "SAR/PTC GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const P_7: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct HsDifferentialEn_SPEC;
        pub type HsDifferentialEn = crate::EnumBitfieldStruct<u8, HsDifferentialEn_SPEC>;
        impl HsDifferentialEn {
            #[doc = "Channel configured for single ended operation (NEG_PIN_SEL and NEG_COEFF_SEL are ignored)"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Channel configured for pseudo differential operation (NEG_PIN_SEL and NEG_COEFF_SEL are used)"]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Signed_SPEC;
        pub type Signed = crate::EnumBitfieldStruct<u8, Signed_SPEC>;
        impl Signed {
            #[doc = "Default: result data is unsigned (zero extended if needed)"]
            pub const UNSIGNED: Self = Self::new(0);

            #[doc = "result data is signed (sign extended if needed)"]
            pub const SIGNED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PosCoeffSel_SPEC;
        pub type PosCoeffSel = crate::EnumBitfieldStruct<u8, PosCoeffSel_SPEC>;
        impl PosCoeffSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const CHAN_COEFF_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const CHAN_COEFF_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const CHAN_COEFF_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const CHAN_COEFF_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const CHAN_COEFF_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const CHAN_COEFF_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const CHAN_COEFF_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const CHAN_COEFF_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(9);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_6: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct StatusSel_SPEC;
        pub type StatusSel = crate::EnumBitfieldStruct<u8, StatusSel_SPEC>;
        impl StatusSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(5);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(7);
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

            #[doc = "N/A"]
            pub const FIFO_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const FIFO_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const FIFO_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const FIFO_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(9);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_6: Self = Self::new(15);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MuxChanCfg_SPEC;
    impl crate::sealed::RegSpec for MuxChanCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "High Speed / Low Power Muxed Channel configuration register (Channel 0 routing is used for default routing (i.e. when the SAR gets enabled) (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type MuxChanCfg = crate::RegValueT<MuxChanCfg_SPEC>;

    impl MuxChanCfg {
        #[doc = "Positive Mux Select"]
        #[inline(always)]
        pub fn pos_mux_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1f,
            1,
            0,
            mux_chan_cfg::PosMuxSel,
            mux_chan_cfg::PosMuxSel,
            MuxChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1f,
                1,
                0,
                mux_chan_cfg::PosMuxSel,
                mux_chan_cfg::PosMuxSel,
                MuxChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Output data as a signed value"]
        #[inline(always)]
        pub fn signed(
            self,
        ) -> crate::common::RegisterField<
            6,
            0x1,
            1,
            0,
            mux_chan_cfg::Signed,
            mux_chan_cfg::Signed,
            MuxChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                6,
                0x1,
                1,
                0,
                mux_chan_cfg::Signed,
                mux_chan_cfg::Signed,
                MuxChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Positive Input Coefficient Select"]
        #[inline(always)]
        pub fn pos_coeff_sel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xf,
            1,
            0,
            mux_chan_cfg::PosCoeffSel,
            mux_chan_cfg::PosCoeffSel,
            MuxChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                mux_chan_cfg::PosCoeffSel,
                mux_chan_cfg::PosCoeffSel,
                MuxChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Negative Mux Select\nSee POS_MUX_SEL.\nValid only in LP mode and when SEQ_HS_DATA.MUX0_PSEUDO_DIFF enabled in HS mode"]
        #[inline(always)]
        pub fn neg_mux_sel(
            self,
        ) -> crate::common::RegisterField<12, 0x1f, 1, 0, u8, u8, MuxChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x1f,1,0,u8,u8,MuxChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Channel Buffer bypass"]
        #[inline(always)]
        pub fn buf_bypass(
            self,
        ) -> crate::common::RegisterField<
            18,
            0x1,
            1,
            0,
            mux_chan_cfg::BufBypass,
            mux_chan_cfg::BufBypass,
            MuxChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                18,
                0x1,
                1,
                0,
                mux_chan_cfg::BufBypass,
                mux_chan_cfg::BufBypass,
                MuxChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Average Shift Enable\n\nThis field is only valid if the following conditions are met:\n\nAveraging is configured for accumulate and dump or interleaved: CTRL.AVG_MODE=1,2\nAveraging is enabled for particular state in the sequence table: SEQ_HS(LP)_DATA.AVG_EN=1\n\nThe amount of shifting is set by CTRL.SHIFT_MODE."]
        #[inline(always)]
        pub fn avg_shift(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MuxChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<19,1,0,MuxChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "See POS_COEFF_SEL.\nValid only when SEQ_HS_DATA.MUX0_PSEUDO_DIFF enabled in HS mode"]
        #[inline(always)]
        pub fn neg_coeff_sel(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, MuxChanCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,MuxChanCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Status selections"]
        #[inline(always)]
        pub fn status_sel(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            mux_chan_cfg::StatusSel,
            mux_chan_cfg::StatusSel,
            MuxChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                mux_chan_cfg::StatusSel,
                mux_chan_cfg::StatusSel,
                MuxChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "FIFO selections.  Select 1 of the 8 for FIFO data storage\n\nThe FIFO must be configured to support the number of desired FIFOs (LPPASS_MMIO.FIFO_STA_CFG.CFG.SEL)"]
        #[inline(always)]
        pub fn fifo_sel(
            self,
        ) -> crate::common::RegisterField<
            28,
            0xf,
            1,
            0,
            mux_chan_cfg::FifoSel,
            mux_chan_cfg::FifoSel,
            MuxChanCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0xf,
                1,
                0,
                mux_chan_cfg::FifoSel,
                mux_chan_cfg::FifoSel,
                MuxChanCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MuxChanCfg {
        #[inline(always)]
        fn default() -> MuxChanCfg {
            <crate::RegValueT<MuxChanCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod mux_chan_cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PosMuxSel_SPEC;
        pub type PosMuxSel = crate::EnumBitfieldStruct<u8, PosMuxSel_SPEC>;
        impl PosMuxSel {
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

            #[doc = "Temperature Sensor"]
            pub const TEMP_SENSOR: Self = Self::new(14);

            #[doc = "SAR/PTC GPIO Pin 0.  See product datasheet for specific pin number."]
            pub const GPIO_0: Self = Self::new(15);

            #[doc = "SAR/PTC GPIO Pin 1.  See product datasheet for specific pin number."]
            pub const GPIO_1: Self = Self::new(16);

            #[doc = "SAR/PTC GPIO Pin 2.  See product datasheet for specific pin number."]
            pub const GPIO_2: Self = Self::new(17);

            #[doc = "SAR/PTC GPIO Pin 3.  See product datasheet for specific pin number."]
            pub const GPIO_3: Self = Self::new(18);

            #[doc = "SAR/PTC GPIO Pin 4.  See product datasheet for specific pin number."]
            pub const GPIO_4: Self = Self::new(19);

            #[doc = "SAR/PTC GPIO Pin 5.  See product datasheet for specific pin number."]
            pub const GPIO_5: Self = Self::new(20);

            #[doc = "SAR/PTC GPIO Pin 6.  See product datasheet for specific pin number."]
            pub const GPIO_6: Self = Self::new(21);

            #[doc = "SAR/PTC GPIO Pin 7.  See product datasheet for specific pin number."]
            pub const GPIO_7: Self = Self::new(22);

            #[doc = "Do Not Use"]
            pub const AMUXBUS_A: Self = Self::new(23);

            #[doc = "Do Not Use"]
            pub const AMUXBUS_B: Self = Self::new(24);

            #[doc = "SAR Ground"]
            pub const VSSA_KELVIN: Self = Self::new(25);

            #[doc = "N/A"]
            pub const RESEREVED_0: Self = Self::new(26);

            #[doc = "N/A"]
            pub const RESEREVED_1: Self = Self::new(27);

            #[doc = "N/A"]
            pub const RESEREVED_2: Self = Self::new(28);

            #[doc = "N/A"]
            pub const RESEREVED_3: Self = Self::new(29);

            #[doc = "N/A"]
            pub const RESEREVED_4: Self = Self::new(30);

            #[doc = "N/A"]
            pub const RESEREVED_5: Self = Self::new(31);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Signed_SPEC;
        pub type Signed = crate::EnumBitfieldStruct<u8, Signed_SPEC>;
        impl Signed {
            #[doc = "Default: result data is unsigned (zero extended if needed)"]
            pub const UNSIGNED: Self = Self::new(0);

            #[doc = "result data is signed (sign extended if needed)"]
            pub const SIGNED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct PosCoeffSel_SPEC;
        pub type PosCoeffSel = crate::EnumBitfieldStruct<u8, PosCoeffSel_SPEC>;
        impl PosCoeffSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const CHAN_COEFF_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const CHAN_COEFF_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const CHAN_COEFF_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const CHAN_COEFF_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const CHAN_COEFF_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const CHAN_COEFF_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const CHAN_COEFF_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const CHAN_COEFF_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(9);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_6: Self = Self::new(15);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct BufBypass_SPEC;
        pub type BufBypass = crate::EnumBitfieldStruct<u8, BufBypass_SPEC>;
        impl BufBypass {
            #[doc = "Buffered bypass disabled"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "Buffered bypass enabled"]
            pub const ENABLED: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct StatusSel_SPEC;
        pub type StatusSel = crate::EnumBitfieldStruct<u8, StatusSel_SPEC>;
        impl StatusSel {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_0: Self = Self::new(1);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_1: Self = Self::new(2);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_2: Self = Self::new(3);

            #[doc = "N/A"]
            pub const STATUS_STRUCT_3: Self = Self::new(4);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(5);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(6);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(7);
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

            #[doc = "N/A"]
            pub const FIFO_4: Self = Self::new(5);

            #[doc = "N/A"]
            pub const FIFO_5: Self = Self::new(6);

            #[doc = "N/A"]
            pub const FIFO_6: Self = Self::new(7);

            #[doc = "N/A"]
            pub const FIFO_7: Self = Self::new(8);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(9);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(10);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(11);

            #[doc = "N/A"]
            pub const RSVD_3: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_4: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_5: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_6: Self = Self::new(15);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct StatusCfg_SPEC;
    impl crate::sealed::RegSpec for StatusCfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Global range detect mode register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type StatusCfg = crate::RegValueT<StatusCfg_SPEC>;

    impl StatusCfg {
        #[doc = "Range condition select."]
        #[inline(always)]
        pub fn range_cond(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            status_cfg::RangeCond,
            status_cfg::RangeCond,
            StatusCfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                status_cfg::RangeCond,
                status_cfg::RangeCond,
                StatusCfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for StatusCfg {
        #[inline(always)]
        fn default() -> StatusCfg {
            <crate::RegValueT<StatusCfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod status_cfg {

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
    pub struct StatusRangeLow_SPEC;
    impl crate::sealed::RegSpec for StatusRangeLow_SPEC {
        type DataType = u32;
    }

    #[doc = "Global range detect low value register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type StatusRangeLow = crate::RegValueT<StatusRangeLow_SPEC>;

    impl StatusRangeLow {
        #[doc = "Low threshold for range detect"]
        #[inline(always)]
        pub fn range_low(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            StatusRangeLow_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                StatusRangeLow_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for StatusRangeLow {
        #[inline(always)]
        fn default() -> StatusRangeLow {
            <crate::RegValueT<StatusRangeLow_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct StatusRangeHigh_SPEC;
    impl crate::sealed::RegSpec for StatusRangeHigh_SPEC {
        type DataType = u32;
    }

    #[doc = "Global range detect high value register (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type StatusRangeHigh = crate::RegValueT<StatusRangeHigh_SPEC>;

    impl StatusRangeHigh {
        #[doc = "High threshold for range detect"]
        #[inline(always)]
        pub fn range_high(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            StatusRangeHigh_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                StatusRangeHigh_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for StatusRangeHigh {
        #[inline(always)]
        fn default() -> StatusRangeHigh {
            <crate::RegValueT<StatusRangeHigh_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GpioChanResult_SPEC;
    impl crate::sealed::RegSpec for GpioChanResult_SPEC {
        type DataType = u32;
    }

    #[doc = "High Speed GPIO Channel result register"]
    pub type GpioChanResult = crate::RegValueT<GpioChanResult_SPEC>;

    impl GpioChanResult {
        #[doc = "SAR conversion channel result data of the channel. The data is written here if the corresponding bit in CHAN_RESULT_MASK.GPIO_CHAN_RESULT_MASK is set."]
        #[inline(always)]
        pub fn result(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            GpioChanResult_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                GpioChanResult_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for GpioChanResult {
        #[inline(always)]
        fn default() -> GpioChanResult {
            <crate::RegValueT<GpioChanResult_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MuxChanResult_SPEC;
    impl crate::sealed::RegSpec for MuxChanResult_SPEC {
        type DataType = u32;
    }

    #[doc = "High Speed / Low Power Muxed Channel result register"]
    pub type MuxChanResult = crate::RegValueT<MuxChanResult_SPEC>;

    impl MuxChanResult {
        #[doc = "SAR conversion channel result data of the channel. The data is written here if the corresponding bit in CHAN_RESULT_MASK.MUX_CHAN_RESULT_MASK is set."]
        #[inline(always)]
        pub fn result(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            MuxChanResult_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MuxChanResult_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MuxChanResult {
        #[inline(always)]
        fn default() -> MuxChanResult {
            <crate::RegValueT<MuxChanResult_SPEC> as RegisterValue<_>>::new(0)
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
        #[doc = "FIR output data. The data is written here if the corresponding bit in FIR_RESULT_MASK.FIR_RESULT_MASK is set."]
        #[inline(always)]
        pub fn result(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FirResult_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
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
    pub struct ChanResultMask_SPEC;
    impl crate::sealed::RegSpec for ChanResultMask_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel result mask (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type ChanResultMask = crate::RegValueT<ChanResultMask_SPEC>;

    impl ChanResultMask {
        #[doc = "If set, the GPIO_CHAN_RESULT.RESULT register will be used to store SAR conversion data and an EOS will be generated at the end of a scan that includes the MUX channel.  If this bit isn\'t set, the channel must be configured to store the result in a FIFO. (Default is for all result registers to be used)."]
        #[inline(always)]
        pub fn gpio_chan_result_mask(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            ChanResultMask_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ChanResultMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "If set the MUX_CHAN_RESULT.RESULT register will be used to store SAR conversion data and an EOS will be generated at the end of a scan that includes the MUX channel.  If this bit isn\'t set, the channel must be configured to store the result in a FIFO. (Default is for all result registers to be used)."]
        #[inline(always)]
        pub fn mux_chan_result_mask(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ChanResultMask_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                ChanResultMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ChanResultMask {
        #[inline(always)]
        fn default() -> ChanResultMask {
            <crate::RegValueT<ChanResultMask_SPEC> as RegisterValue<_>>::new(4294902015)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FirResultMask_SPEC;
    impl crate::sealed::RegSpec for FirResultMask_SPEC {
        type DataType = u32;
    }

    #[doc = "FIR result mask (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type FirResultMask = crate::RegValueT<FirResultMask_SPEC>;

    impl FirResultMask {
        #[doc = "If set, the FIR_RESULT.RESULT register will be used to store FIR outputs.  If this bit isn\'t set, the FIR must be configured to store the result in a FIFO. (Default is for the FIR result registers to be used)."]
        #[inline(always)]
        pub fn fir_result_mask(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, FirResultMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                u8,
                u8,
                FirResultMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FirResultMask {
        #[inline(always)]
        fn default() -> FirResultMask {
            <crate::RegValueT<FirResultMask_SPEC> as RegisterValue<_>>::new(3)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChanResultUpdated_SPEC;
    impl crate::sealed::RegSpec for ChanResultUpdated_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel result register status"]
    pub type ChanResultUpdated = crate::RegValueT<ChanResultUpdated_SPEC>;

    impl ChanResultUpdated {
        #[doc = "If set the corresponding GPIO_CHAN_RESULT.RESULT register was updated, i.e. was sampled during the previous scan and, in case of Interleaved averaging, reached the averaging count. If this bit is low then either the channel is not enabled or the averaging count is not yet reached for Interleaved averaging.  Write 1 to clear."]
        #[inline(always)]
        pub fn gpio_chan_result_updated(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            ChanResultUpdated_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ChanResultUpdated_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "If set the corresponding MUX_CHAN_RESULT.RESULT register was updated, i.e. was sampled during the previous scan and, in case of Interleaved averaging, reached the averaging count. If this bit is low then either the channel is not enabled or the averaging count is not yet reached for Interleaved averaging. Write 1 to clear."]
        #[inline(always)]
        pub fn mux_chan_result_updated(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ChanResultUpdated_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                ChanResultUpdated_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ChanResultUpdated {
        #[inline(always)]
        fn default() -> ChanResultUpdated {
            <crate::RegValueT<ChanResultUpdated_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FirResultUpdated_SPEC;
    impl crate::sealed::RegSpec for FirResultUpdated_SPEC {
        type DataType = u32;
    }

    #[doc = "FIR result register status"]
    pub type FirResultUpdated = crate::RegValueT<FirResultUpdated_SPEC>;

    impl FirResultUpdated {
        #[doc = "If set the corresponding FIR_RESULT.RESULT register was updated. If this bit is low then either the FIR is not enabled or the FIR output is not yet available.  Write 1 to clear."]
        #[inline(always)]
        pub fn fir_result_updated(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            u8,
            u8,
            FirResultUpdated_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                u8,
                u8,
                FirResultUpdated_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FirResultUpdated {
        #[inline(always)]
        fn default() -> FirResultUpdated {
            <crate::RegValueT<FirResultUpdated_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR status register"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "If high then the SAR is busy with a conversion. This bit is always high when CONTINUOUS (i.e. the last state of a scan has SEQ_HS(LP)_DATA.NEXT_ACTION=GO_TO_ENTRY_ADDR). Except for CONINUOUS mode, firmware should wait for this bit to be low before powering down the SAR (AC.SAR_EN=0)."]
        #[inline(always)]
        pub fn busy(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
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
    pub struct RangeStatus_SPEC;
    impl crate::sealed::RegSpec for RangeStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Range status register"]
    pub type RangeStatus = crate::RegValueT<RangeStatus_SPEC>;

    impl RangeStatus {
        #[doc = "GPIO Channel Range detect status: hardware sets this bit for each channel if the conversion result (after averaging) of that channel met the condition specified by the GPIO_CHAN_CFG.STATUS_SEL registers. Write with \'1\' to clear bit."]
        #[inline(always)]
        pub fn gpio_chan_range_status(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RangeStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,RangeStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FIR Range detect status: hardware sets this bit for each FIR if the FIR output met the condition specified by the FIR_CFG.STATUS_SEL registers. Write with \'1\' to clear bit."]
        #[inline(always)]
        pub fn fir_range_status(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, RangeStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,RangeStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "MUX Channel Range detect status: hardware sets this bit for each channel if the conversion result (after averaging) of that channel met the condition specified by the MUX_CHAN_CFG.STATUS_SEL registers. Write with \'1\' to clear bit."]
        #[inline(always)]
        pub fn mux_chan_range_status(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            RangeStatus_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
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

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChanCoeff_SPEC;
    impl crate::sealed::RegSpec for ChanCoeff_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel correction coefficients (only accessible if ACTRLR.STATUS.MODE=0)"]
    pub type ChanCoeff = crate::RegValueT<ChanCoeff_SPEC>;

    impl ChanCoeff {
        #[doc = "Channel Offset Correction Coefficient (Default value is offset of 0).\n\nThis field is intended to correct sources of offset error in the SAR channel (from the GPIO to the SAR ADC input).  It is expected that the SAR ADC offset has already been calibrated (i.e. HS(LP)_CAL_MEM values are valid).\n\nSigned offset values range from -2048 (0x800) to +2047 (0x7FF) is added to 12-bit SAR conversion."]
        #[inline(always)]
        pub fn offset(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, ChanCoeff_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                ChanCoeff_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Gain Correction Coefficient (Default value is gain of 1).\n\nThis field is intended to correct sources of gain error in the SAR channel (from the GPIO to the SAR ADC input).  It is expected that both the channel offset correction coefficient and SAR ADC offset have already been calibrated (i.e. HS(LP)_CAL_MEM values are valid).\n\nMultiplies the 12-bit SAR conversion by X.XXXXXXXXXXXXXXX\n\nRange is: 1/2^15=(0.000030517578125) to 2-(1/2^15)=(1.999969482421875)"]
        #[inline(always)]
        pub fn gain(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ChanCoeff_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                ChanCoeff_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ChanCoeff {
        #[inline(always)]
        fn default() -> ChanCoeff {
            <crate::RegValueT<ChanCoeff_SPEC> as RegisterValue<_>>::new(2147483648)
        }
    }
}

#[doc = "SAR FIR0 registers (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Fir0;

#[doc = "SAR FIR0 registers (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Fir0 = &'static _Fir0;

unsafe impl ::core::marker::Sync for _Fir0 {}
impl _Fir0 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Coefficient Value"]
    #[inline(always)]
    pub const fn coef(&self) -> &'static crate::common::Reg<fir0::Coef_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fir0::Coef_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Tap Value"]
    #[inline(always)]
    pub const fn tap(&self) -> &'static crate::common::Reg<fir0::Tap_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fir0::Tap_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _Fir0 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod fir0 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Coef_SPEC;
    impl crate::sealed::RegSpec for Coef_SPEC {
        type DataType = u32;
    }

    #[doc = "Coefficient Value"]
    pub type Coef = crate::RegValueT<Coef_SPEC>;

    impl Coef {
        #[doc = "FIR Coefficient Value\n\nThe coefficient values can range from -1+1/215 to 1-1/215 with a resolution of 1/215. The coefficient uses twos-complement notation and the decimal point is fixed to the right of the most significant bit.\n\nExamples: -0.25 = 0xE000 and 0.25 = 0x2000"]
        #[inline(always)]
        pub fn coef(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Coef_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Coef_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Coef {
        #[inline(always)]
        fn default() -> Coef {
            <crate::RegValueT<Coef_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tap_SPEC;
    impl crate::sealed::RegSpec for Tap_SPEC {
        type DataType = u32;
    }

    #[doc = "Tap Value"]
    pub type Tap = crate::RegValueT<Tap_SPEC>;

    impl Tap {
        #[doc = "Tap value, in typical operation, software only reads the tap.  For debug purposes only, sofware can write to the tap."]
        #[inline(always)]
        pub fn tap(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Tap_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Tap_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Tap {
        #[inline(always)]
        fn default() -> Tap {
            <crate::RegValueT<Tap_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "SAR FIR1 registers (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Fir1;

#[doc = "SAR FIR1 registers (only accessible if ACTRLR.STATUS.MODE=0)"]
pub type Fir1 = &'static _Fir1;

unsafe impl ::core::marker::Sync for _Fir1 {}
impl _Fir1 {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Coefficient Value"]
    #[inline(always)]
    pub const fn coef(&self) -> &'static crate::common::Reg<fir1::Coef_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fir1::Coef_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Tap Value"]
    #[inline(always)]
    pub const fn tap(&self) -> &'static crate::common::Reg<fir1::Tap_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fir1::Tap_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _Fir1 {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod fir1 {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Coef_SPEC;
    impl crate::sealed::RegSpec for Coef_SPEC {
        type DataType = u32;
    }

    #[doc = "Coefficient Value"]
    pub type Coef = crate::RegValueT<Coef_SPEC>;

    impl Coef {
        #[doc = "FIR Coefficient Value\n\nThe coefficient values can range from -1+1/215 to 1-1/215 with a resolution of 1/215. The coefficient uses twos-complement notation and the decimal point is fixed to the right of the most significant bit.\n\nExamples: -0.25 = 0xE000 and 0.25 = 0x2000"]
        #[inline(always)]
        pub fn coef(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Coef_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Coef_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Coef {
        #[inline(always)]
        fn default() -> Coef {
            <crate::RegValueT<Coef_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tap_SPEC;
    impl crate::sealed::RegSpec for Tap_SPEC {
        type DataType = u32;
    }

    #[doc = "Tap Value"]
    pub type Tap = crate::RegValueT<Tap_SPEC>;

    impl Tap {
        #[doc = "Tap value, in typical operation, software only reads the tap.  For debug purposes only, sofware can write to the tap."]
        #[inline(always)]
        pub fn tap(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Tap_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Tap_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Tap {
        #[inline(always)]
        fn default() -> Tap {
            <crate::RegValueT<Tap_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "SAR HS Core Calibration Memory (only accessible when the SAR is disabled (AC.SAR_EN=0) and ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _HsCalMem;

#[doc = "SAR HS Core Calibration Memory (only accessible when the SAR is disabled (AC.SAR_EN=0) and ACTRLR.STATUS.MODE=0)"]
pub type HsCalMem = &'static _HsCalMem;

unsafe impl ::core::marker::Sync for _HsCalMem {}
impl _HsCalMem {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "SAR HS Core Calibration Control Register"]
    #[inline(always)]
    pub const fn calctrl(
        &self,
    ) -> &'static crate::common::Reg<hs_cal_mem::Calctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<hs_cal_mem::Calctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "SAR HS Core Conversion Control Register"]
    #[inline(always)]
    pub const fn convctrl(
        &self,
    ) -> &'static crate::common::Reg<hs_cal_mem::Convctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<hs_cal_mem::Convctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "SAR HS Core Analog DFT Multiplexer Control Register"]
    #[inline(always)]
    pub const fn adftmux(
        &self,
    ) -> &'static crate::common::Reg<hs_cal_mem::Adftmux_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<hs_cal_mem::Adftmux_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "SAR HS Core Channel Calibration Values"]
    #[inline(always)]
    pub const fn calmem0(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<hs_cal_mem::Calmem0_SPEC, crate::common::RW>,
        10,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x40usize))
        }
    }
}

unsafe impl AsPtr for _HsCalMem {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod hs_cal_mem {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calctrl_SPEC;
    impl crate::sealed::RegSpec for Calctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR HS Core Calibration Control Register"]
    pub type Calctrl = crate::RegValueT<Calctrl_SPEC>;

    impl Calctrl {
        #[doc = "Use the old offset-dependent calibration scheme when this bit is set."]
        #[inline(always)]
        pub fn offdep(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Calctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Calctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r1(
            self,
        ) -> crate::common::RegisterField<1, 0x7f, 1, 0, u8, u8, Calctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<1,0x7f,1,0,u8,u8,Calctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Determines averaging repetitions for calibration"]
        #[inline(always)]
        pub fn avg(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            calctrl::Avg,
            calctrl::Avg,
            Calctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                calctrl::Avg,
                calctrl::Avg,
                Calctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Calibration sample time control"]
        #[inline(always)]
        pub fn stc(
            self,
        ) -> crate::common::RegisterField<
            10,
            0x3,
            1,
            0,
            calctrl::Stc,
            calctrl::Stc,
            Calctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                10,
                0x3,
                1,
                0,
                calctrl::Stc,
                calctrl::Stc,
                Calctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r12(
            self,
        ) -> crate::common::RegisterField<
            12,
            0xfffff,
            1,
            0,
            u32,
            u32,
            Calctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0xfffff,
                1,
                0,
                u32,
                u32,
                Calctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Calctrl {
        #[inline(always)]
        fn default() -> Calctrl {
            <crate::RegValueT<Calctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod calctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Avg_SPEC;
        pub type Avg = crate::EnumBitfieldStruct<u8, Avg_SPEC>;
        impl Avg {
            #[doc = "use 16 averaging repititions per calibration value"]
            pub const AVG_16: Self = Self::new(0);

            #[doc = "use 32 averaging repititions per calibration value"]
            pub const AVG_32: Self = Self::new(1);

            #[doc = "use 64 averaging repititions per calibration value"]
            pub const AVG_64: Self = Self::new(2);

            #[doc = "use 2 averaging repititions per calibration value"]
            pub const AVG_2: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Stc_SPEC;
        pub type Stc = crate::EnumBitfieldStruct<u8, Stc_SPEC>;
        impl Stc {
            #[doc = "use sample time of 512 clk_lppass cycles"]
            pub const STC_512: Self = Self::new(0);

            #[doc = "use sample time of 1024 clk_lppass cycles"]
            pub const STC_1024: Self = Self::new(1);

            #[doc = "use sample time of 2048 clk_lppass cycles"]
            pub const STC_2048: Self = Self::new(2);

            #[doc = "use sample time of 32 clk_lppass cycles"]
            pub const STC_32: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Convctrl_SPEC;
    impl crate::sealed::RegSpec for Convctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR HS Core Conversion Control Register"]
    pub type Convctrl = crate::RegValueT<Convctrl_SPEC>;

    impl Convctrl {
        #[doc = "Choose for how many sync-periods the core-side capacitors are initialized to the common mode voltage, via the OCS switch, after conversion start is received."]
        #[inline(always)]
        pub fn init_tc(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            convctrl::InitTc,
            convctrl::InitTc,
            Convctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                convctrl::InitTc,
                convctrl::InitTc,
                Convctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r2(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, Convctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,Convctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "When set, the redistribution time for the MSB decision is extended to two sync periods."]
        #[inline(always)]
        pub fn msb_ctrl(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Convctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,Convctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DO NOT change from Default for *A0 PSE84.\n\nOutput the raw result (13-bit, redundant coding) instead of the processed one (12-bit, binary coding)."]
        #[inline(always)]
        pub fn res_raw(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Convctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,Convctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r6(
            self,
        ) -> crate::common::RegisterField<
            6,
            0x3ffffff,
            1,
            0,
            u32,
            u32,
            Convctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                6,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                Convctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Convctrl {
        #[inline(always)]
        fn default() -> Convctrl {
            <crate::RegValueT<Convctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod convctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct InitTc_SPEC;
        pub type InitTc = crate::EnumBitfieldStruct<u8, InitTc_SPEC>;
        impl InitTc {
            #[doc = "Initialize for 1 sync-period to the core\'s common mode voltage before redistribution starts"]
            pub const CONV_INIT_1: Self = Self::new(0);

            #[doc = "Initialize for 2 sync-period to the core\'s common mode voltage before redistribution starts"]
            pub const CONV_INIT_2: Self = Self::new(1);

            #[doc = "Initialize for 4 sync-period to the core\'s common mode voltage before redistribution starts"]
            pub const CONV_INIT_4: Self = Self::new(2);

            #[doc = "Initialize for 16 sync-period to the core\'s common mode voltage before redistribution starts"]
            pub const CONV_INIT_16: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adftmux_SPEC;
    impl crate::sealed::RegSpec for Adftmux_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR HS Core Analog DFT Multiplexer Control Register"]
    pub type Adftmux = crate::RegValueT<Adftmux_SPEC>;

    impl Adftmux {
        #[doc = "Enable the ADT Mux selection according to ADFTMUX.SEL when set.  If unset, the ADFT Mux output port will not be driven from the ADC."]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Adftmux_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Adftmux_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Select the voltage to be output on the Analog DFT port when ADFTMUX.EN=1"]
        #[inline(always)]
        pub fn sel(
            self,
        ) -> crate::common::RegisterField<
            1,
            0xf,
            1,
            0,
            adftmux::Sel,
            adftmux::Sel,
            Adftmux_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                1,
                0xf,
                1,
                0,
                adftmux::Sel,
                adftmux::Sel,
                Adftmux_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r5(
            self,
        ) -> crate::common::RegisterField<
            5,
            0x7ffffff,
            1,
            0,
            u32,
            u32,
            Adftmux_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                5,
                0x7ffffff,
                1,
                0,
                u32,
                u32,
                Adftmux_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Adftmux {
        #[inline(always)]
        fn default() -> Adftmux {
            <crate::RegValueT<Adftmux_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod adftmux {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Sel_SPEC;
        pub type Sel = crate::EnumBitfieldStruct<u8, Sel_SPEC>;
        impl Sel {
            #[doc = "Select common mode voltage of channel 0 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_0: Self = Self::new(0);

            #[doc = "Select common mode voltage of channel 1 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_1: Self = Self::new(1);

            #[doc = "Select common mode voltage of channel 2 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_2: Self = Self::new(2);

            #[doc = "Select common mode voltage of channel 3 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_3: Self = Self::new(3);

            #[doc = "Select common mode voltage of channel 4 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_4: Self = Self::new(4);

            #[doc = "Select common mode voltage of channel 5 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_5: Self = Self::new(5);

            #[doc = "Select common mode voltage of channel 6 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_6: Self = Self::new(6);

            #[doc = "Select common mode voltage of channel 7 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_7: Self = Self::new(7);

            #[doc = "Select common mode voltage of channel 8 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_8: Self = Self::new(8);

            #[doc = "Select common mode voltage of channel 9 when ADFTMUX.EN=1"]
            pub const SEL_VCM_CH_9: Self = Self::new(9);

            #[doc = "Select common mode voltage of core when ADFTMUX.EN=1"]
            pub const SEL_VCM_CORE: Self = Self::new(10);

            #[doc = "Select positive reference voltage when ADFTMUX.EN=1"]
            pub const SEL_VAREF: Self = Self::new(11);

            #[doc = "Select analog ground when ADFTMUX.EN=1"]
            pub const SEL_VSSA: Self = Self::new(12);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(13);

            #[doc = "N/A"]
            pub const RSVD_1: Self = Self::new(14);

            #[doc = "N/A"]
            pub const RSVD_2: Self = Self::new(15);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calmem0_SPEC;
    impl crate::sealed::RegSpec for Calmem0_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR HS Core Channel Calibration Values"]
    pub type Calmem0 = crate::RegValueT<Calmem0_SPEC>;

    impl Calmem0 {
        #[doc = "Linearity calibration value for bit 9 (MSB-3) of the capacitor array"]
        #[inline(always)]
        pub fn linbit9(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Linearity calibration value for bit 10 (MSB-2) of the capacitor array"]
        #[inline(always)]
        pub fn linbit10(
            self,
        ) -> crate::common::RegisterField<6, 0x3f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Linearity calibration value for bit 11 (MSB-1) of the capacitor array"]
        #[inline(always)]
        pub fn linbit11(
            self,
        ) -> crate::common::RegisterField<12, 0x3f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Linearity calibration value for bit 12 (MSB) of the capacitor array"]
        #[inline(always)]
        pub fn linbit12(
            self,
        ) -> crate::common::RegisterField<18, 0x7f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x7f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Offset calibration value"]
        #[inline(always)]
        pub fn offset(
            self,
        ) -> crate::common::RegisterField<25, 0x7f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<25,0x7f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Calmem0 {
        #[inline(always)]
        fn default() -> Calmem0 {
            <crate::RegValueT<Calmem0_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "SAR LP Core Calibration Memory (only accessible when the SAR is disabled (AC.SAR_EN=0) and ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _LpCalMem;

#[doc = "SAR LP Core Calibration Memory (only accessible when the SAR is disabled (AC.SAR_EN=0) and ACTRLR.STATUS.MODE=0)"]
pub type LpCalMem = &'static _LpCalMem;

unsafe impl ::core::marker::Sync for _LpCalMem {}
impl _LpCalMem {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "SAR LP Core Calibration Control Register"]
    #[inline(always)]
    pub const fn calctrl(
        &self,
    ) -> &'static crate::common::Reg<lp_cal_mem::Calctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lp_cal_mem::Calctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "SAR LP Core Conversion Control Register"]
    #[inline(always)]
    pub const fn convctrl(
        &self,
    ) -> &'static crate::common::Reg<lp_cal_mem::Convctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lp_cal_mem::Convctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "SAR LP Core Analog DFT Multiplexer Control Register"]
    #[inline(always)]
    pub const fn adftmux(
        &self,
    ) -> &'static crate::common::Reg<lp_cal_mem::Adftmux_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lp_cal_mem::Adftmux_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "SAR LP Core Channel Calibration Values"]
    #[inline(always)]
    pub const fn calmem0(
        &self,
    ) -> &'static crate::common::Reg<lp_cal_mem::Calmem0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<lp_cal_mem::Calmem0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }
}

unsafe impl AsPtr for _LpCalMem {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod lp_cal_mem {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calctrl_SPEC;
    impl crate::sealed::RegSpec for Calctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR LP Core Calibration Control Register"]
    pub type Calctrl = crate::RegValueT<Calctrl_SPEC>;

    impl Calctrl {
        #[doc = "Use the old offset-dependent calibration scheme when this bit is set."]
        #[inline(always)]
        pub fn offdep(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Calctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Calctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r1(
            self,
        ) -> crate::common::RegisterField<1, 0x7f, 1, 0, u8, u8, Calctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<1,0x7f,1,0,u8,u8,Calctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Determines averaging repetitions for calibration"]
        #[inline(always)]
        pub fn avg(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            calctrl::Avg,
            calctrl::Avg,
            Calctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                calctrl::Avg,
                calctrl::Avg,
                Calctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Calibration sample time control"]
        #[inline(always)]
        pub fn stc(
            self,
        ) -> crate::common::RegisterField<
            10,
            0x3,
            1,
            0,
            calctrl::Stc,
            calctrl::Stc,
            Calctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                10,
                0x3,
                1,
                0,
                calctrl::Stc,
                calctrl::Stc,
                Calctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r12(
            self,
        ) -> crate::common::RegisterField<
            12,
            0xfffff,
            1,
            0,
            u32,
            u32,
            Calctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0xfffff,
                1,
                0,
                u32,
                u32,
                Calctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Calctrl {
        #[inline(always)]
        fn default() -> Calctrl {
            <crate::RegValueT<Calctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod calctrl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Avg_SPEC;
        pub type Avg = crate::EnumBitfieldStruct<u8, Avg_SPEC>;
        impl Avg {
            #[doc = "use 16 averaging repititions per calibration value"]
            pub const AVG_16: Self = Self::new(0);

            #[doc = "use 32 averaging repititions per calibration value"]
            pub const AVG_32: Self = Self::new(1);

            #[doc = "use 64 averaging repititions per calibration value"]
            pub const AVG_64: Self = Self::new(2);

            #[doc = "use 2 averaging repititions per calibration value"]
            pub const AVG_2: Self = Self::new(3);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Stc_SPEC;
        pub type Stc = crate::EnumBitfieldStruct<u8, Stc_SPEC>;
        impl Stc {
            #[doc = "use sample time of 512 clk_lppass cycles"]
            pub const STC_512: Self = Self::new(0);

            #[doc = "use sample time of 1024 clk_lppass cycles"]
            pub const STC_1024: Self = Self::new(1);

            #[doc = "use sample time of 2048 clk_lppass cycles"]
            pub const STC_2048: Self = Self::new(2);

            #[doc = "use sample time of 32 clk_lppass cycles"]
            pub const STC_32: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Convctrl_SPEC;
    impl crate::sealed::RegSpec for Convctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR LP Core Conversion Control Register"]
    pub type Convctrl = crate::RegValueT<Convctrl_SPEC>;

    impl Convctrl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn r0(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, Convctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,Convctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DO NOT change from Default for *A0 PSE84.\n\nOutput the raw result (13-bit, redundant coding) instead of the processed on (12-bit, binary coding)"]
        #[inline(always)]
        pub fn res_raw(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Convctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,Convctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r6(
            self,
        ) -> crate::common::RegisterField<
            6,
            0x3ffffff,
            1,
            0,
            u32,
            u32,
            Convctrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                6,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                Convctrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Convctrl {
        #[inline(always)]
        fn default() -> Convctrl {
            <crate::RegValueT<Convctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adftmux_SPEC;
    impl crate::sealed::RegSpec for Adftmux_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR LP Core Analog DFT Multiplexer Control Register"]
    pub type Adftmux = crate::RegValueT<Adftmux_SPEC>;

    impl Adftmux {
        #[doc = "Enable the ADT Mux selection according to ADFTMUX.SEL when set.  If unset, the ADFT Mux output port will not be driven from the ADC."]
        #[inline(always)]
        pub fn en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Adftmux_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Adftmux_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Select the voltage to be output on the Analog DFT port when ADFTMUX.EN=1"]
        #[inline(always)]
        pub fn sel(
            self,
        ) -> crate::common::RegisterField<
            1,
            0x3,
            1,
            0,
            adftmux::Sel,
            adftmux::Sel,
            Adftmux_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                1,
                0x3,
                1,
                0,
                adftmux::Sel,
                adftmux::Sel,
                Adftmux_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn r5(
            self,
        ) -> crate::common::RegisterField<
            3,
            0x1fffffff,
            1,
            0,
            u32,
            u32,
            Adftmux_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                3,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                Adftmux_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Adftmux {
        #[inline(always)]
        fn default() -> Adftmux {
            <crate::RegValueT<Adftmux_SPEC> as RegisterValue<_>>::new(0)
        }
    }
    pub mod adftmux {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Sel_SPEC;
        pub type Sel = crate::EnumBitfieldStruct<u8, Sel_SPEC>;
        impl Sel {
            #[doc = "Select common mode voltage of core when ADFTMUX.EN=1"]
            pub const SEL_VCM_CORE: Self = Self::new(0);

            #[doc = "Select positive reference voltage when ADFTMUX.EN=1"]
            pub const SEL_VAREF: Self = Self::new(1);

            #[doc = "Select analog ground when ADFTMUX.EN=1"]
            pub const SEL_VSSA: Self = Self::new(2);

            #[doc = "N/A"]
            pub const RSVD_0: Self = Self::new(3);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Calmem0_SPEC;
    impl crate::sealed::RegSpec for Calmem0_SPEC {
        type DataType = u32;
    }

    #[doc = "SAR LP Core Channel Calibration Values"]
    pub type Calmem0 = crate::RegValueT<Calmem0_SPEC>;

    impl Calmem0 {
        #[doc = "Linearity calibration value for bit 9 (MSB-3) of the capacitor array"]
        #[inline(always)]
        pub fn linbit9(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Linearity calibration value for bit 10 (MSB-2) of the capacitor array"]
        #[inline(always)]
        pub fn linbit10(
            self,
        ) -> crate::common::RegisterField<6, 0x3f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Linearity calibration value for bit 11 (MSB-1) of the capacitor array"]
        #[inline(always)]
        pub fn linbit11(
            self,
        ) -> crate::common::RegisterField<12, 0x3f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Linearity calibration value for bit 12 (MSB) of the capacitor array"]
        #[inline(always)]
        pub fn linbit12(
            self,
        ) -> crate::common::RegisterField<18, 0x7f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x7f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Offset calibration value"]
        #[inline(always)]
        pub fn offset(
            self,
        ) -> crate::common::RegisterField<25, 0x7f, 1, 0, u8, u8, Calmem0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<25,0x7f,1,0,u8,u8,Calmem0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Calmem0 {
        #[inline(always)]
        fn default() -> Calmem0 {
            <crate::RegValueT<Calmem0_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "SAR Trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
#[non_exhaustive]
pub struct _Trim;

#[doc = "SAR Trim registers (only accessible if ACTRLR.STATUS.MODE=0)"]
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

    #[doc = "Buffer zero trim control"]
    #[inline(always)]
    pub const fn buf0_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Buf0OffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Buf0OffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Buffer zero trim control"]
    #[inline(always)]
    pub const fn buf0_slope_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Buf0SlopeOffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Buf0SlopeOffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Buffer zero trim control"]
    #[inline(always)]
    pub const fn buf0_comp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Buf0CompTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Buf0CompTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Buffer one trim control"]
    #[inline(always)]
    pub const fn buf1_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Buf1OffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Buf1OffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Buffer one trim control"]
    #[inline(always)]
    pub const fn buf1_slope_offset_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Buf1SlopeOffsetTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Buf1SlopeOffsetTrim_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Buffer one trim control"]
    #[inline(always)]
    pub const fn buf1_comp_trim(
        &self,
    ) -> &'static crate::common::Reg<trim::Buf1CompTrim_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<trim::Buf1CompTrim_SPEC, crate::common::RW>::from_ptr(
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
    pub struct Buf0OffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Buf0OffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer zero trim control"]
    pub type Buf0OffsetTrim = crate::RegValueT<Buf0OffsetTrim_SPEC>;

    impl Buf0OffsetTrim {
        #[doc = "buffer 0 offset trim"]
        #[inline(always)]
        pub fn buf0_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Buf0OffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Buf0OffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Buf0OffsetTrim {
        #[inline(always)]
        fn default() -> Buf0OffsetTrim {
            <crate::RegValueT<Buf0OffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf0SlopeOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Buf0SlopeOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer zero trim control"]
    pub type Buf0SlopeOffsetTrim = crate::RegValueT<Buf0SlopeOffsetTrim_SPEC>;

    impl Buf0SlopeOffsetTrim {
        #[doc = "buffer 0 slope offset drift trim"]
        #[inline(always)]
        pub fn buf0_slope_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Buf0SlopeOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Buf0SlopeOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Buf0SlopeOffsetTrim {
        #[inline(always)]
        fn default() -> Buf0SlopeOffsetTrim {
            <crate::RegValueT<Buf0SlopeOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf0CompTrim_SPEC;
    impl crate::sealed::RegSpec for Buf0CompTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer zero trim control"]
    pub type Buf0CompTrim = crate::RegValueT<Buf0CompTrim_SPEC>;

    impl Buf0CompTrim {
        #[doc = "Buffer 0 Compensation Capacitor Trim\n\nBit<3> is not used\n\nBits<2:0>\n000 = 0.1pF\n001 = 1.1pF\n010 = 2.1pF\n011 = 3.1pF\n100 = 4.1pF\n101 = 5.1pF\n110 = 6.1pF\n111 = 7.1pF"]
        #[inline(always)]
        pub fn buf0_comp_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Buf0CompTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Buf0CompTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Buf0CompTrim {
        #[inline(always)]
        fn default() -> Buf0CompTrim {
            <crate::RegValueT<Buf0CompTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf1OffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Buf1OffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer one trim control"]
    pub type Buf1OffsetTrim = crate::RegValueT<Buf1OffsetTrim_SPEC>;

    impl Buf1OffsetTrim {
        #[doc = "buffer 1 offset trim"]
        #[inline(always)]
        pub fn buf1_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Buf1OffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Buf1OffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Buf1OffsetTrim {
        #[inline(always)]
        fn default() -> Buf1OffsetTrim {
            <crate::RegValueT<Buf1OffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf1SlopeOffsetTrim_SPEC;
    impl crate::sealed::RegSpec for Buf1SlopeOffsetTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer one trim control"]
    pub type Buf1SlopeOffsetTrim = crate::RegValueT<Buf1SlopeOffsetTrim_SPEC>;

    impl Buf1SlopeOffsetTrim {
        #[doc = "buffer 1 slope offset drift trim"]
        #[inline(always)]
        pub fn buf1_slope_offset_trim(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Buf1SlopeOffsetTrim_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Buf1SlopeOffsetTrim_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Buf1SlopeOffsetTrim {
        #[inline(always)]
        fn default() -> Buf1SlopeOffsetTrim {
            <crate::RegValueT<Buf1SlopeOffsetTrim_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Buf1CompTrim_SPEC;
    impl crate::sealed::RegSpec for Buf1CompTrim_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer one trim control"]
    pub type Buf1CompTrim = crate::RegValueT<Buf1CompTrim_SPEC>;

    impl Buf1CompTrim {
        #[doc = "see BUF0_COMP_TRIM"]
        #[inline(always)]
        pub fn buf1_comp_trim(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Buf1CompTrim_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Buf1CompTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Buf1CompTrim {
        #[inline(always)]
        fn default() -> Buf1CompTrim {
            <crate::RegValueT<Buf1CompTrim_SPEC> as RegisterValue<_>>::new(0)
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

        #[doc = "Risk Mitigation Trim bits for SAR Temperature sensor"]
        #[inline(always)]
        pub fn temp_sensor_trim(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, RmpTrim_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,RmpTrim_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RmpTrim {
        #[inline(always)]
        fn default() -> RmpTrim {
            <crate::RegValueT<RmpTrim_SPEC> as RegisterValue<_>>::new(17)
        }
    }
}
