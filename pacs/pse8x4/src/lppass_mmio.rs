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
#[doc = r"LPPASS top-level MMIO"]
unsafe impl ::core::marker::Send for super::LppassMmio {}
unsafe impl ::core::marker::Sync for super::LppassMmio {}
impl super::LppassMmio {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Interrupt cause register"]
    #[inline(always)]
    pub const fn intr_cause(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "FIFO Interrupt cause register"]
    #[inline(always)]
    pub const fn fifo_intr_cause(
        &self,
    ) -> &'static crate::common::Reg<self::FifoIntrCause_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FifoIntrCause_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Trigger out select register"]
    #[inline(always)]
    pub const fn tr_out(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::TrOut_SPEC, crate::common::RW>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x10usize))
        }
    }

    #[doc = "Interrupt request register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<self::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Interrupt request set register"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "Interrupt request mask"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Interrupt request masked"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "FIFO Interrupt request register"]
    #[inline(always)]
    pub const fn fifo_intr(
        &self,
    ) -> &'static crate::common::Reg<self::FifoIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FifoIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "FIFO Interrupt set request register"]
    #[inline(always)]
    pub const fn fifo_intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::FifoIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FifoIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "FIFO Interrupt mask register"]
    #[inline(always)]
    pub const fn fifo_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::FifoIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FifoIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "FIFO Interrupt masked request register"]
    #[inline(always)]
    pub const fn fifo_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::FifoIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FifoIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(120usize),
            )
        }
    }

    #[doc = "FIFO Static configuration"]
    #[inline(always)]
    pub const fn sta(self) -> crate::lppass_mmio::Sta {
        unsafe {
            crate::lppass_mmio::_Sta::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(1024usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrCause_SPEC;
impl crate::sealed::RegSpec for IntrCause_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt cause register"]
pub type IntrCause = crate::RegValueT<IntrCause_SPEC>;

impl IntrCause {
    #[doc = "CTBL0 Comparator 0 Interrupt Pending\n\n It is set by the CTBL0 Opamp0 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP0_OUT field)."]
    #[inline(always)]
    pub fn ctbl0_comp0_int(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL0 Comparator 1 Interrupt Pending\n\n It is set by the CTBL0 Opamp1 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP1_OUT field)."]
    #[inline(always)]
    pub fn ctbl0_comp1_int(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 Comparator 0 Interrupt Pending\n\n It is set by the CTBL1 Opamp0 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP0_OUT field)."]
    #[inline(always)]
    pub fn ctbl1_comp0_int(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 Comparator 1 Interrupt Pending\n\n It is set by the CTBL1 Opamp1 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP1_OUT field)."]
    #[inline(always)]
    pub fn ctbl1_comp1_int(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Comparator 0 Interrupt Pending\n\nIt is set by the PTC Comparator 0 if the condition is met (i.e. PTC_STA_CFG.CFG.COMP0_OUT field)."]
    #[inline(always)]
    pub fn ptc_comp0_int(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Comparator 1 Interrupt Pending\n\nIt is set by the PTC Comparator 1 if the condition is met (i.e. PTC_STA_CFG.CFG.COMP1_OUT field)."]
    #[inline(always)]
    pub fn ptc_comp1_int(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Post Processor 0 Range Interrupt Pending\n\nIt is set by the PTC Post Processor if the RANGE0 condition is met (i.e. PTC_PP_STRUCT0.*)."]
    #[inline(always)]
    pub fn ptc_range0_int(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Post Processor 1 Range Interrupt Pending\n\nIt is set by the PTC Post Processor if the RANGE0 condition is met (i.e. PTC_PP_STRUCT1.*)."]
    #[inline(always)]
    pub fn ptc_range1_int(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 0 Interrupt Pending\n\nIt is set by the DAC0 if the RANGE0 condition is met for a given channel with range 0 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_0).  The interrupt is disabled when DAC0 is configured for FW mode."]
    #[inline(always)]
    pub fn dac0_range0_int(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 1 Interrupt Pending\n\nIt is set by the DAC0 if the RANGE1 condition is met for a given channel with range 1 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_1).  The interrupt is disabled when DAC0 is configured for FW mode."]
    #[inline(always)]
    pub fn dac0_range1_int(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 2 Interrupt Pending\n\nIt is set by the DAC0 if the RANGE2 condition is met for a given channel with range 2 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_2).  The interrupt is disabled when DAC0 is configured for FW mode."]
    #[inline(always)]
    pub fn dac0_range2_int(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC0 End of Waveform Interrupt Pending\n\nIt is set by DAC0 when finishing a waveform.  This condition is only used if the DAC0 channel (pointed to by the AC when triggered) is configured for LUT mode."]
    #[inline(always)]
    pub fn dac0_epoch_int(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC0 Empty Interrupt Pending\n\nIt is set by DAC0 when it empties the contents of its FW_DAC_VAL register.  This interrupt is only generated if DAC0 is configured for FW operation (ACTRLR.TIMER_TABLE_STRUCT.TT_CFG3.DAC0_CHANNEL=FW_CHANNEL."]
    #[inline(always)]
    pub fn dac0_empty_int(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC1 Range 0 Interrupt Pending\n\nIt is set by the DAC1 if the RANGE0 condition is met for a given channel with range 0 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_0).  The interrupt is disabled when DAC1 is configured for FW mode."]
    #[inline(always)]
    pub fn dac1_range0_int(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC1 Range 1 Interrupt Pending\n\nIt is set by the DAC1 if the RANGE1 condition is met for a given channel with range 1 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_1).  The interrupt is disabled when DAC1 is configured for FW mode."]
    #[inline(always)]
    pub fn dac1_range1_int(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC1 Range 2 Interrupt Pending\n\nIt is set by the DAC1 if the RANGE2 condition is met for a given channel with range 2 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_2).  The interrupt is disabled when DAC1 is configured for FW mode."]
    #[inline(always)]
    pub fn dac1_range2_int(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC1 End of Waveform Interrupt Pending\n\nIt is set by DAC1 when finishing a waveform.  This condition is only used if the DAC0 channel (pointed to by the AC when triggered) is configured for LUT mode."]
    #[inline(always)]
    pub fn dac1_epoch_int(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "DAC1 Empty Interrupt Pending\n\nIt is set by DAC1 when it empties the contents of its FW_DAC_VAL register.  This interrupt is only generated if DAC1 is configured for FW operation (ACTRLR.TIMER_TABLE_STRUCT.TT_CFG3.DAC1_CHANNEL=FW_CHANNEL."]
    #[inline(always)]
    pub fn dac1_empty_int(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Sequencer Done Interrupt Pending\n\nThis interrupt is set by the SAR when finishing a state in the SAR sequencer table (HS or LP) where SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to STOP.  The interrupt is not generated if the SAR is configured for CONTINUOUS operation (i.e. SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to GO_TO_ENTRY_ADDRESS).  \n\nThis interrupt does NOT indicate that the SAR data has been written to the FIFO (the FIFO level interrupts should be used instead)."]
    #[inline(always)]
    pub fn sar_done_int(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<18,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Sequencer EOS Interrupt Pending\n\nThis interrupt is set by the SAR when finishing the state in the SAR sequencer table (HS or LP) where SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to GO_TO_ENTRY_ADDRESS or STOP.  \n\nThis interrupt does NOT indicate that the SAR data has been written to the FIFO (the FIFO level interrupts should be used instead)."]
    #[inline(always)]
    pub fn sar_eos_int(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<19,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Result Interrupt Pending\n\nThis interrupt is set by the SAR when a channel writes data into its associated result register.  Firmware must read SAR_STA_CFG.CHAN_RESULT_UPDATED to determine which channel generated the interrupt.\n\nThe corresponding bit in SAR_STA_CFG.CHAN_RESULT_MASK must be set in order for the SAR to generate the interrupt source."]
    #[inline(always)]
    pub fn sar_result_int(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Range 0 detection Interrupt Pending\n\nThis interrupt is set by the SAR if the RANGE0 condition is met for a given channel with range 0 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_0).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt."]
    #[inline(always)]
    pub fn sar_range0_int(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Range 1 detection Interrupt Pending\n\nThis interrupt is set by the SAR if the RANGE1 condition is met for a given channel with range 1 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_1).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt."]
    #[inline(always)]
    pub fn sar_range1_int(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<22,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Range 2 detection Interrupt Pending\n\nThis interrupt is set by the SAR if the RANGE2 condition is met for a given channel with range 2 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_2).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt."]
    #[inline(always)]
    pub fn sar_range2_int(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SAR Range 3 detection Interrupt Pending\n\nThis interrupt is set by the SAR if the RANGE3 condition is met for a given channel with range 3 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_3).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt."]
    #[inline(always)]
    pub fn sar_range3_int(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIR0 Result Interrupt Pending\n\nThis interrupt is set by SAR FIR0 whenever it generates a new result.\n\nThe corresponding bit in SAR_STA_CFG.FIR_RESULT_MASK must be set in order for the FIR to generate the interrupt source."]
    #[inline(always)]
    pub fn sar_fir0_result_int(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIR1 Result Interrupt Pending\n\nThis interrupt is set by SAR FIR1 whenever it generates a new result.\n\nThe corresponding bit in SAR_STA_CFG.FIR_RESULT_MASK must be set in order for the FIR to generate the interrupt source."]
    #[inline(always)]
    pub fn sar_fir1_result_int(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd(
        self,
    ) -> crate::common::RegisterField<27, 0xf, 1, 0, u8, u8, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterField::<27,0xf,1,0,u8,u8,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Autonomus Controller Interrupt Pending\n\nThis interrupt is set by the Autonomus Controller whenever executing a state with  ACTRLR.TIMER_TABLE_STRUCT.TT_CFG1.INTR_SET=1."]
    #[inline(always)]
    pub fn ac_int(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,IntrCause_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrCause {
    #[inline(always)]
    fn default() -> IntrCause {
        <crate::RegValueT<IntrCause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FifoIntrCause_SPEC;
impl crate::sealed::RegSpec for FifoIntrCause_SPEC {
    type DataType = u32;
}

#[doc = "FIFO Interrupt cause register"]
pub type FifoIntrCause = crate::RegValueT<FifoIntrCause_SPEC>;

impl FifoIntrCause {
    #[doc = "FIFO Overflow 0 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 0 overflows (i.e. a write to FIFO 0 fails because FIFO 0 is full)."]
    #[inline(always)]
    pub fn fifo_overflow0_int(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 1 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 1 overflows (i.e. a write to FIFO 1 fails because FIFO 1 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3)"]
    #[inline(always)]
    pub fn fifo_overflow1_int(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 2 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 2 overflows (i.e. a write to FIFO 2 fails because FIFO 2 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_overflow2_int(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 3 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 3 overflows (i.e. a write to FIFO 3 fails because FIFO 3 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_overflow3_int(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 4 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 4 overflows (i.e. a write to FIFO 4 fails because FIFO 4 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_overflow4_int(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 5 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 5 overflows (i.e. a write to FIFO 5 fails because FIFO 5 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_overflow5_int(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 6 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 6 overflows (i.e. a write to FIFO 6 fails because FIFO 6 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_overflow6_int(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 7 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 7 overflows (i.e. a write to FIFO 7 fails because FIFO 7 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_overflow7_int(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Underflow 0 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 0 underflows (i.e. a read from FIFO 0 fails because FIFO 0 is empty."]
    #[inline(always)]
    pub fn fifo_underflow0_int(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 1 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 1 underflows (i.e. a read from FIFO 1 fails because FIFO 1 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3)"]
    #[inline(always)]
    pub fn fifo_underflow1_int(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 2 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 2 underflows (i.e. a read from FIFO 2 fails because FIFO 2 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_underflow2_int(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 3 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 3 underflows (i.e. a read from FIFO 3 fails because FIFO 3 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_underflow3_int(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Underflow 4 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 4 underflows (i.e. a read from FIFO 4 fails because FIFO 4 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_underflow4_int(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Underflow 5 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 5 underflows (i.e. a read from FIFO 5 fails because FIFO 5 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_underflow5_int(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Underflow 6 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 6 underflows (i.e. a read from FIFO 6 fails because FIFO 6 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_underflow6_int(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Underflow 7 Interrupt Pending\n\nThis interrupt is set by the FIFO whenever FIFO 7 underflows (i.e. a read from FIFO 7 fails because FIFO 7 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_underflow7_int(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_0(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 0 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 0 meets the FIFO_STA_CFG.LEVEL0.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level0_int(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_1(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, FifoIntrCause_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 1 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 1 meets the FIFO_STA_CFG.LEVEL1.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3)"]
    #[inline(always)]
    pub fn fifo_level1_int(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<21, 0xf, 1, 0, u8, u8, FifoIntrCause_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<21,0xf,1,0,u8,u8,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 2 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 2 meets the FIFO_STA_CFG.LEVEL2.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_level2_int(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 3 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 3 meets the FIFO_STA_CFG.LEVEL3.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_level3_int(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 4 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 4 meets the FIFO_STA_CFG.LEVEL4.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level4_int(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 5 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 5 meets the FIFO_STA_CFG.LEVEL5.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level5_int(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 6 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 6 meets the FIFO_STA_CFG.LEVEL6.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level6_int(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<29,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO Level 7 Interrupt Pending\n\nThis level sensitive interrupt is set by the FIFO whenever FIFO 7 meets the FIFO_STA_CFG.LEVEL7.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level7_int(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_3(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FifoIntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,FifoIntrCause_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for FifoIntrCause {
    #[inline(always)]
    fn default() -> FifoIntrCause {
        <crate::RegValueT<FifoIntrCause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrOut_SPEC;
impl crate::sealed::RegSpec for TrOut_SPEC {
    type DataType = u32;
}

#[doc = "Trigger out select register"]
pub type TrOut = crate::RegValueT<TrOut_SPEC>;

impl TrOut {
    #[doc = "CTBL0 Comparator 0 Trigger\n\n It is generated by the CTBL0 Opamp0 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP0_OUT field)."]
    #[inline(always)]
    pub fn ctbl0_comp0(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL0 Comparator 1 Trigger\n\n It is generated by the CTBL0 Opamp1 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP1_OUT field)."]
    #[inline(always)]
    pub fn ctbl0_comp1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 Comparator 0 Trigger\n\n It is generated by the CTBL1 Opamp0 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP0_OUT field)."]
    #[inline(always)]
    pub fn ctbl1_comp0(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 Comparator 1 Trigger\n\n It is generated by the CTBL1 Opamp1 Comparator if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP1_OUT field)."]
    #[inline(always)]
    pub fn ctbl1_comp1(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Comparator 0 Trigger\n\nIt is set by the PTC Comparator 0 if the condition is met (i.e. PTC_STA_CFG.CFG.COMP0_OUT field)."]
    #[inline(always)]
    pub fn ptc_comp0(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Comparator 1 Interrupt Pending\n\nIt is set by the PTC Comparator 1 if the condition is met (i.e. PTC_STA_CFG.CFG.COMP1_OUT field)."]
    #[inline(always)]
    pub fn ptc_comp1(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Post Processor 0 Range Trigger\n\nIt is generated by the PTC Post Processor if the RANGE0 condition is met (i.e. PTC_PP_STRUCT0.*)."]
    #[inline(always)]
    pub fn ptc_range0(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Post Processor 1 Range Trigger\n\nIt is generated by the PTC Post Processor if the RANGE0 condition is met (i.e. PTC_PP_STRUCT1.*)."]
    #[inline(always)]
    pub fn ptc_range1(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 0 Trigger\n\nIt is generated by the DAC0 if the RANGE0 condition is met for a given channel with range 0 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_0).  The interrupt is disabled when DAC0 is configured for FW mode."]
    #[inline(always)]
    pub fn dac0_range0(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 1 Trigger\n\nIt is generated by the DAC0 if the RANGE1 condition is met for a given channel with range 1 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_1).  The interrupt is disabled when DAC0 is configured for FW mode."]
    #[inline(always)]
    pub fn dac0_range1(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 2 Trigger\n\nIt is generated by the DAC0 if the RANGE2 condition is met for a given channel with range 2 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_2).  The interrupt is disabled when DAC0 is configured for FW mode."]
    #[inline(always)]
    pub fn dac0_range2(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 End of Waveform Trigger\n\nIt is generated by DAC0 when finishing a waveform.  This condition is only used if the DAC0 channel (pointed to by the AC when triggered) is configured for LUT mode."]
    #[inline(always)]
    pub fn dac0_epoch(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_4(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Range 0 Trigger\n\nIt is generated by the DAC1 if the RANGE0 condition is met for a given channel with range 0 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_0).  The interrupt is disabled when DAC1 is configured for FW mode."]
    #[inline(always)]
    pub fn dac1_range0(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Range 1 Trigger\n\nIt is generated by the DAC1 if the RANGE1 condition is met for a given channel with range 1 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_1).  The interrupt is disabled when DAC1 is configured for FW mode."]
    #[inline(always)]
    pub fn dac1_range1(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Range 2 Trigger\n\nIt is generated by the DAC1 if the RANGE2 condition is met for a given channel with range 2 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_2).  The interrupt is disabled when DAC1 is configured for FW mode."]
    #[inline(always)]
    pub fn dac1_range2(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 End of Waveform Trigger\n\nIt is generated by DAC1 when finishing a waveform.  This condition is only used if the DAC1 channel (pointed to by the AC when triggered) is configured for LUT mode."]
    #[inline(always)]
    pub fn dac1_epoch(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 0 Trigger\n\nThis is a level sensitive trigger that is generated by the FIFO whenever FIFO 0 meets the FIFO_STA_CFG.LEVEL0.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level0(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Sequencer Done Trigger\n\nThis trigger is set by the SAR when finishing a state in the SAR sequencer table (HS or LP) where SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to STOP.  The interrupt is not generated if the SAR is configured for CONTINUOUS operation (i.e. SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to GO_TO_ENTRY_ADDRESS).  \n\nThis trigger does NOT indicate that the SAR data has been written to the FIFO (the FIFO level triggers should be used instead)."]
    #[inline(always)]
    pub fn sar_done(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Sequencer EOS Trigger\n\nThis itrigger is set by the SAR when finishing the state in the SAR sequencer table (HS or LP) where SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to GO_TO_ENTRY_ADDRESS or STOP.  \n\nThis trigger does NOT indicate that the SAR data has been written to the FIFO (the FIFO level triggers should be used instead)."]
    #[inline(always)]
    pub fn sar_eos(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 1 Trigger\n\nThis level sensitive trigger is generated by the FIFO whenever FIFO 1 meets the FIFO_STA_CFG.LEVEL1.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3)"]
    #[inline(always)]
    pub fn fifo_level1(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 0 Trigger\n\nThis trigger is set by the SAR if the RANGE0 condition is met for a given channel with range 0 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_0).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the trigger."]
    #[inline(always)]
    pub fn sar_range0(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 1 Trigger\n\nThis trigger is set by the SAR if the RANGE1 condition is met for a given channel with range 1 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_1).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the trigger."]
    #[inline(always)]
    pub fn sar_range1(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 2 Trigger\n\nThis trigger is set by the SAR if the RANGE2 condition is met for a given channel with range 2 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_2).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the trigger."]
    #[inline(always)]
    pub fn sar_range2(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 3 Trigger\n\nThis trigger is set by the SAR if the RANGE3 condition is met for a given channel with range 3 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_3).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the trigger."]
    #[inline(always)]
    pub fn sar_range3(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 2 Trigger\n\nThis level sensitive trigger is set by the FIFO whenever FIFO 2 meets the FIFO_STA_CFG.LEVEL2.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_level2(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 3 Trigger\n\nThis level sensitive trigger is set by the FIFO whenever FIFO 3 meets the FIFO_STA_CFG.LEVEL3.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)"]
    #[inline(always)]
    pub fn fifo_level3(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 4 Trigger\n\nThis level sensitive trigger is set by the FIFO whenever FIFO 4 meets the FIFO_STA_CFG.LEVEL4.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level4(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 5 Trigger\n\nThis level sensitive trigger is set by the FIFO whenever FIFO 5 meets the FIFO_STA_CFG.LEVEL5.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level5(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 6 Trigger\n\nThis level sensitive trigger is set by the FIFO whenever FIFO 6 meets the FIFO_STA_CFG.LEVEL6.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level6(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 7 Trigger\n\nThis level sensitive trigger is set by the FIFO whenever FIFO 7 meets the FIFO_STA_CFG.LEVEL7.LEVEL condition.\n\nThis trigger is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)"]
    #[inline(always)]
    pub fn fifo_level7(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Autonomus Controller Trigger\n\nThis trigger is set by the Autonomus Controller whenever executing a state with  ACTRLR.TIMER_TABLE_STRUCT.TT_CFG1.INTR_SET=1."]
    #[inline(always)]
    pub fn ac(self) -> crate::common::RegisterFieldBool<31, 1, 0, TrOut_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, TrOut_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrOut {
    #[inline(always)]
    fn default() -> TrOut {
        <crate::RegValueT<TrOut_SPEC> as RegisterValue<_>>::new(0)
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
    #[doc = "CTBL0 Comparator 0 Interrupt Request\n\nCTBL0 COMP0 Interrupt: hardware sets this interrupt  if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP0_OUT field). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ctbl0_comp0(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL0 Comparator 1 Interrupt Request\n\nCTBL0 COMP1 Interrupt: hardware sets this interrupt  if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP1_OUT field). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ctbl0_comp1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 Comparator 0 Interrupt Request\n\nCTBL1 COMP0 Interrupt: hardware sets this interrupt  if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP0_OUT field). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ctbl1_comp0(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CTBL1 Comparator 1 Interrupt Request\n\nCTBL1 COMP1 Interrupt: hardware sets this interrupt  if the condition is met (i.e. CTBL_STA_CFG.CFG.COMP1_OUT field). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ctbl1_comp1(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Comparator 0 Interrupt Request\n\nPTC COMP0 Interrupt: hardware sets this interrupt  if the condition is met (i.e. PTC_STA_CFG.CFG.COMP0_OUT field). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ptc_comp0(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Comparator 1 Interrupt Request\n\nPTC COMP1 Interrupt: hardware sets this interrupt  if the condition is met (i.e. PTC_STA_CFG.CFG.COMP1_OUT field). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ptc_comp1(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Post Processor 0 Range Interrupt Request\n\nPTC RANGE0 Interrupt: hardware sets this interrupt  if the PTC Post Processor RANGE0 condition is met (i.e. PTC_PP_STRUCT0.*). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ptc_range0(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "PTC Post Processor 1 Range Interrupt Request\n\nPTC RANGE1 Interrupt: hardware sets this interrupt  if the PTC Post Processor RANGE1 condition is met (i.e. PTC_PP_STRUCT1.*). Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn ptc_range1(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 0 Interrupt Request\n\nDAC0 RANGE0 Interrupt: hardware sets this interrupt if the DAC0 RANGE0 condition is met for a given channel with range 0 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_0).  The interrupt is disabled when DAC0 is configured for FW mode.  Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac0_range0(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 1 Interrupt Request\n\nDAC0 RANGE1 Interrupt: hardware sets this interrupt if the DAC0 RANGE1 condition is met for a given channel with range 1 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_1).  The interrupt is disabled when DAC0 is configured for FW mode.  Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac0_range1(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Range 2 Interrupt Request\n\nDAC0 RANGE2 Interrupt: hardware sets this interrupt if the DAC0 RANGE2 condition is met for a given channel with range 2 status enabled (i.e. DAC0_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_2).  The interrupt is disabled when DAC0 is configured for FW mode.  Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac0_range2(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 End of Waveform Interrupt Request\n\nDAC0 EPOCH Interrupt: hardware sets this interrupt when DAC0 finishes a waveform.  This condition is only used if the DAC0 channel (pointed to by the AC when triggered) is configured for LUT mode.  Write a \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac0_epoch(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC0 Empty Interrupt Request\n\nDAC0 Empty Interrupt:  hardware sets this interrupt when DAC0 empties the contents of its FW_DAC_VAL register.  This interrupt is only generated if DAC0 is configured for FW operation (ACTRLR.TIMER_TABLE_STRUCT.TT_CFG3.DAC0_CHANNEL=FW_CHANNEL.  Write a \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac0_empty(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Range 0 Interrupt Request\n\nDAC1 RANGE0 Interrupt: hardware sets this interrupt if the DAC1 RANGE0 condition is met for a given channel with range 0 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_0).  The interrupt is disabled when DAC1 is configured for FW mode.  Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac1_range0(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Range 1 Interrupt Request\n\nDAC1 RANGE1 Interrupt: hardware sets this interrupt if the DAC0 RANGE1 condition is met for a given channel with range 1 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_1).  The interrupt is disabled when DAC1 is configured for FW mode.  Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac1_range1(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Range 2 Interrupt Request\n\nDAC1 RANGE2 Interrupt: hardware sets this interrupt if the DAC1 RANGE2 condition is met for a given channel with range 2 status enabled (i.e. DAC1_STA_CFG.CHAN_CFG.STATUS_SEL=STATUS_2).  The interrupt is disabled when DAC1 is configured for FW mode.  Write with \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac1_range2(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 End of Waveform Interrupt Request\n\nDAC1 EPOCH Interrupt: hardware sets this interrupt when DAC1 finishes a waveform.  This condition is only used if the DAC1 channel (pointed to by the AC when triggered) is configured for LUT mode.  Write a \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac1_epoch(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "DAC1 Empty Interrupt Request\n\nDAC1 Empty Interrupt:  hardware sets this interrupt when DAC1 empties the contents of its FW_DAC_VAL register.  This interrupt is only generated if DAC1 is configured for FW operation (ACTRLR.TIMER_TABLE_STRUCT.TT_CFG3.DAC1_CHANNEL=FW_CHANNEL.  Write a \'1\' to clear bit."]
    #[inline(always)]
    pub fn dac1_empty(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Sequencer Done Interrupt Request\n\nSAR Done Interrupt: hardware sets this interrupt when the SAR finishes a state in the SAR sequencer table (HS or LP) where SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to STOP.  The interrupt is not generated if the SAR is configured for CONTINUOUS operation (i.e. SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to GO_TO_ENTRY_ADDRESS).  \n\nThis interrupt does NOT indicate that the SAR data has been written to the FIFO (the FIFO level interrupts should be used instead). \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_done(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Sequencer EOS Interrupt Request\n\nSAR Sequencer EOS Interrupt: hardware sets this interrupt when the SAR finishes the state in the SAR sequencer table (HS or LP) where SAR.SEQ_HS(LP)_DATA.NEXT_STATE is set to GO_TO_ENTRY_ADDRESS or STOP.  \n\nThis interrupt does NOT indicate that the SAR data has been written to the FIFO (the FIFO level interrupts should be used instead). \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_eos(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Result Interrupt Request\n\nSAR Result Interrupt: hardware sets this interrupt when the SAR channel writes data into its associated result register.  Firmware must read SAR_STA_CFG.CHAN_RESULT_UPDATED to determine which channel generated the interrupt.\n\nThe corresponding bit in SAR_STA_CFG.CHAN_RESULT_MASK must be set in order for the SAR to generate the interrupt source.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_result(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 0 detection Interrupt Request\n\nSAR Range 0 Interrupt: hardware sets this interrupt when the SAR RANGE0 condition is met for a given channel with range 0 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_0).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_range0(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 1 detection Interrupt Request\n\nSAR Range 1 Interrupt: hardware sets this interrupt when the SAR RANGE1 condition is met for a given channel with range 1 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_1).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_range1(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range2 detection Interrupt Request\n\nSAR Range 2 Interrupt: hardware sets this interrupt when the SAR RANGE2 condition is met for a given channel with range 2 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_2).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_range2(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SAR Range 3 detection Interrupt Request\n\nSAR Range 3 Interrupt: hardware sets this interrupt when the SAR RANGE3 condition is met for a given channel with range 3 status enabled (i.e. SAR_STA_CFG.GPIO(MUX)_CHAN_CFG.STATUS_SEL=STATUS_STRUCT_3).   Firmware must read SAR_STA_CFG.RANGE_STATUS to determine which channel generated the interrupt.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_range3(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIR0 Result Interrupt Request\n\nSAR FIR0 Result Interrupt: hardware sets this interrupt when SAR FIR0 generates a new result.\n\nThe corresponding bit in SAR_STA_CFG.FIR_RESULT_MASK must be set in order for the FIR to generate the interrupt source.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_fir0_result(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIR1 Result Interrupt Request\n\nSAR FIR1 Result Interrupt: hardware sets this interrupt when SAR FIR1 generates a new result.\n\nThe corresponding bit in SAR_STA_CFG.FIR_RESULT_MASK must be set in order for the FIR to generate the interrupt source.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn sar_fir1_result(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd(
        self,
    ) -> crate::common::RegisterField<27, 0xf, 1, 0, u8, u8, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<27,0xf,1,0,u8,u8,Intr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Autonomus Controller Interrupt Request\n\nAC Interrupt: hardware sets this interrupt when the Autonomus Controller executes a state with  ACTRLR.TIMER_TABLE_STRUCT.TT_CFG1.INTR_SET=1."]
    #[inline(always)]
    pub fn ac(self) -> crate::common::RegisterFieldBool<31, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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

#[doc = "Interrupt request set register"]
pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

impl IntrSet {
    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl0_comp0_set(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl0_comp1_set(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl1_comp0_set(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl1_comp1_set(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_comp0_set(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_comp1_set(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_range0_set(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_range1_set(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_range0_set(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_range1_set(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_range2_set(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_epoch_set(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_empty_set(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_range0_set(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_range1_set(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_range2_set(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_epoch_set(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_empty_set(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_done_set(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_eos_set(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_result_set(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range0_set(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range1_set(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range2_set(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range3_set(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_fir0_result_set(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_fir1_result_set(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn rsvd(
        self,
    ) -> crate::common::RegisterField<27, 0xf, 1, 0, u8, u8, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterField::<27,0xf,1,0,u8,u8,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ac_set(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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

#[doc = "Interrupt request mask"]
pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

impl IntrMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl0_comp0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl0_comp1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl1_comp0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ctbl1_comp1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_comp0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_comp1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_range0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ptc_range1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_range0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_range1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_range2_mask(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_epoch_mask(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac0_empty_mask(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_range0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_range1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_range2_mask(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_epoch_mask(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn dac1_empty_mask(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_done_mask(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_eos_mask(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_result_mask(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range2_mask(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_range3_mask(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_fir0_result_mask(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn sar_fir1_result_mask(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn rsvd(
        self,
    ) -> crate::common::RegisterField<27, 0xf, 1, 0, u8, u8, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterField::<27,0xf,1,0,u8,u8,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ac_mask(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "Interrupt request masked"]
pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

impl IntrMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ctbl0_comp0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ctbl0_comp1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ctbl1_comp0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ctbl1_comp1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ptc_comp0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ptc_comp1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ptc_range0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ptc_range1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac0_range0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac0_range1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac0_range2_masked(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac0_epoch_masked(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac0_empty_masked(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac1_range0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac1_range1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac1_range2_masked(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac1_epoch_masked(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn dac1_empty_masked(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_done_masked(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<18,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_eos_masked(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<19,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_result_masked(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_range0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_range1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<22,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_range2_masked(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_range3_masked(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_fir0_result_masked(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn sar_fir1_result_masked(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn rsvd(
        self,
    ) -> crate::common::RegisterField<27, 0xf, 1, 0, u8, u8, IntrMasked_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<27,0xf,1,0,u8,u8,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ac_masked(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
pub struct FifoIntr_SPEC;
impl crate::sealed::RegSpec for FifoIntr_SPEC {
    type DataType = u32;
}

#[doc = "FIFO Interrupt request register"]
pub type FifoIntr = crate::RegValueT<FifoIntr_SPEC>;

impl FifoIntr {
    #[doc = "FIFO Overflow 0 Interrupt Request\n\nFIFO Overflow 0 Interrupt: hardware sets this interrupt whenever FIFO 0 overflows (i.e. a write to FIFO 0 fails because FIFO 0 is full).\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow0(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 1 Interrupt Request\n\nFIFO Overflow 1 Interrupt: hardware sets this interrupt whenever FIFO 1 overflows (i.e. a write to FIFO 1 fails because FIFO 1 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 2 Interrupt Request\n\nFIFO Overflow 2 Interrupt: hardware sets this interrupt whenever FIFO 2 overflows (i.e. a write to FIFO 2 fails because FIFO 2 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3) \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow2(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 3 Interrupt Request\n\nFIFO Overflow 3 Interrupt: hardware sets this interrupt whenever FIFO 3 overflows (i.e. a write to FIFO 3 fails because FIFO 3 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3) \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow3(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 4 Interrupt Request\n\nFIFO Overflow 4 Interrupt: hardware sets this interrupt whenever FIFO 4 overflows (i.e. a write to FIFO 4 fails because FIFO 4 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3) \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow4(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 5 Interrupt Request\n\nFIFO Overflow 5 Interrupt: hardware sets this interrupt whenever FIFO 5 overflows (i.e. a write to FIFO 5 fails because FIFO 5 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3) \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow5(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 6 Interrupt Request\n\nFIFO Overflow 6 Interrupt: hardware sets this interrupt whenever FIFO 6 overflows (i.e. a write to FIFO 6 fails because FIFO 6 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3) \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow6(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 7 Interrupt Request\n\nFIFO Overflow 7 Interrupt: hardware sets this interrupt whenever FIFO 7 overflows (i.e. a write to FIFO 7 fails because FIFO 7 is full).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3) \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_overflow7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Underflow 0 Interrupt Request\n\nFIFO Underflow 0 Interrupt: hardware sets this interrupt whenever FIFO 0 underflows (i.e. a read from FIFO 0 fails because FIFO 0 is empty.\n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow0(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 1 Interrupt Request\n\nFIFO Underflow 1 Interrupt: hardware sets this interrupt whenever FIFO 1 underflows (i.e. a read from FIFO 1 fails because FIFO 1 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow1(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, FifoIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Overflow 2 Interrupt Request\n\nFIFO Overflow 2 Interrupt: hardware sets this interrupt whenever FIFO 2 underflows (i.e. a read from FIFO 2 fails because FIFO 2 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow2(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 3 Interrupt Request\n\nFIFO Overflow 3 Interrupt: hardware sets this interrupt whenever FIFO 3 underflows (i.e. a read from FIFO 3 fails because FIFO 3 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow3(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 4 Interrupt Request\n\nFIFO Overflow 4 Interrupt: hardware sets this interrupt whenever FIFO 4 underflows (i.e. a read from FIFO 4 fails because FIFO 4 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow4(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 5 Interrupt Request\n\nFIFO Overflow 5 Interrupt: hardware sets this interrupt whenever FIFO 5 underflows (i.e. a read from FIFO 5 fails because FIFO 5 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow5(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 6 Interrupt Request\n\nFIFO Overflow 6 Interrupt: hardware sets this interrupt whenever FIFO 6 underflows (i.e. a read from FIFO 6 fails because FIFO 6 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow6(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Overflow 7 Interrupt Request\n\nFIFO Overflow 7 Interrupt: hardware sets this interrupt whenever FIFO 7 underflows (i.e. a read from FIFO 7 fails because FIFO 7 is empty).\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nWrite a \'1\' to clear bit."]
    #[inline(always)]
    pub fn fifo_underflow7(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_0(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Level 0 Interrupt Request\n\nFIFO Level 0 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 0 meets the FIFO_STA_CFG.LEVEL0.LEVEL condition.\n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL0.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level0(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_1(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Level 1 Interrupt Request\n\nFIFO Level 1 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 1 meets the FIFO_STA_CFG.LEVEL1.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=1,2, or 3) \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL1.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level1(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<21, 0xf, 1, 0, u8, u8, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterField::<21,0xf,1,0,u8,u8,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "FIFO Level 2 Interrupt Request\n\nFIFO Level 2 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 2 meets the FIFO_STA_CFG.LEVEL2.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)  \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL2.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level2(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 3 Interrupt Request\n\nFIFO Level 3 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 3 meets the FIFO_STA_CFG.LEVEL3.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=2, or 3)  \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL3.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level3(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 4 Interrupt Request\n\nFIFO Level 4 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 4 meets the FIFO_STA_CFG.LEVEL4.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL4.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level4(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 5 Interrupt Request\n\nFIFO Level 5 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 5 meets the FIFO_STA_CFG.LEVEL5.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL5.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level5(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 6 Interrupt Request\n\nFIFO Level 6 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 6 meets the FIFO_STA_CFG.LEVEL6.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL6.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level6(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<29, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "FIFO Level 7 Interrupt Request\n\nFIFO Level 7 Interrupt: hardware sets this level sensitive interrupt whenever FIFO 7 meets the FIFO_STA_CFG.LEVEL7.LEVEL condition.\n\nThis interrupt is only generated if the FIFO is configured for multiple FIFOs (i.e. FIFO_STA_CFG.CFG.SEL=3)  \n\nThis interrupt is only cleared when the contents of FIFO drop below the FIFO_STA_CFG.LEVEL7.LEVEL condition."]
    #[inline(always)]
    pub fn fifo_level7(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, FifoIntr_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30, 1, 0, FifoIntr_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_3(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FifoIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,FifoIntr_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow0_set(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow1_set(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow2_set(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow3_set(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow4_set(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow5_set(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow6_set(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_overflow7_set(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow0_set(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow1_set(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow2_set(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow3_set(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow4_set(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow5_set(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow6_set(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_underflow7_set(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn rsvd_0(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level0_set(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn rsvd_1(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, FifoIntrSet_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level1_set(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<21, 0xf, 1, 0, u8, u8, FifoIntrSet_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<21,0xf,1,0,u8,u8,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level2_set(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level3_set(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level4_set(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level5_set(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level6_set(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn fifo_level7_set(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write this field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn rsvd_3(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FifoIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,FifoIntrSet_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow2_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow3_mask(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow4_mask(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow5_mask(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow6_mask(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_overflow7_mask(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow2_mask(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow3_mask(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow4_mask(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow5_mask(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow6_mask(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_underflow7_mask(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn rsvd_0(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level0_mask(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn rsvd_1(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, FifoIntrMask_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level1_mask(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<21, 0xf, 1, 0, u8, u8, FifoIntrMask_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<21,0xf,1,0,u8,u8,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level2_mask(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level3_mask(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level4_mask(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level5_mask(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level6_mask(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn fifo_level7_mask(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask for corresponding field in INTR register."]
    #[inline(always)]
    pub fn rsvd_3(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FifoIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,FifoIntrMask_SPEC,crate::common::RW>::from_register(self,0)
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
    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow2_masked(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow3_masked(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow4_masked(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow5_masked(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow6_masked(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_overflow7_masked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow2_masked(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow3_masked(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow4_masked(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow5_masked(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow6_masked(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_underflow7_masked(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn rsvd_0(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level0_masked(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn rsvd_1(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, FifoIntrMasked_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level1_masked(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<21, 0xf, 1, 0, u8, u8, FifoIntrMasked_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<21,0xf,1,0,u8,u8,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level2_masked(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level3_masked(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level4_masked(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level5_masked(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level6_masked(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<29,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn fifo_level7_masked(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical AND of corresponding INTR and INTR_MASK fields."]
    #[inline(always)]
    pub fn rsvd_3(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FifoIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,FifoIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for FifoIntrMasked {
    #[inline(always)]
    fn default() -> FifoIntrMasked {
        <crate::RegValueT<FifoIntrMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc = "FIFO Static configuration"]
#[non_exhaustive]
pub struct _Sta;

#[doc = "FIFO Static configuration"]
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

    #[doc = "FIFO configuration register."]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<sta::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "FIFO mode register."]
    #[inline(always)]
    pub const fn mode(&self) -> &'static crate::common::Reg<sta::Mode_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<sta::Mode_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "FIFO mode status register."]
    #[inline(always)]
    pub const fn mode_status(
        &self,
    ) -> &'static crate::common::Reg<sta::ModeStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<sta::ModeStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "FIFO level register."]
    #[inline(always)]
    pub const fn level(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<sta::Level_SPEC, crate::common::RW>,
        8,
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
        crate::common::Reg<sta::RdData_SPEC, crate::common::R>,
        8,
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
        crate::common::Reg<sta::Used_SPEC, crate::common::R>,
        8,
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
        crate::common::Reg<sta::Status_SPEC, crate::common::R>,
        8,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x70usize))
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

    #[doc = "FIFO configuration register."]
    pub type Cfg = crate::RegValueT<Cfg_SPEC>;

    impl Cfg {
        #[doc = "FIFO Configuration Selection\n0: FIFO configured for one 512 Entry FIFO (FIFO 0)\n1: FIFO configured for two 256 Entry FIFOs: (FIFO 0-1)\n2: FIFO configured for four 128 Entry FIFOs: (FIFO 0-3)\n3: FIFO configured for eight 64 Entry FIFOs: (FIFO 0-7)"]
        #[inline(always)]
        pub fn sel(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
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
    pub struct Mode_SPEC;
    impl crate::sealed::RegSpec for Mode_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO mode register."]
    pub type Mode = crate::RegValueT<Mode_SPEC>;

    impl Mode {
        #[doc = "FIFO Read Lockout enable.  This bit must be set before the chip mode transitions from active to deepsleep.  This bit must be cleared before the system reads the FIFO.  After changing the state of this bit, FW must poll MODE_STATUS.READ_LOCKOUT to determine when Lockout change takes effect.\n0: Read Lockout disabled, FIFO contents can be read.\n1: Read Lockout enabled, FIFO contents cannot be read."]
        #[inline(always)]
        pub fn rd_lockout_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Mode_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Mode_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Mode {
        #[inline(always)]
        fn default() -> Mode {
            <crate::RegValueT<Mode_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ModeStatus_SPEC;
    impl crate::sealed::RegSpec for ModeStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "FIFO mode status register."]
    pub type ModeStatus = crate::RegValueT<ModeStatus_SPEC>;

    impl ModeStatus {
        #[doc = "FIFO Read Lockout status. \n0: FIFO is not in Read Lockout mode.  The system can read the contents of the FIFO.\n1: FIFO is in Read Lockout mode.  The chip can enter deepsleep mode."]
        #[inline(always)]
        pub fn rd_lockout(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ModeStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,ModeStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ModeStatus {
        #[inline(always)]
        fn default() -> ModeStatus {
            <crate::RegValueT<ModeStatus_SPEC> as RegisterValue<_>>::new(0)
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
        ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, Level_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,Level_SPEC,crate::common::RW>::from_register(self,0)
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
        #[doc = "SAR 32-bit result."]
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
            RdData_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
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
        ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Used_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Used_SPEC,crate::common::R>::from_register(self,0)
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
        ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "FIFO write pointer: FIFO location at which a new data is written by the hardware.\n\nNote: This functionality is intended for debugging purposes."]
        #[inline(always)]
        pub fn wr_ptr(
            self,
        ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x1ff,1,0,u16,u16,Status_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
