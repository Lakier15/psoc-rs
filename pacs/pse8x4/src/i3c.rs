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
#[doc = r"I3C controller top"]
unsafe impl ::core::marker::Send for super::I3C {}
unsafe impl ::core::marker::Sync for super::I3C {}
impl super::I3C {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "I3C Block Control"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<self::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1024usize),
            )
        }
    }

    #[doc = "This register provides additional status information when functioning as a Target."]
    #[inline(always)]
    pub const fn tgt_status(
        &self,
    ) -> &'static crate::common::Reg<self::TgtStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TgtStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1048usize),
            )
        }
    }

    #[doc = "This register provides additional information on GETSTATUS CCCs received when functioning as a Target."]
    #[inline(always)]
    pub const fn ccc_getstatus(
        &self,
    ) -> &'static crate::common::Reg<self::CccGetstatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CccGetstatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1060usize),
            )
        }
    }

    #[doc = "Controls the Counter used for timestamping I3C-relevant events, especially when communicating with Asynchronous Timing Control Mode 0 enabled."]
    #[inline(always)]
    pub const fn timing_cnt_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::TimingCntCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TimingCntCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1068usize),
            )
        }
    }

    #[doc = "Most Significant Bits of the Counter"]
    #[inline(always)]
    pub const fn timing_cnt0(
        &self,
    ) -> &'static crate::common::Reg<self::TimingCnt0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TimingCnt0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1072usize),
            )
        }
    }

    #[doc = "Least Significant Bits of the Counter"]
    #[inline(always)]
    pub const fn timing_cnt1(
        &self,
    ) -> &'static crate::common::Reg<self::TimingCnt1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TimingCnt1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1076usize),
            )
        }
    }

    #[doc = "registers in I3C IP core"]
    #[inline(always)]
    pub const fn core(self) -> crate::i3c::Core {
        unsafe { crate::i3c::_Core::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl_SPEC;
impl crate::sealed::RegSpec for Ctrl_SPEC {
    type DataType = u32;
}

#[doc = "I3C Block Control"]
pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

impl Ctrl {
    #[doc = "I3C Block Pre-Enable\n\nWhen disabled, all write accesses to the I3C configuration registeres are ignored.\nEnable this preior to starting the configuration of the I3C block.\n\nValues:\n    0x0: Disable the I3C block\n    0x1: Pre-Enable the I3C block"]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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
pub struct TgtStatus_SPEC;
impl crate::sealed::RegSpec for TgtStatus_SPEC {
    type DataType = u32;
}

#[doc = "This register provides additional status information when functioning as a Target."]
pub type TgtStatus = crate::RegValueT<TgtStatus_SPEC>;

impl TgtStatus {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn wakeup(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TgtStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, TgtStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "<HIDDEN>"]
    #[inline(always)]
    pub fn i2c_glitch_filter_en(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, TgtStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, TgtStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ibi_payload_size(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TgtStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,TgtStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TgtStatus {
    #[inline(always)]
    fn default() -> TgtStatus {
        <crate::RegValueT<TgtStatus_SPEC> as RegisterValue<_>>::new(65792)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CccGetstatus_SPEC;
impl crate::sealed::RegSpec for CccGetstatus_SPEC {
    type DataType = u32;
}

#[doc = "This register provides additional information on GETSTATUS CCCs received when functioning as a Target."]
pub type CccGetstatus = crate::RegValueT<CccGetstatus_SPEC>;

impl CccGetstatus {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn pending_int(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, CccGetstatus_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,CccGetstatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn act_mode(
        self,
    ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, CccGetstatus_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3,1,0,u8,u8,CccGetstatus_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CccGetstatus {
    #[inline(always)]
    fn default() -> CccGetstatus {
        <crate::RegValueT<CccGetstatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TimingCntCtrl_SPEC;
impl crate::sealed::RegSpec for TimingCntCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Controls the Counter used for timestamping I3C-relevant events, especially when communicating with Asynchronous Timing Control Mode 0 enabled."]
pub type TimingCntCtrl = crate::RegValueT<TimingCntCtrl_SPEC>;

impl TimingCntCtrl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn cnt_reset(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, TimingCntCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,TimingCntCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn cnt_enable(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TimingCntCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,TimingCntCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TimingCntCtrl {
    #[inline(always)]
    fn default() -> TimingCntCtrl {
        <crate::RegValueT<TimingCntCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TimingCnt0_SPEC;
impl crate::sealed::RegSpec for TimingCnt0_SPEC {
    type DataType = u32;
}

#[doc = "Most Significant Bits of the Counter"]
pub type TimingCnt0 = crate::RegValueT<TimingCnt0_SPEC>;

impl TimingCnt0 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn timing_counter_msb(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TimingCnt0_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TimingCnt0_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TimingCnt0 {
    #[inline(always)]
    fn default() -> TimingCnt0 {
        <crate::RegValueT<TimingCnt0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TimingCnt1_SPEC;
impl crate::sealed::RegSpec for TimingCnt1_SPEC {
    type DataType = u32;
}

#[doc = "Least Significant Bits of the Counter"]
pub type TimingCnt1 = crate::RegValueT<TimingCnt1_SPEC>;

impl TimingCnt1 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn timing_counter_lsb(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TimingCnt1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TimingCnt1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TimingCnt1 {
    #[inline(always)]
    fn default() -> TimingCnt1 {
        <crate::RegValueT<TimingCnt1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc = "registers in I3C IP core"]
#[non_exhaustive]
pub struct _Core;

#[doc = "registers in I3C IP core"]
pub type Core = &'static _Core;

unsafe impl ::core::marker::Sync for _Core {}
impl _Core {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Device Control Register"]
    #[inline(always)]
    pub const fn device_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::DeviceCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DeviceCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Device Address Register"]
    #[inline(always)]
    pub const fn device_addr(
        &self,
    ) -> &'static crate::common::Reg<core::DeviceAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DeviceAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "COMMAND_QUEUE_PORT"]
    #[inline(always)]
    pub const fn command_queue_port(
        &self,
    ) -> &'static crate::common::Reg<core::CommandQueuePort_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::CommandQueuePort_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "RESPONSE_QUEUE_PORT"]
    #[inline(always)]
    pub const fn response_queue_port(
        &self,
    ) -> &'static crate::common::Reg<core::ResponseQueuePort_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::ResponseQueuePort_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Transmit/Receive Data Port Register"]
    #[inline(always)]
    pub const fn tx_rx_data_port(
        &self,
    ) -> &'static crate::common::Reg<core::TxRxDataPort_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TxRxDataPort_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "In-Band Interrupt Queue Data Register"]
    #[inline(always)]
    pub const fn ibi_queue_data(
        &self,
    ) -> &'static crate::common::Reg<core::IbiQueueData_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::IbiQueueData_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Queue Threshold Control Register"]
    #[inline(always)]
    pub const fn queue_thld_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::QueueThldCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::QueueThldCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Data Buffer Threshold Control Register"]
    #[inline(always)]
    pub const fn data_buffer_thld_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::DataBufferThldCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DataBufferThldCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "IBI Queue Control Register"]
    #[inline(always)]
    pub const fn ibi_queue_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::IbiQueueCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::IbiQueueCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Reset Control Register"]
    #[inline(always)]
    pub const fn reset_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::ResetCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ResetCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Target Event Status Register"]
    #[inline(always)]
    pub const fn tgt_event_status(
        &self,
    ) -> &'static crate::common::Reg<core::TgtEventStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TgtEventStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Reset Control Register"]
    #[inline(always)]
    pub const fn intr_status(
        &self,
    ) -> &'static crate::common::Reg<core::IntrStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::IntrStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "Interrupt Status Enable Register."]
    #[inline(always)]
    pub const fn intr_status_en(
        &self,
    ) -> &'static crate::common::Reg<core::IntrStatusEn_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::IntrStatusEn_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Interrupt Signal Enable Register"]
    #[inline(always)]
    pub const fn intr_signal_en(
        &self,
    ) -> &'static crate::common::Reg<core::IntrSignalEn_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::IntrSignalEn_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Interrupt Force Enable Register"]
    #[inline(always)]
    pub const fn intr_force(
        &self,
    ) -> &'static crate::common::Reg<core::IntrForce_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::IntrForce_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "Queue Status Level Register."]
    #[inline(always)]
    pub const fn queue_status_level(
        &self,
    ) -> &'static crate::common::Reg<core::QueueStatusLevel_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::QueueStatusLevel_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "Data Buffer Status Level Register."]
    #[inline(always)]
    pub const fn data_buffer_status_level(
        &self,
    ) -> &'static crate::common::Reg<core::DataBufferStatusLevel_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DataBufferStatusLevel_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Present State Register"]
    #[inline(always)]
    pub const fn present_state(
        &self,
    ) -> &'static crate::common::Reg<core::PresentState_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::PresentState_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "Device Operating Status Register."]
    #[inline(always)]
    pub const fn ccc_device_status(
        &self,
    ) -> &'static crate::common::Reg<core::CccDeviceStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::CccDeviceStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Pointer for Device Address Table"]
    #[inline(always)]
    pub const fn device_addr_table_pointer(
        &self,
    ) -> &'static crate::common::Reg<core::DeviceAddrTablePointer_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DeviceAddrTablePointer_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(92usize),
            )
        }
    }

    #[doc = "Pointer for Device Characteristics Table"]
    #[inline(always)]
    pub const fn dev_char_table_pointer(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTablePointer_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevCharTablePointer_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "Pointer for Vendor Specific Registers."]
    #[inline(always)]
    pub const fn vendor_specific_reg_pointer(
        &self,
    ) -> &'static crate::common::Reg<core::VendorSpecificRegPointer_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::VendorSpecificRegPointer_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "I3C  MIPI Manufacturer ID Register"]
    #[inline(always)]
    pub const fn tgt_mipi_id_value(
        &self,
    ) -> &'static crate::common::Reg<core::TgtMipiIdValue_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TgtMipiIdValue_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "I3C Normal Provisional ID Register"]
    #[inline(always)]
    pub const fn tgt_pid_value(
        &self,
    ) -> &'static crate::common::Reg<core::TgtPidValue_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TgtPidValue_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(116usize),
            )
        }
    }

    #[doc = "I3C Target Characteristic Register."]
    #[inline(always)]
    pub const fn tgt_char_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::TgtCharCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TgtCharCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(120usize),
            )
        }
    }

    #[doc = "I3C Max Write/Read Length Register."]
    #[inline(always)]
    pub const fn tgt_max_len(
        &self,
    ) -> &'static crate::common::Reg<core::TgtMaxLen_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::TgtMaxLen_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(124usize),
            )
        }
    }

    #[doc = "MXDS Maximum Read Turnaround Time."]
    #[inline(always)]
    pub const fn max_read_turnaround(
        &self,
    ) -> &'static crate::common::Reg<core::MaxReadTurnaround_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::MaxReadTurnaround_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Maximum Data Speed Register"]
    #[inline(always)]
    pub const fn max_data_speed(
        &self,
    ) -> &'static crate::common::Reg<core::MaxDataSpeed_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::MaxDataSpeed_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Target Interrupt Request Register"]
    #[inline(always)]
    pub const fn tgt_intr_req(
        &self,
    ) -> &'static crate::common::Reg<core::TgtIntrReq_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TgtIntrReq_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(140usize),
            )
        }
    }

    #[doc = "Target Interrupt Request Data Register"]
    #[inline(always)]
    pub const fn tgt_tir_data(
        &self,
    ) -> &'static crate::common::Reg<core::TgtTirData_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TgtTirData_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(148usize),
            )
        }
    }

    #[doc = "Target IBI Response Register"]
    #[inline(always)]
    pub const fn tgt_ibi_resp(
        &self,
    ) -> &'static crate::common::Reg<core::TgtIbiResp_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::TgtIbiResp_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(152usize),
            )
        }
    }

    #[doc = "Device Control Extended Register"]
    #[inline(always)]
    pub const fn device_ctrl_extended(
        &self,
    ) -> &'static crate::common::Reg<core::DeviceCtrlExtended_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DeviceCtrlExtended_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(176usize),
            )
        }
    }

    #[doc = "SCL I3C Open Drain Timing Register"]
    #[inline(always)]
    pub const fn scl_i3c_od_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SclI3COdTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclI3COdTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(180usize),
            )
        }
    }

    #[doc = "SCL I3C Push Pull Timing Register"]
    #[inline(always)]
    pub const fn scl_i3c_pp_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SclI3CPpTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclI3CPpTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(184usize),
            )
        }
    }

    #[doc = "SCL I2C Fast Mode Timing Register"]
    #[inline(always)]
    pub const fn scl_i2c_fm_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SclI2CFmTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclI2CFmTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(188usize),
            )
        }
    }

    #[doc = "SCL I2C Fast Mode Plus Timing Register"]
    #[inline(always)]
    pub const fn scl_i2c_fmp_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SclI2CFmpTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclI2CFmpTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(192usize),
            )
        }
    }

    #[doc = "SCL Extended Low Count Timing Register."]
    #[inline(always)]
    pub const fn scl_ext_lcnt_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SclExtLcntTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclExtLcntTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(200usize),
            )
        }
    }

    #[doc = "SCL Termination Bit Low Count Timing Register"]
    #[inline(always)]
    pub const fn scl_ext_termn_lcnt_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SclExtTermnLcntTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclExtTermnLcntTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(204usize),
            )
        }
    }

    #[doc = "SDA Hold and Mode Switch Delay Timing Register"]
    #[inline(always)]
    pub const fn sda_hold_switch_dly_timing(
        &self,
    ) -> &'static crate::common::Reg<core::SdaHoldSwitchDlyTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SdaHoldSwitchDlyTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(208usize),
            )
        }
    }

    #[doc = "Bus Free and Available Timing Register"]
    #[inline(always)]
    pub const fn bus_free_avail_timing(
        &self,
    ) -> &'static crate::common::Reg<core::BusFreeAvailTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BusFreeAvailTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(212usize),
            )
        }
    }

    #[doc = "Bus Idle Timing Register"]
    #[inline(always)]
    pub const fn bus_idle_timing(
        &self,
    ) -> &'static crate::common::Reg<core::BusIdleTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BusIdleTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(216usize),
            )
        }
    }

    #[doc = "SCL LOW Controller Timeout"]
    #[inline(always)]
    pub const fn scl_low_ctr_ext_timeout(
        &self,
    ) -> &'static crate::common::Reg<core::SclLowCtrExtTimeout_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SclLowCtrExtTimeout_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(220usize),
            )
        }
    }

    #[doc = "Release SDA count value."]
    #[inline(always)]
    pub const fn release_sda_timing(
        &self,
    ) -> &'static crate::common::Reg<core::ReleaseSdaTiming_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ReleaseSdaTiming_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(236usize),
            )
        }
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 0 TX Data Port Register"]
    #[inline(always)]
    pub const fn ext_tx_data_port_0(
        &self,
    ) -> &'static crate::common::Reg<core::ExtTxDataPort0_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::ExtTxDataPort0_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(304usize),
            )
        }
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 1 TX Data Port Register"]
    #[inline(always)]
    pub const fn ext_tx_data_port_1(
        &self,
    ) -> &'static crate::common::Reg<core::ExtTxDataPort1_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::ExtTxDataPort1_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(308usize),
            )
        }
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 2 TX Data Port Register"]
    #[inline(always)]
    pub const fn ext_tx_data_port_2(
        &self,
    ) -> &'static crate::common::Reg<core::ExtTxDataPort2_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::ExtTxDataPort2_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(312usize),
            )
        }
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 3 TX Data Port Register"]
    #[inline(always)]
    pub const fn ext_tx_data_port_3(
        &self,
    ) -> &'static crate::common::Reg<core::ExtTxDataPort3_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::ExtTxDataPort3_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(316usize),
            )
        }
    }

    #[doc = "Vendor-specific CCC types 0 and 1 Data Buffer Status Level Register"]
    #[inline(always)]
    pub const fn ext_0_1_data_buf_sts_level(
        &self,
    ) -> &'static crate::common::Reg<core::Ext01DataBufStsLevel_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Ext01DataBufStsLevel_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(340usize),
            )
        }
    }

    #[doc = "Vendor-specific CCC types 2 and 3 Data Buffer Status Level Register"]
    #[inline(always)]
    pub const fn ext_2_3_data_buf_sts_level(
        &self,
    ) -> &'static crate::common::Reg<core::Ext23DataBufStsLevel_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Ext23DataBufStsLevel_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(344usize),
            )
        }
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 0 Register"]
    #[inline(always)]
    pub const fn ext_cmd_reg_0(
        &self,
    ) -> &'static crate::common::Reg<core::ExtCmdReg0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ExtCmdReg0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(356usize),
            )
        }
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 1 Register"]
    #[inline(always)]
    pub const fn ext_cmd_reg_1(
        &self,
    ) -> &'static crate::common::Reg<core::ExtCmdReg1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ExtCmdReg1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(360usize),
            )
        }
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 2 Register"]
    #[inline(always)]
    pub const fn ext_cmd_reg_2(
        &self,
    ) -> &'static crate::common::Reg<core::ExtCmdReg2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ExtCmdReg2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(364usize),
            )
        }
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 3 Register"]
    #[inline(always)]
    pub const fn ext_cmd_reg_3(
        &self,
    ) -> &'static crate::common::Reg<core::ExtCmdReg3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ExtCmdReg3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(368usize),
            )
        }
    }

    #[doc = "Individual Vendor CCC buffer reset."]
    #[inline(always)]
    pub const fn ext_tx_queue_reset_ctrl(
        &self,
    ) -> &'static crate::common::Reg<core::ExtTxQueueResetCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ExtTxQueueResetCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(388usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device1, MSB_PROVISIONAL_ID"]
    #[inline(always)]
    pub const fn dev_char_table1_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable1Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable1Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device1, LSB_PROVISIONAL_ID"]
    #[inline(always)]
    pub const fn dev_char_table1_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable1Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable1Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(516usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device1, BCR, DCR"]
    #[inline(always)]
    pub const fn dev_char_table1_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable1Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable1Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device1, DEV_DYNAMIC_ADDR"]
    #[inline(always)]
    pub const fn dev_char_table1_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable1Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable1Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(524usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device2"]
    #[inline(always)]
    pub const fn dev_char_table2_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable2Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable2Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(528usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device2"]
    #[inline(always)]
    pub const fn dev_char_table2_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable2Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable2Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(532usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device2"]
    #[inline(always)]
    pub const fn dev_char_table2_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable2Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable2Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(536usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device2"]
    #[inline(always)]
    pub const fn dev_char_table2_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable2Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable2Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(540usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device3"]
    #[inline(always)]
    pub const fn dev_char_table3_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable3Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable3Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(544usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device3"]
    #[inline(always)]
    pub const fn dev_char_table3_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable3Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable3Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(548usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device3"]
    #[inline(always)]
    pub const fn dev_char_table3_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable3Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable3Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(552usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device3"]
    #[inline(always)]
    pub const fn dev_char_table3_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable3Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable3Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(556usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device4"]
    #[inline(always)]
    pub const fn dev_char_table4_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable4Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable4Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(560usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device4"]
    #[inline(always)]
    pub const fn dev_char_table4_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable4Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable4Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(564usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device4"]
    #[inline(always)]
    pub const fn dev_char_table4_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable4Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable4Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(568usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device4"]
    #[inline(always)]
    pub const fn dev_char_table4_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable4Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable4Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(572usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device5"]
    #[inline(always)]
    pub const fn dev_char_table5_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable5Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable5Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(576usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device10"]
    #[inline(always)]
    pub const fn dev_char_table5_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable5Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable5Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(580usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device5"]
    #[inline(always)]
    pub const fn dev_char_table5_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable5Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable5Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(584usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device5"]
    #[inline(always)]
    pub const fn dev_char_table5_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable5Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable5Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(588usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device6"]
    #[inline(always)]
    pub const fn dev_char_table6_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable6Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable6Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(592usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device6"]
    #[inline(always)]
    pub const fn dev_char_table6_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable6Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable6Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(596usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device6"]
    #[inline(always)]
    pub const fn dev_char_table6_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable6Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable6Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(600usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device6"]
    #[inline(always)]
    pub const fn dev_char_table6_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable6Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable6Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(604usize),
            )
        }
    }

    #[doc = "Device Address Table of Device3"]
    #[inline(always)]
    pub const fn dev_char_table7_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable7Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable7Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(608usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device7"]
    #[inline(always)]
    pub const fn dev_char_table7_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable7Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable7Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(612usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device7"]
    #[inline(always)]
    pub const fn dev_char_table7_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable7Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable7Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(616usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device7"]
    #[inline(always)]
    pub const fn dev_char_table7_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable7Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable7Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(620usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device8"]
    #[inline(always)]
    pub const fn dev_char_table8_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable8Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable8Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(624usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device8"]
    #[inline(always)]
    pub const fn dev_char_table8_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable8Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable8Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(628usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device8"]
    #[inline(always)]
    pub const fn dev_char_table8_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable8Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable8Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(632usize),
            )
        }
    }

    #[doc = "Device Address Table of Device10"]
    #[inline(always)]
    pub const fn dev_char_table8_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable8Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable8Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(636usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device9"]
    #[inline(always)]
    pub const fn dev_char_table9_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable9Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable9Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(640usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device9"]
    #[inline(always)]
    pub const fn dev_char_table9_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable9Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable9Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(644usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device9"]
    #[inline(always)]
    pub const fn dev_char_table9_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable9Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable9Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(648usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device9"]
    #[inline(always)]
    pub const fn dev_char_table9_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable9Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable9Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(652usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device10"]
    #[inline(always)]
    pub const fn dev_char_table10_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable10Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable10Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(656usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-2 of Device10"]
    #[inline(always)]
    pub const fn dev_char_table10_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable10Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable10Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(660usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device10"]
    #[inline(always)]
    pub const fn dev_char_table10_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable10Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable10Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(664usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device10"]
    #[inline(always)]
    pub const fn dev_char_table10_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable10Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable10Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(668usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-1 of Device11"]
    #[inline(always)]
    pub const fn dev_char_table11_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable11Loc1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable11Loc1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(672usize),
            )
        }
    }

    #[doc = "0"]
    #[inline(always)]
    pub const fn dev_char_table11_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable11Loc2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable11Loc2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(676usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-3 of Device11"]
    #[inline(always)]
    pub const fn dev_char_table11_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable11Loc3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable11Loc3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(680usize),
            )
        }
    }

    #[doc = "Device Characteristic Table Location-4 of Device11"]
    #[inline(always)]
    pub const fn dev_char_table11_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevCharTable11Loc4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DevCharTable11Loc4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(684usize),
            )
        }
    }

    #[doc = "Device Address Table of Device1"]
    #[inline(always)]
    pub const fn dev_addr_table_loc1(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(704usize),
            )
        }
    }

    #[doc = "Device Address Table of Device2"]
    #[inline(always)]
    pub const fn dev_addr_table_loc2(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(708usize),
            )
        }
    }

    #[doc = "Device Address Table of Device3"]
    #[inline(always)]
    pub const fn dev_addr_table_loc3(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(712usize),
            )
        }
    }

    #[doc = "Device Address Table of Device4"]
    #[inline(always)]
    pub const fn dev_addr_table_loc4(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(716usize),
            )
        }
    }

    #[doc = "Device Address Table of Device5"]
    #[inline(always)]
    pub const fn dev_addr_table_loc5(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(720usize),
            )
        }
    }

    #[doc = "Device Address Table of Device6"]
    #[inline(always)]
    pub const fn dev_addr_table_loc6(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(724usize),
            )
        }
    }

    #[doc = "Device Address Table of Device7"]
    #[inline(always)]
    pub const fn dev_addr_table_loc7(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(728usize),
            )
        }
    }

    #[doc = "Device Address Table of Device8"]
    #[inline(always)]
    pub const fn dev_addr_table_loc8(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc8_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc8_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(732usize),
            )
        }
    }

    #[doc = "Device Address Table of Device9"]
    #[inline(always)]
    pub const fn dev_addr_table_loc9(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc9_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc9_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(736usize),
            )
        }
    }

    #[doc = "Device Address Table of Device10"]
    #[inline(always)]
    pub const fn dev_addr_table_loc10(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc10_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc10_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(740usize),
            )
        }
    }

    #[doc = "Device Address Table of Device11"]
    #[inline(always)]
    pub const fn dev_addr_table_loc11(
        &self,
    ) -> &'static crate::common::Reg<core::DevAddrTableLoc11_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DevAddrTableLoc11_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(744usize),
            )
        }
    }
}

unsafe impl AsPtr for _Core {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod core {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DeviceCtrl_SPEC;
    impl crate::sealed::RegSpec for DeviceCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Control Register"]
    pub type DeviceCtrl = crate::RegValueT<DeviceCtrl_SPEC>;

    impl DeviceCtrl {
        #[doc = "I3C Broadcast Address Include.\n\nThis bit is only valid when this I3C Device is functioning as the Active Controller.\n\nThis bit is used to include the I3C broadcast address (0x7E) in private transfers.\nNote: If the I3C broadcast address is not included in private transfers, In-band Interrupts (IBI) driven from Targets might not win address arbitration and IBIs will get delayed.\n\nValues:\n    0x0: I3C Broadcast Address is not included in Private Transfers\n    0x1: I3C Broadcast Address is included in Private Transfers"]
        #[inline(always)]
        pub fn iba_include(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, DeviceCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn i2c_target_present(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, DeviceCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Hot-Join ACK/NACK Control\n\nThis bit is only valid when this I3C Device is functioning as the Active Controller.\n\nThis bit acts as a global control to ACK/NACK the Hot-Join request from the devices.\nThe Active Controller ACK/NACKs the Hot-Join request from other devices connected on the I3C Bus, based on programming of this bit.\n\nValues:\n    0x0: ACK the Hot-Join request.\n    0x1: NACK and send broadcast CCC(auto-disable) to disable Hot-join."]
        #[inline(always)]
        pub fn hot_join_ctrl(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, DeviceCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Idle count multiplier.\n\nThis bit is only valid when this I3C Device is functioning as a Target.\n\nAfter power-on reset, this Target is enabled only after it sees both SDA and SCL lines idle for a specified time. \nThis idle time is calculated by multipliying IDLE_CNT_MULTPLIER with BUS_AVAILABLE_TIME field in the BUS_FREE_AVAIL_TIMING register. \n\nValues:\n    0x00: BUS_AVAILABLE_TIME * 1 \n    0x01: BUS_AVAILABLE_TIME * 2 \n    0x10: BUS_AVAILABLE_TIME * 4 \n    0x11: BUS_AVAILABLE_TIME * 8"]
        #[inline(always)]
        pub fn idle_cnt_multplier(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, DeviceCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn target_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, DeviceCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<26,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Hot-Join Control for Adaptive I2C/I3C Mode\n\nThis bit is only valid when this I3C Device is functioning as a Target.\n\nIn Adaptive Mode, this bit is used to enable some features of this target device. This bit is cleared automatically if the controller determines the mode as I3C. \n\nValues:\n    0x0: The device initiates a Hot-Join without determining the bus mode and assuming itself to be on I3C bus. \n    0x1: The device initiates a Hot-Join request only after it has switched to I3C mode of operation."]
        #[inline(always)]
        pub fn adaptive_i2c_i3c(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, DeviceCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<27,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "I3C Abort.\n\nThis bit is only valid when this I3C Device is functioning as the Active Controller.\n\nThis bit allows this device to relinquish the I3C Bus before completing the issued transfer.\nIn response to an ABORT request, the Controller issues the STOP condition after the complete data byte is transferred or received.\nThis bit is auto-cleared once the transfer is aborted and the controller issues a \'Transfer Abort\' interrupt."]
        #[inline(always)]
        pub fn abort(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, DeviceCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<29,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "I3C Resume\n\nThis bit is used to resume the I3C block after it goes to the Halt state.\n\nWhen functioning as the Active Controller, the block goes to the halt state (as indicated in PRESENT_STATE Register) due to any type of error in the transfer (the type of error is indicated by ERR_STATUS field in the RESPONSE_QUEUE_PORT register).\nAfter the block goes to the Halt state, the application has to write 1\'b1 to this bit to resume. This bit is auto-cleared once the block resumes the transfers by initiating the next command.\n\nWhen functioning as a Target, the block goes to the halt state due to following conditions:\n1 => Any type of error in the transfer (the type of error is indicated by ERR_STATUS field in the RESPONSE_QUEUE_PORT register) \n2 => MRL Register updated by the Active Controller through SETMRL CCC. \nAfter the device has gone to halt state, the application has to take necessary action to handle the error condition and then write 1\'b1 to this bit to resume the controller. This bit is auto-cleared once the controller is ready to accept new transfers."]
        #[inline(always)]
        pub fn resume(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, DeviceCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<30,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "I3C Enable\n\nControls whether or not I3C functionality is enabled.\n\nWhen functioning as the Active Controller, software can write to this register to request to disable the I3C block.\nHowever, the block may not get disabled immediately and is \'Disabled\' after commands in the Command queue (if any) are executed leading to a STOP condition on the bus and Controller FSM is in IDLE state (as indicated by PRESENT_STATE Register).\n\nWhen functioning as a Target, software can write to this register to request to disable the I3C block.\nHowever, the disable happens after the ongoing transfer is completed on the I3C bus. Software can read back 1\'b0 from this field once disabling of I3C is completed. After power on reset, the software can enable I3C Secondary Controller or Target functionality by programming this bit to 1\'b1.\nHowever the I3C bus interface of the block will respond to transfer on the bus, only after it observes Bus Available condition for BUS_AVAILABLE_TIME*IDLE_CNT_MULTPLIER counts of pclk period.\nThe successful completion of Enable/Disable of the block depends on availability of SCL to the controller at the time of performing this operation, and hence may not happen instantly.\n\nValues:\n    0x0: Disables the I3C controller. \n    0x1: Enables the I3C controller."]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DeviceCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DeviceCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DeviceCtrl {
        #[inline(always)]
        fn default() -> DeviceCtrl {
            <crate::RegValueT<DeviceCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DeviceAddr_SPEC;
    impl crate::sealed::RegSpec for DeviceAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Register"]
    pub type DeviceAddr = crate::RegValueT<DeviceAddr_SPEC>;

    impl DeviceAddr {
        #[doc = "Device Static Address.\n\nThis field is only valid when this I3C Device is functioning as a Target.\n\nThe device uses this address to respond to SETDASA CCC Command to get the Dynamic Address if static address is valid (STATIC_ADDRESS_VALID must be set to 1)."]
        #[inline(always)]
        pub fn static_addr(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, DeviceAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,DeviceAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Static Address Valid.\n\nThis field is only valid when this I3C Device is functioning as a Target.\n\nValues:\n    0x0: Static Address in STATIC_ADDR field is invalid\n    0x1: Static Address in STATIC_ADDR field is valid"]
        #[inline(always)]
        pub fn static_addr_valid(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DeviceAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DeviceAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address.\n\nThis field is used to program the Device Dynamic Address. The block uses this address for I3C transfers.\n=> When functioning as the Primary Controller, the user/application must program the Dynamic Address.\n=> When functioning as a Target, the Active Controller assigns this address during ENTDAA or SETDASA procedures."]
        #[inline(always)]
        pub fn dynamic_addr(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, DeviceAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,DeviceAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Dynamic Address Valid\n\nThis bit is used to control whether the DYNAMIC_ADDR is valid or not.\n=>When functioning as the Primary Controller, the user/application must set this bit to 1 along with the DYNAMIC_ADDR.\n=>When functioning as a Target, the block sets this bit to 1 when the Active Controller assigns the Dynamic address during ENTDAA or SETDASA mechanism. +\n\nValues:\n    0x0: Dynamic Address is invalid\n    0x1: Dynamic Address is valid"]
        #[inline(always)]
        pub fn dynamic_addr_valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DeviceAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DeviceAddr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DeviceAddr {
        #[inline(always)]
        fn default() -> DeviceAddr {
            <crate::RegValueT<DeviceAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CommandQueuePort_SPEC;
    impl crate::sealed::RegSpec for CommandQueuePort_SPEC {
        type DataType = u32;
    }

    #[doc = "COMMAND_QUEUE_PORT"]
    pub type CommandQueuePort = crate::RegValueT<CommandQueuePort_SPEC>;

    impl CommandQueuePort {
        #[doc = "32-bit Command"]
        #[inline(always)]
        pub fn command(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CommandQueuePort_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CommandQueuePort_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CommandQueuePort {
        #[inline(always)]
        fn default() -> CommandQueuePort {
            <crate::RegValueT<CommandQueuePort_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ResponseQueuePort_SPEC;
    impl crate::sealed::RegSpec for ResponseQueuePort_SPEC {
        type DataType = u32;
    }

    #[doc = "RESPONSE_QUEUE_PORT"]
    pub type ResponseQueuePort = crate::RegValueT<ResponseQueuePort_SPEC>;

    impl ResponseQueuePort {
        #[doc = "32-bit Response"]
        #[inline(always)]
        pub fn response(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ResponseQueuePort_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                ResponseQueuePort_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ResponseQueuePort {
        #[inline(always)]
        fn default() -> ResponseQueuePort {
            <crate::RegValueT<ResponseQueuePort_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxRxDataPort_SPEC;
    impl crate::sealed::RegSpec for TxRxDataPort_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmit/Receive Data Port Register"]
    pub type TxRxDataPort = crate::RegValueT<TxRxDataPort_SPEC>;

    impl TxRxDataPort {
        #[doc = "Transmit Data Port for write access and Receive Data Port for read access.\n\nThis field is mapped to the TX Data Buffer when writing and to the RX Data Buffer when reading.\nThe data is always packed in 4-byte aligned data words. \nIf the command length is not aligned to the 4-bytes, then the additional data bytes have to be ignored."]
        #[inline(always)]
        pub fn tx_rx_data_port(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TxRxDataPort_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                TxRxDataPort_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxRxDataPort {
        #[inline(always)]
        fn default() -> TxRxDataPort {
            <crate::RegValueT<TxRxDataPort_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IbiQueueData_SPEC;
    impl crate::sealed::RegSpec for IbiQueueData_SPEC {
        type DataType = u32;
    }

    #[doc = "In-Band Interrupt Queue Data Register"]
    pub type IbiQueueData = crate::RegValueT<IbiQueueData_SPEC>;

    impl IbiQueueData {
        #[doc = "In-Band Interrupt Data\n\nThis register is mapped to the IBI Queue.\nThe IBI Data is always packed in 4-byte aligned and put to the IBI Queue.\nIf the incoming data is not aligned to the 4-bytes, then there are unused bytes in the end location of the IBI transfer."]
        #[inline(always)]
        pub fn ibi_data(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IbiQueueData_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                IbiQueueData_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for IbiQueueData {
        #[inline(always)]
        fn default() -> IbiQueueData {
            <crate::RegValueT<IbiQueueData_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct QueueThldCtrl_SPEC;
    impl crate::sealed::RegSpec for QueueThldCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Queue Threshold Control Register"]
    pub type QueueThldCtrl = crate::RegValueT<QueueThldCtrl_SPEC>;

    impl QueueThldCtrl {
        #[doc = "Command Buffer Empty Threshold Value\n\nControls the minimum number of empty locations in the Command Queue that trigger the CMD_QUEUE_READY_STAT interrupt.\nThe application should programs only valid values.\n\nValues: \n    0x0: Interrupt will trigger when the queue is completely empty\n    0x0 < N < 16: Interrupt will trigger when queue has N empty locations."]
        #[inline(always)]
        pub fn cmd_empty_buf_thld(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Response Buffer Threshold Value.\n\nControls the minimum number of valid entries in the Response Queue that trigger the RESP_READY_STAT_INTR interrupt.\nThe application should programs only valid values.\n\nValues: \n    0x0 <= N < 8: Interrupt will trigger when queue has N+1 valid entries."]
        #[inline(always)]
        pub fn resp_buf_thld(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_data_thld(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "In-Band Interrupt Status Threshold Value.\n\nThis field controls the number of IBI status entries (or greater) in the IBI queue that trigger the IBI_THLD_STAT interrupt.\nEvery In Band Interrupt received (with or without Payload) by the block generates an IBI status.\nThe application should program only valid values.\n\nNOTE: The valid value is only 0 if IBI with payload is selected in the configuration.\n\nValues: \n    0x0 <= N < 16: Interrupt will trigger when queue has N+1 valid entries."]
        #[inline(always)]
        pub fn ibi_status_thld(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for QueueThldCtrl {
        #[inline(always)]
        fn default() -> QueueThldCtrl {
            <crate::RegValueT<QueueThldCtrl_SPEC> as RegisterValue<_>>::new(16843009)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DataBufferThldCtrl_SPEC;
    impl crate::sealed::RegSpec for DataBufferThldCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Data Buffer Threshold Control Register"]
    pub type DataBufferThldCtrl = crate::RegValueT<DataBufferThldCtrl_SPEC>;

    impl DataBufferThldCtrl {
        #[doc = "Transmit Buffer Empty Threshold Value\n\nThis field controls the number of empty locations (or above) in the TX FIFO that trigger the TX_THLD_STAT interrupt.\nIf the programmed value is greater than the buffer depth, then threshold is set to IC_TX_BUF_DEPTH. \n\nSupported values:\n    0x0: Interrupt triggers with at least 1 empty entry\n    0x1: Interrupt triggers with at least 4 empty entries\n    0x2: Interrupt triggers with at least 8 empty entries\n    0x3: Interrupt triggers with at least 16 empty entries\n    0x4: Interrupt triggers with at least 32 empty entries\n    0x5: Interrupt triggers with at least 64 empty entries"]
        #[inline(always)]
        pub fn tx_empty_buf_thld(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            u8,
            u8,
            DataBufferThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                u8,
                u8,
                DataBufferThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Receive Buffer Threshold Value.\n\nThis field controls the number of valid entries (or above) in the RX FIFO that trigger the RX_THLD_STAT interrupt.\nIf the programmed value is greater than the buffer depth, then threshold is set to IC_RX_BUF_DEPTH.\n\nSupported values:\n    0x0: Interrupt triggers with at least 1 valid entry\n    0x1: Interrupt triggers with at least 4 valid entries\n    0x2: Interrupt triggers with at least 8 valid entries\n    0x3: Interrupt triggers with at least 16 valid entries\n    0x4: Interrupt triggers with at least 32 valid entries\n    0x5: Interrupt triggers with at least  64 valid entries"]
        #[inline(always)]
        pub fn rx_buf_thld(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x7,
            1,
            0,
            u8,
            u8,
            DataBufferThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x7,
                1,
                0,
                u8,
                u8,
                DataBufferThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Transfer Start Threshold Value.\n\nWhen functioning as the Active Controller, when the Controller is set up to initiate a write transfer, it waits until either one of the following conditions are met before it initiates the write transfer on the I3C Interface.\n=> Data length (as specified in the command) number of locations are filled in the TX FIFO.\n=> Threshold number of entries (or more) are available in the TX FIFO\n\nWhen functioning as a Target, the Target ACKs a read request from the Active Controller only if either one of the following conditions are met.\n=> Data length (as specified in the command) number of locations are filled in the Transmit FIFO\n=> Threshold number of entries (or more) are available in the Transmit FIFO\n\nSupported values:\n    0x0: Threshold of at least 1 valid entry\n    0x1: Threshold of at least 4 valid entries\n    0x2: Threshold of at least 8 valid entries\n    0x3: Threshold of at least 16 valid entries\n    0x4: Threshold of at least 32 valid entries\n    0x5: Threshold of at least  64 valid entries"]
        #[inline(always)]
        pub fn tx_start_thld(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x7,
            1,
            0,
            u8,
            u8,
            DataBufferThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x7,
                1,
                0,
                u8,
                u8,
                DataBufferThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Receive Start Threshold Value.\n\nWhen functioning as the Active Controller, when the controller is set up to initiate a read transfer, it waits until either one of the conditions are met before it initiates the read transfer on the I3C Interface.\n=> Data length (as specified in the command) number of locations are empty in the Receive FIFO.\n=> Threshold number of locations (or more) are empty in the Receive FIFO.\n\nWhen functioning as a Target, the block ACKs a write request from the Active Controller only if threshold number of empty locations(or more) are available in its receive buffer.\n\nThe supported values for RX_START_THLD are:\n    0x0: Threshold of at least 1 empty entry\n    0x1: Threshold of at least 4 empty entries\n    0x2: Threshold of at least 8 empty entries\n    0x3: Threshold of at least 16 empty entries\n    0x4: Threshold of at least 32 empty entries\n    0x5: Threshold of at least 64 empty entries"]
        #[inline(always)]
        pub fn rx_start_thld(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            u8,
            u8,
            DataBufferThldCtrl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                u8,
                u8,
                DataBufferThldCtrl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DataBufferThldCtrl {
        #[inline(always)]
        fn default() -> DataBufferThldCtrl {
            <crate::RegValueT<DataBufferThldCtrl_SPEC> as RegisterValue<_>>::new(16843009)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IbiQueueCtrl_SPEC;
    impl crate::sealed::RegSpec for IbiQueueCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "IBI Queue Control Register"]
    pub type IbiQueueCtrl = crate::RegValueT<IbiQueueCtrl_SPEC>;

    impl IbiQueueCtrl {
        #[doc = "Notify Rejected Hot-Join Control.\n\nThis bit is only valid when this I3C Device is functioning the Active Controller, and is used to suppress reporting to the application about Hot-Join request rejected (NACK and Auto Disable).\n\nValues:\n    0x0: Disable passing the IBI Status to the IBI FIFO (hence not notifying the application) when a HJ Request is NACKed and auto-disabled based on the DEVICE_CTRL.HOT_JOIN_CTRL.\n    0x1: Enable writing the IBI Status to the IBI FIFO (hence notifying the application) when a HJ Request is NACKed and auto-disabled based on the DEVICE_CTRL.HOT_JOIN_CTRL."]
        #[inline(always)]
        pub fn notify_hj_rejected(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IbiQueueCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,IbiQueueCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Notify Rejected Controller Role Request (CR) Control.\n\nThis bit is only valid when this I3C Device is functioning the Active Controller, and is used to suppress reporting to the application about Controller Role Request (CR) rejected.\n\nValues: \n    0x0: Disable passing the IBI Status to the IBI FIFO (hence not notifying the application) when a CR Request is NACKed and auto-disabled based on the IBI_CR_REQ_REJECT Register.\n    0x1: Enable writing the IBI Status to the IBI FIFO (hence notifying the application) when a CR Request is NACKed and auto-disabled based on the IBI_CR_REQ_REJECT Register."]
        #[inline(always)]
        pub fn notify_cr_rejected(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IbiQueueCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,IbiQueueCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Notify Rejected Target Interrupt Request Control.\n\nThis bit is only valid when this I3C Device is functioning the Active Controller, and is used to suppress reporting to the application about rejected Target Interrupt Request.\n\nValues:\n    0x0: Disables passing the IBI Status to the IBI FIFO (hence not notifying the application) when a Target Interrupt Request is NACKed and auto-disabled based on the IBI_TIR_REQ_REJECT Register.\n    0x1: Enables writing the  IBI Status to the IBI FIFO (hence notifying the application) when a Target Interrupt Request is NACKed and auto-disabled based on the IBI_TIR_REQ_REJECT Register."]
        #[inline(always)]
        pub fn notify_tir_rejected(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IbiQueueCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,IbiQueueCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IbiQueueCtrl {
        #[inline(always)]
        fn default() -> IbiQueueCtrl {
            <crate::RegValueT<IbiQueueCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ResetCtrl_SPEC;
    impl crate::sealed::RegSpec for ResetCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Reset Control Register"]
    pub type ResetCtrl = crate::RegValueT<ResetCtrl_SPEC>;

    impl ResetCtrl {
        #[doc = "Core Software Reset.\n\nWrite 0x1 to this bit to exercise software reset.\nThis will trigger an internal procedure that resets all Buffers - RX, TX, CMD, and Response. \nThis bit is cleared automatically once the core reset is completed.\nBefore the reset is completed, write accesses and read accesses to the other registers will return a bus error."]
        #[inline(always)]
        pub fn soft_rst(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Queue Software Reset.\n\nWrite 0x1 to this bit to exercise Command Queue reset.\n\nThis bit is cleared automatically once the Command Queue reset is completed.\nBefore the reset is completed, write accesses and read accesses to the other registers will return a bus error."]
        #[inline(always)]
        pub fn cmd_queue_rst(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Queue Software Reset.\n\nWrite 1\'b1 to this bit to exercise Response Queue reset.\n\nThis bit is cleared automatically once the Response Queue reset is completed.\nBefore the reset is completed, write accesses and read accesses to the other registers will return a bus error."]
        #[inline(always)]
        pub fn resp_queue_rst(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transmit Buffer Software Reset.\n\nWrite 0x1 to this bit to exercise Transmit Buffer reset.\n\nThis bit is cleared automatically once the Transmit Buffer reset is completed.\nBefore the reset is completed, write accesses and read accesses to the other registers will return a bus error."]
        #[inline(always)]
        pub fn tx_fifo_rst(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Receive Buffer Software Reset.\n\nWrite 0x1 to this bit to exercise Receive Buffer reset\n\nThis bit is cleared automatically once the Receive buffer reset is completed.\nBefore the reset is completed, write accesses and read accesses to the other registers will return a bus error."]
        #[inline(always)]
        pub fn rx_fifo_rst(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IBI Queue Software Reset.\n\nThis bit is only valid when functioning as the Active Controller.\n\nWrite 0x1 to this bit to exercise IBI Queue reset. This bit is cleared automatically once the IBI Queue reset is completed.\nBefore the reset is completed, write accesses and read accesses to the other registers will return a bus error."]
        #[inline(always)]
        pub fn ibi_queue_rst(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn bus_reset_type(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, ResetCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write 1\'b1 to this bit to exercise Bus Reset Reset Pattern Generation based on Bus Reset Type selection. \nThis bit is cleared automatically once the Bus Reset Pattern Generation is completed."]
        #[inline(always)]
        pub fn bus_reset(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, ResetCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,ResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ResetCtrl {
        #[inline(always)]
        fn default() -> ResetCtrl {
            <crate::RegValueT<ResetCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtEventStatus_SPEC;
    impl crate::sealed::RegSpec for TgtEventStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Target Event Status Register"]
    pub type TgtEventStatus = crate::RegValueT<TgtEventStatus_SPEC>;

    impl TgtEventStatus {
        #[doc = "Target Interrupt Request Enable.\n\nThis bit is only valid when this I3C Device is functioning as a Target, and reflects whether the block can initiate the TIR on the I3C bus or not.\n\nUsually, this bit is set or cleared by the Active Controller through ENEC or DISEC CCC."]
        #[inline(always)]
        pub fn tir_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, TgtEventStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<0,1,0,TgtEventStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Controller Role Request (CR) Enable.\n\nThis bit is only valid when this I3C Device is functioning as a Target, and reflects whether the controller can initiate the Controller Role Request (CR) on the I3C bus or not.\n\nUsually, this bit is set or cleared by the Active Controller through ENEC or DISEC CCC."]
        #[inline(always)]
        pub fn cr_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, TgtEventStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<1,1,0,TgtEventStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Hot-Join Interrupt Enable.\n\nThis bit is only valid when this I3C Device is functioning as a Target, and reflects whether the Hot-Join Request Interrupts are allowed on the I3C bus or not.\n\nThe Target application can choose to Disable HJ Capability of the Target controller (if selected) by setting this field to 0 before \'Enabling\' the block. When done so, the Target will not initiate Hot Join and will take part in Address Assignment without initiating Hot Join. If this field is NOT set to 0 by the Target application, it can be set or cleared by the I3C Controller via ENEC or DISEC CCCs. Once Disabled by software, CCCs do not have any effect on this field."]
        #[inline(always)]
        pub fn hj_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, TgtEventStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,TgtEventStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Activity State Status\n\nThis bit reflects the Activity State of this Target set by the Active Controller.\n\nValues:\n    0x0: ENTAS0\n    0x1: ENTAS1\n    0x2: ENTAS2\n    0x3: ENTAS3"]
        #[inline(always)]
        pub fn activity_state(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, TgtEventStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                4,
                0x3,
                1,
                0,
                u8,
                u8,
                TgtEventStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "MRL Updated Status.\n\nThis bit indicates a SETMRL CCC is received by the Target. The updated MRL value can be read from TGT_MAX_LEN register.\n\nThis status can be cleared by writing 0x1 to this field after reading the updated MRL."]
        #[inline(always)]
        pub fn mrl_updated(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, TgtEventStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,TgtEventStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "MWL Updated Status.\n\nThis bit indicates a SETMWL CCC is received by the Target. The updated MWL value can be read from TGT_MAX_LEN register.\n\nThis status can be cleared by writing 0x1 to this field after reading the updated MWL."]
        #[inline(always)]
        pub fn mwl_updated(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, TgtEventStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,TgtEventStatus_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TgtEventStatus {
        #[inline(always)]
        fn default() -> TgtEventStatus {
            <crate::RegValueT<TgtEventStatus_SPEC> as RegisterValue<_>>::new(11)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrStatus_SPEC;
    impl crate::sealed::RegSpec for IntrStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Reset Control Register"]
    pub type IntrStatus = crate::RegValueT<IntrStatus_SPEC>;

    impl IntrStatus {
        #[doc = "Transmit Buffer Threshold Status.\n\nThis interrupt is generated when the number of empty locations in the transmit buffer is greater than or equal to the threshold value specified by the TX_EMPTY_BUF_THLD field in the DATA_BUFFER_THLD_CTRL register.\nThis interrupt is cleared automatically when the number of empty locations in transmit buffer is less than threshold value specified."]
        #[inline(always)]
        pub fn tx_thld_sts(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Receive Buffer Threshold Status.\n\nThis interrupt is generated when number of entries in the receive buffer is greater than or equal to threshold value specified by the RX_BUF_THLD field in the DATA_BUFFER_THLD_CTRL register.\nThis interrupt is cleared automatically when the number of entries in receive buffer is less than the threshold value specified."]
        #[inline(always)]
        pub fn rx_thld_sts(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,IntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "IBI Buffer Threshold Status.\n\nThis field is only used when the block is functioning as the Active Controller. \n\nThis interrupt is generated when the number of entries in the IBI buffer is greater than or equal to the threshold value specified by the IBI_BUF_THLD field in the QUEUE_THLD_CTRL register.\nThis interrupt is cleared automatically when the number of entries in IBI buffer is less than the threshold value specified."]
        #[inline(always)]
        pub fn ibi_thld_sts(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,IntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command Queue Ready.\n\nThis interrupt is generated when number of empty locations in the command queue is greater than or equal to the threshold value specified by the CMD_EMPTY_BUF_THLD field in the QUEUE_THLD_CTRL register.\nThis interrupt is cleared automatically when the number of empty locations in the command buffer is less than the threshold value specified."]
        #[inline(always)]
        pub fn cmd_queue_ready_sts(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,IntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Response Queue Ready Status.\n\nThis interrupt is generated when number of entries in the response queue is greater than or equal to the threshold value specified by the RESP_BUF_THLD field in the QUEUE_THLD_CTRL register.\nThis interrupt is cleared automatically when the number of entries in the response buffer is less than the threshold value specified."]
        #[inline(always)]
        pub fn resp_ready_sts(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,IntrStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Transfer Abort Status.\n\nThis field is used only when functioning as the Active Controller,.\n\nThis interrupt is generated if the transfer is aborted.\nThis interrupt can be cleared by writing 0x1."]
        #[inline(always)]
        pub fn transfer_abort_sts(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrStatus_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CCC Table Updated Status.\n\nThis field is used only when functioning as a Target.\n\nThis interrupt is generated if any of the CCC registers are updated by the I3C Controller through CCC commands.\nThis interrupt can be cleared by writing 0x1."]
        #[inline(always)]
        pub fn ccc_updated_sts(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrStatus_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Dynamic Address Assigned Status\n\nThis field is used only in Target mode of operation.\nThis interrupt is generated when the device\'s Dynamic Address is assigned through SETDASA, SETAASA, SETNEWDA or ENTDAA CCC.\nThis bit can be cleared by writing 0x1"]
        #[inline(always)]
        pub fn dyn_addr_assgn_sts(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrStatus_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Error Status.\n\nThis interrupt is generated if any error occurs during transfer.\nThe error type is specified in the response packet associated with the command (in ERR_STATUS field of RESPONSE_QUEUE_PORT register).\nThis bit can be cleared by writing 0x1."]
        #[inline(always)]
        pub fn transfer_err_sts(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrStatus_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Define Target CCC Received Status.\n\nThis interrupt is generated if DEFTGTS CCC is received.\n\nThis bit can be cleared by writing 0x1."]
        #[inline(always)]
        pub fn deftgt_sts(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Read Request Received.\n\nThis field is used only when functioning as a Target.\n\nRead Request received from the Active Controller when CMDQ is empty.\nThis bit can be cleared by writing 0x1."]
        #[inline(always)]
        pub fn read_req_recv_sts(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IBI status is updated.\n\nThis field is used only when functioning as a Target.\n\nIt indicates that the IBI request initiated through TIR request register is addressed and status is updated."]
        #[inline(always)]
        pub fn ibi_updated_sts(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This interrupt is set when the block changes from being the Active Controller to a Secondary Controller/Target or vice versa.\n\nThis bit can be cleared by writing 0x1."]
        #[inline(always)]
        pub fn busowner_updated_sts(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bus Reset Pattern Generation Done Status\n\nThis field is used only when functioning as a Controller.\n\nThis interrupt is generated when the requested Bus Reset Pattern Generation is completed.\nThis bit can be cleared by writing 1\'b1."]
        #[inline(always)]
        pub fn bus_reset_done_sts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "START Detection Interrupt.\n\nThis field is used only when functioning as a Target and indicates that a START has been detected.\n \nThis interrupt is provided for the user/application (in CCR mode) to decide whether the NCR has taken over the ownership after the bus handover was completed successfully to move to Target mode.\nAnd to reset the reset action configured by the RSTACT CCC.\n\nThis bit can be cleared by writing 1\'b1."]
        #[inline(always)]
        pub fn start_det_sts(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<16,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Target Reset Pattern Detection Interrupt\n\nThis field is used only when functioning as a Target.\n\nThis interrupt is generated when the Target Reset pattern is detected."]
        #[inline(always)]
        pub fn tgt_rst_pattern_det_sts(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<17,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SDA Released from Stuck state Status. \nThis field is used only in target mode of operation. \nThis interrupt is generated if the SCL was not changed for the \nprescribed amount of time defined by \nRELEASE_SDA_TIMING register. \nThis bit can be cleared by writing 1\'b1"]
        #[inline(always)]
        pub fn sda_released_sts(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<19,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "EXT_CMD_REG_x has finished Status. \nThis field is used only in target mode of operation. \nThis interrupt is generated if Read Transfer has finished in the \nEXT_CMD_REG_x registers. \nThis interrupt is cleared automatically when register \nEXT_CMD_VLD_STAT is read"]
        #[inline(always)]
        pub fn ext_cmd_sent_sts(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrStatus_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<20,1,0,IntrStatus_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrStatus {
        #[inline(always)]
        fn default() -> IntrStatus {
            <crate::RegValueT<IntrStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrStatusEn_SPEC;
    impl crate::sealed::RegSpec for IntrStatusEn_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt Status Enable Register."]
    pub type IntrStatusEn = crate::RegValueT<IntrStatusEn_SPEC>;

    impl IntrStatusEn {
        #[doc = "Transmit Buffer Threshold Status Enable"]
        #[inline(always)]
        pub fn tx_thld_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Receive Buffer Threshold Status Enable"]
        #[inline(always)]
        pub fn rx_thld_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IBI Buffer Threshold Status Enable\n\nThis field is only valid when functioning aa the Active Controller."]
        #[inline(always)]
        pub fn ibi_thld_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Queue Ready Status Enable"]
        #[inline(always)]
        pub fn cmd_queue_ready_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Queue Ready Status Enable"]
        #[inline(always)]
        pub fn resp_ready_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Abort Status Enable.\n\nThis field is only valid when functioning as the Active Controller."]
        #[inline(always)]
        pub fn transfer_abort_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CCC Table Updated Status Enable.\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn ccc_updated_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Dynamic Address Assigned Status Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn dyn_addr_assgn_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Error Status Enable"]
        #[inline(always)]
        pub fn transfer_err_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Define Target CCC Received Status Enable"]
        #[inline(always)]
        pub fn deftgt_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Read Request Received Status Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn read_req_recv_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IBI Updated Status Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn ibi_updated_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bus owner Updated Status Enable"]
        #[inline(always)]
        pub fn busowner_updated_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bus Reset Pattern Generation Done Status Enable"]
        #[inline(always)]
        pub fn bus_reset_done_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "START Detection Interrupt Status Enable"]
        #[inline(always)]
        pub fn start_det_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<16,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Target Reset Pattern Detection Interrupt Status Enable"]
        #[inline(always)]
        pub fn tgt_rst_pattern_det_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<17,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SDA Released from Stuck state Status Enable. \nThis field is used in target mode of operation"]
        #[inline(always)]
        pub fn sda_released_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<19,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "EXT_CMD_REG_x has finished Signal Enable. \n\nThis field is used when operating as a Target."]
        #[inline(always)]
        pub fn ext_cmd_sent_sts_en(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrStatusEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<20,1,0,IntrStatusEn_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrStatusEn {
        #[inline(always)]
        fn default() -> IntrStatusEn {
            <crate::RegValueT<IntrStatusEn_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrSignalEn_SPEC;
    impl crate::sealed::RegSpec for IntrSignalEn_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt Signal Enable Register"]
    pub type IntrSignalEn = crate::RegValueT<IntrSignalEn_SPEC>;

    impl IntrSignalEn {
        #[doc = "Transmit Buffer Threshold Signal Enable"]
        #[inline(always)]
        pub fn tx_thld_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Receive Buffer Threshold Signal Enable"]
        #[inline(always)]
        pub fn rx_thld_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IBI Buffer Threshold Signal Enable\n\nThis field is only valid when functioning aa the Active Controller."]
        #[inline(always)]
        pub fn ibi_thld_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Queue Ready Signal Enable"]
        #[inline(always)]
        pub fn cmd_queue_ready_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Queue Ready Signal Enable"]
        #[inline(always)]
        pub fn resp_ready_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Abort Signal Enable.\n\nThis field is only valid when functioning as the Active Controller."]
        #[inline(always)]
        pub fn transfer_abort_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CCC Table Updated Signal Enable.\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn ccc_updated_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Dynamic Address Assigned Signal Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn dyn_addr_assgn_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Error Signal Enable"]
        #[inline(always)]
        pub fn transfer_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Define Target CCC Received Signal Enable"]
        #[inline(always)]
        pub fn deftgt_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Read Request Received Signal Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn read_req_recv_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IBI Updated Signal Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn ibi_updated_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bus owner Updated Signal Enable"]
        #[inline(always)]
        pub fn busowner_updated_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bus Reset Pattern Generation Done Signal Enable"]
        #[inline(always)]
        pub fn bus_reset_done_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "START Detection Interrupt Signal Enable"]
        #[inline(always)]
        pub fn start_det_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<16,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Target Reset Pattern Detection Interrupt Signal Enable"]
        #[inline(always)]
        pub fn tgt_rst_pattern_det_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<17,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SDA Released from Stuck state Signal Enable. \nThis field is used in target mode of operation"]
        #[inline(always)]
        pub fn sda_released_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<19,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_cmd_sent_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrSignalEn_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<20,1,0,IntrSignalEn_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrSignalEn {
        #[inline(always)]
        fn default() -> IntrSignalEn {
            <crate::RegValueT<IntrSignalEn_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IntrForce_SPEC;
    impl crate::sealed::RegSpec for IntrForce_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt Force Enable Register"]
    pub type IntrForce = crate::RegValueT<IntrForce_SPEC>;

    impl IntrForce {
        #[doc = "Transmit Buffer Threshold Force Enable"]
        #[inline(always)]
        pub fn tx_thld_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<0,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Receive Buffer Threshold Force Enable"]
        #[inline(always)]
        pub fn rx_thld_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<1,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "IBI Buffer Threshold Force Enable\n\nThis field is only valid when functioning aa the Active Controller."]
        #[inline(always)]
        pub fn ibi_thld_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<2,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Command Queue Ready Force Enable"]
        #[inline(always)]
        pub fn cmd_queue_ready_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<3,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Response Queue Ready Force Enable"]
        #[inline(always)]
        pub fn resp_ready_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<4,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Transfer Abort Force Enable.\n\nThis field is only valid when functioning as the Active Controller."]
        #[inline(always)]
        pub fn transfer_abort_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<5,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "CCC Table Updated Force Enable.\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn ccc_updated_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<6,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Dynamic Address Assigned Force Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn dyn_addr_assgn_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<8,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Transfer Error Force Enable"]
        #[inline(always)]
        pub fn transfer_err_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<9,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Define Target CCC Received Force Enable"]
        #[inline(always)]
        pub fn deftgt_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<10,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Read Request Received Force Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn read_req_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<11,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "IBI Updated Force Enable\n\nThis field is only valid when functioning as a Target."]
        #[inline(always)]
        pub fn ibi_updated_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<12,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Bus owner Updated Force Enable"]
        #[inline(always)]
        pub fn busowner_updated_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<13,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Bus Reset Pattern Generation Done force Enable"]
        #[inline(always)]
        pub fn bus_reset_done_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<15,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "START Detection Interrupt force Enable"]
        #[inline(always)]
        pub fn start_det_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<16,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Target Reset Pattern Detection Interrupt force Enable"]
        #[inline(always)]
        pub fn tgt_rst_pattern_det_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<17,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "SDA Released from Stuck state Force Enable. \nThis field is used in target mode of operation"]
        #[inline(always)]
        pub fn sda_released_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<19,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_cmd_sent_force_en(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, IntrForce_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<20,1,0,IntrForce_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrForce {
        #[inline(always)]
        fn default() -> IntrForce {
            <crate::RegValueT<IntrForce_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct QueueStatusLevel_SPEC;
    impl crate::sealed::RegSpec for QueueStatusLevel_SPEC {
        type DataType = u32;
    }

    #[doc = "Queue Status Level Register."]
    pub type QueueStatusLevel = crate::RegValueT<QueueStatusLevel_SPEC>;

    impl QueueStatusLevel {
        #[doc = "Command Queue Empty Locations.\n\nContains the number of empty locations in the command Buffer."]
        #[inline(always)]
        pub fn cmd_queue_empty_loc(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueStatusLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueStatusLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Response Buffer Level Value.\n\nContains the number of valid data entries in the response Buffer."]
        #[inline(always)]
        pub fn resp_buf_blr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueStatusLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueStatusLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "IBI Buffer Level Value.\n\nThis field is used when functioning as the Active Controller.\n\nContains the number of Valid IBI Status entries in the IBI Buffer."]
        #[inline(always)]
        pub fn ibi_buf_blr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            QueueStatusLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                QueueStatusLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn ibi_sts_cnt(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x1f,
            1,
            0,
            u8,
            u8,
            QueueStatusLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                24,
                0x1f,
                1,
                0,
                u8,
                u8,
                QueueStatusLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for QueueStatusLevel {
        #[inline(always)]
        fn default() -> QueueStatusLevel {
            <crate::RegValueT<QueueStatusLevel_SPEC> as RegisterValue<_>>::new(16)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DataBufferStatusLevel_SPEC;
    impl crate::sealed::RegSpec for DataBufferStatusLevel_SPEC {
        type DataType = u32;
    }

    #[doc = "Data Buffer Status Level Register."]
    pub type DataBufferStatusLevel = crate::RegValueT<DataBufferStatusLevel_SPEC>;

    impl DataBufferStatusLevel {
        #[doc = "Transmit Buffer Empty Level Value.\n\nContains the number of empty locations in the transmit Buffer."]
        #[inline(always)]
        pub fn tx_buf_empty_loc(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DataBufferStatusLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DataBufferStatusLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Receive Buffer Level Value.\n\nContains the number of valid data entries in the receive Buffer."]
        #[inline(always)]
        pub fn rx_buf_blr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DataBufferStatusLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DataBufferStatusLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DataBufferStatusLevel {
        #[inline(always)]
        fn default() -> DataBufferStatusLevel {
            <crate::RegValueT<DataBufferStatusLevel_SPEC> as RegisterValue<_>>::new(64)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PresentState_SPEC;
    impl crate::sealed::RegSpec for PresentState_SPEC {
        type DataType = u32;
    }

    #[doc = "Present State Register"]
    pub type PresentState = crate::RegValueT<PresentState_SPEC>;

    impl PresentState {
        #[doc = "This bit is only valid when this I3C Device is functioning the Active Controller, and is used for debug and error recovery.\n\nThis bit reflects the value of the SCL line as observed inside the block (after input synchronization)."]
        #[inline(always)]
        pub fn scl_line_signal_level(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<0,1,0,PresentState_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit is only valid when this I3C Device is functioning the Active Controller, and is used for debug and error recovery.\n\nThis bit reflects the value of the SDA line as observed inside the block (after input synchronization)."]
        #[inline(always)]
        pub fn sda_line_signal_level(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<1,1,0,PresentState_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This Bit is used to check whether the block is currently the Active Controller or not. The Active Controller is the Controller that owns the SCL line.\n\nValues:\n    0x0: Secondary Controller is not the Active Controller and needs to request to be the Active Controller before initiating any transfer on the line.\n    0x1: Secondary Controller is the Active Controller and can initiate transfers on the line."]
        #[inline(always)]
        pub fn active_controller(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<2,1,0,PresentState_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Transfer Type Status.\n\nIndicates the type of transfer currently executing by the I3C block.\n\nWhen functioning as the Active Controller, possible values are:\n    0x0: IDLE (Block is in Idle state, waiting for commands from application or Target initated In-band Interrupt)\n    0x1: Broadcast CCC Write Transfer.\n    0x2: Directed CCC Write Transfer.\n    0x3: Directed CCC Read Transfer.\n    0x4: ENTDAA Address Assignment Transfer.\n    0x5: SETDASA Address Assignment Transfer.\n    0x6: Private I3C SDR Write Transfer.\n    0x7: Private I3C SDR Read Transfer.\n    0x8: Private I2C SDR Write Transfer.\n    0x9: Private I2C SDR Read Transfer.\n    0xA: Private HDR Ternary Symbol (TS) Write Transfer.\n    0xB: Private HDR Ternary Symbol (TS) Read Transfer.\n    0xC: Private HDR Double-Data Rate (DDR) Write Transfer.\n    0xD: Private HDR Double-Data Rate (DDR) Read Transfer.\n    0xE: Servicing In-Band Interrupt Transfer.\n    0xF: Halt state (Block is in Halt State, waiting for the application to resume through DEVICE_CTRL Register) \n\nWhen functioning as a Target, possible values are:\n    0x0: IDLE (Block is in Idle state)\n    0x1: Hot-Join transfer state\n    0x2: IBI transfer state\n    0x3: Controller write transfer ongoing\n    0x4: Read data prefetch state\n    0x5: Controller read transfer ongoing\n    0x6: Bock is controller in Halt State waiting for resume from application"]
        #[inline(always)]
        pub fn cm_tfr_sts(
            self,
        ) -> crate::common::RegisterField<8, 0x3f, 1, 0, u8, u8, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0x3f,1,0,u8,u8,PresentState_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Active Controller Transfer State Status.\n\nThis bit is only valid when this I3C Device is functioning the Active Controller, and indicates the state of current transfer currently executing by the I3C block.\n\nValues:\n    0x0: IDLE (Controller is Idle state, waiting for commands from application or Target initated In-band Interrupt)\n    0x1: START Generation State.\n    0x2: RESTART Generation State.\n    0x3: STOP Generation State.\n    0x4: START Hold Generation for the Target Initiated START State.\n    0x5: Broadcast Write Address Header(7\'h7E,W) Generation State.\n    0x6: Broadcast Read Address Header(7\'h7E,R) Generation State.\n    0x7: Dynamic Address Assignment State.\n    0x8: Target Address Generation State.\n    0xB: CCC Byte Generation State.\n    0xC: HDR Command Generation State.\n    0xD: Write Data Transfer State.\n    0xE: Read Data Transfer State.\n    0xF: In-Band Interrupt (TIR) Read Data State.\n    0x10: In-Band Interrupt Auto-Disable State\n    0x11: HDR-DDR CRC Data Generation/Receive State.\n    0x12: Clock Extension State.\n    0x13: Halt State."]
        #[inline(always)]
        pub fn cm_tfr_st_sts(
            self,
        ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                16,
                0x3f,
                1,
                0,
                u8,
                u8,
                PresentState_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "This field reflects the Transaction-ID of the current executing command."]
        #[inline(always)]
        pub fn cmd_tid(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,PresentState_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit is only valid when this I3C Device is functioning the Active Controller, and reflects whether the block is in the Idle state or not.\nThis bit is set when all the Queues (Command , Response, IBI) and Buffers (Transmit and Receive) are empty and the Controller State machine is in Idle state.\n\nValues:\n    0x0 Controller is not in IDLE State\n    0x1 Controller is in IDLE State."]
        #[inline(always)]
        pub fn controller_idle(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, PresentState_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<28,1,0,PresentState_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PresentState {
        #[inline(always)]
        fn default() -> PresentState {
            <crate::RegValueT<PresentState_SPEC> as RegisterValue<_>>::new(268435459)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CccDeviceStatus_SPEC;
    impl crate::sealed::RegSpec for CccDeviceStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Operating Status Register."]
    pub type CccDeviceStatus = crate::RegValueT<CccDeviceStatus_SPEC>;

    impl CccDeviceStatus {
        #[doc = "Pending Interrupt\n\nThis field reflects the value from I3C.CCC_GETSTATUS.PENDING_INT."]
        #[inline(always)]
        pub fn pending_intr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            CccDeviceStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                CccDeviceStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Protocol Error\n\nThis bit is only valid when this I3C Device is functioning as a Target, and is set when a Parity/CRC error is encountered during a private write transfer initiated by the Active Controller."]
        #[inline(always)]
        pub fn protocol_err(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<5,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Pending Interrupt\n\nThis field reflects the value from I3C.CCC_GETSTATUS.ACT_MODE."]
        #[inline(always)]
        pub fn activity_mode(
            self,
        ) -> crate::common::RegisterField<
            6,
            0x3,
            1,
            0,
            u8,
            u8,
            CccDeviceStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                6,
                0x3,
                1,
                0,
                u8,
                u8,
                CccDeviceStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Underflow error\n\nThis bit is only valid when this I3C Device is functioning as a Target, and is set when terminates a private read transfer initiated by the Active Controller is terminated by the device because of unavailability of data in the transmit buffer.\nThis bit is cleared only after the Active Controller reads the Device Status through a GETSTATUS CCC."]
        #[inline(always)]
        pub fn underflow_err(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<8,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Target Busy\n\nThis bit is set if any change is made by the Active Controller to the MRL register or occurance of any error.\nIt is cleared after Target application resumes the block operation by writing to the RESUME bit of the DEVICE_CONTROL register."]
        #[inline(always)]
        pub fn target_busy(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<9,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Overflow Error\n\nThis bit is only valid when this I3C Device is functioning as a Target, and is set when an overflow error condition is detected during a private write transfer initiated by the Active Controller.\nThis is cleared only after the Active Controller reads the Device Status through GETSTATUS CCC."]
        #[inline(always)]
        pub fn overflow_err(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<10,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Data not ready\n\nThis bit is only valid when this I3C Device is functioning as a Target, and is set when private a private read request initiated by the Active Controller is NACKED because of any of the following conditions\n    Command FIFO Empty.\n    Transmit FIFO threshold is not met.\n    Response FIFO Full. \n\nThis bit is cleared when the Active Controller issues GETSTATUS CCC or upon successful completion of the subsequent read transfer."]
        #[inline(always)]
        pub fn data_not_ready(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<11,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Buffer not available\n\nThis bit is only valid when this I3C Device is functioning as a Target, and is set when a private write request initiated by the Active Controller is NACKED because of RX buffer not having RX_BUF_THLD number of empty locations or Response buffer being full.\nIn SDR mode of operation this is cleared when the Active Controller issues GETSTATUS CCC or upon space becoming available in the buffer and the successful completion of the next write transfer.\nIn HDR mode of operation it is cleared only when the Active Controller issues GETSTATUS CCC."]
        #[inline(always)]
        pub fn buffer_not_avail(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<12,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Frame Error\n\nThis bit is only valid when this I3C Device is functioning as a Target, and is set when a private write request initiated by the Active Controller has a frame error in HDR-DDR/HDR-TSP/TSL mode.\nThis is cleared only after the Active Controller reads the device status through GETSTATUS_CCC."]
        #[inline(always)]
        pub fn frame_error(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, CccDeviceStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<13,1,0,CccDeviceStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CccDeviceStatus {
        #[inline(always)]
        fn default() -> CccDeviceStatus {
            <crate::RegValueT<CccDeviceStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DeviceAddrTablePointer_SPEC;
    impl crate::sealed::RegSpec for DeviceAddrTablePointer_SPEC {
        type DataType = u32;
    }

    #[doc = "Pointer for Device Address Table"]
    pub type DeviceAddrTablePointer = crate::RegValueT<DeviceAddrTablePointer_SPEC>;

    impl DeviceAddrTablePointer {
        #[doc = "Start Address of the Device Address Table in the internal memory."]
        #[inline(always)]
        pub fn p_dev_addr_table_start_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DeviceAddrTablePointer_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DeviceAddrTablePointer_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Depth of the Device Address Table in the internal memory."]
        #[inline(always)]
        pub fn dev_addr_table_depth(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            DeviceAddrTablePointer_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                DeviceAddrTablePointer_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DeviceAddrTablePointer {
        #[inline(always)]
        fn default() -> DeviceAddrTablePointer {
            <crate::RegValueT<DeviceAddrTablePointer_SPEC> as RegisterValue<_>>::new(721600)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTablePointer_SPEC;
    impl crate::sealed::RegSpec for DevCharTablePointer_SPEC {
        type DataType = u32;
    }

    #[doc = "Pointer for Device Characteristics Table"]
    pub type DevCharTablePointer = crate::RegValueT<DevCharTablePointer_SPEC>;

    impl DevCharTablePointer {
        #[doc = "Start Address of the Device Characteristics Table in the internal memory."]
        #[inline(always)]
        pub fn p_dev_char_table_start_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xfff,
            1,
            0,
            u16,
            u16,
            DevCharTablePointer_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                DevCharTablePointer_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Depth of Device Characteristics Table in the internal memory."]
        #[inline(always)]
        pub fn dev_char_table_depth(
            self,
        ) -> crate::common::RegisterField<
            12,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevCharTablePointer_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                12,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevCharTablePointer_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Current index of the Device Characteristics Table.\n\nThis field returns the current location of Device Characteristics Table index. Initially, this index points to 0.\n\nOnce the complete characteristics information of a Target device is written into Device Characteristics Table during ENTDAA, this index increments by 1. The first winning device information is stored in Device Characteristics Table index 0, the second winning device information in index 1, and so on.\n\nIf required, this index can be used to override the location, where characteristic information of Target devices on the I3C bus are written during ENTDAA. Hence, this field is useful only when the device is functioning as the Active Controller. During DEFTGTS CCC, the index always starts from 0.\n\nWhen the device is functioning as a Target, this field is read-only."]
        #[inline(always)]
        pub fn present_dev_char_table_indx(
            self,
        ) -> crate::common::RegisterField<
            19,
            0xf,
            1,
            0,
            u8,
            u8,
            DevCharTablePointer_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                19,
                0xf,
                1,
                0,
                u8,
                u8,
                DevCharTablePointer_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTablePointer {
        #[inline(always)]
        fn default() -> DevCharTablePointer {
            <crate::RegValueT<DevCharTablePointer_SPEC> as RegisterValue<_>>::new(180736)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct VendorSpecificRegPointer_SPEC;
    impl crate::sealed::RegSpec for VendorSpecificRegPointer_SPEC {
        type DataType = u32;
    }

    #[doc = "Pointer for Vendor Specific Registers."]
    pub type VendorSpecificRegPointer = crate::RegValueT<VendorSpecificRegPointer_SPEC>;

    impl VendorSpecificRegPointer {
        #[doc = "Start Address of Vendor specific registers."]
        #[inline(always)]
        pub fn p_vendor_reg_start_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            VendorSpecificRegPointer_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                VendorSpecificRegPointer_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for VendorSpecificRegPointer {
        #[inline(always)]
        fn default() -> VendorSpecificRegPointer {
            <crate::RegValueT<VendorSpecificRegPointer_SPEC> as RegisterValue<_>>::new(176)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtMipiIdValue_SPEC;
    impl crate::sealed::RegSpec for TgtMipiIdValue_SPEC {
        type DataType = u32;
    }

    #[doc = "I3C  MIPI Manufacturer ID Register"]
    pub type TgtMipiIdValue = crate::RegValueT<TgtMipiIdValue_SPEC>;

    impl TgtMipiIdValue {
        #[doc = "Specifies the Provisioned ID Type Selector (Provisioned ID \\[32\\]). \n\nValues:\n    0x0: Vendor Fixed Value\n    0x1: Random Value"]
        #[inline(always)]
        pub fn tgt_prov_id_sel(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, TgtMipiIdValue_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,TgtMipiIdValue_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the MIPI Manufacturer ID (Provisioned ID \\[47:33\\])."]
        #[inline(always)]
        pub fn tgt_mipi_mfg_id(
            self,
        ) -> crate::common::RegisterField<
            1,
            0x7fff,
            1,
            0,
            u16,
            u16,
            TgtMipiIdValue_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                1,
                0x7fff,
                1,
                0,
                u16,
                u16,
                TgtMipiIdValue_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TgtMipiIdValue {
        #[inline(always)]
        fn default() -> TgtMipiIdValue {
            <crate::RegValueT<TgtMipiIdValue_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtPidValue_SPEC;
    impl crate::sealed::RegSpec for TgtPidValue_SPEC {
        type DataType = u32;
    }

    #[doc = "I3C Normal Provisional ID Register"]
    pub type TgtPidValue = crate::RegValueT<TgtPidValue_SPEC>;

    impl TgtPidValue {
        #[doc = "Specifies the last 12 bit of the MIPI Provisioned ID of this I3C block (Provisioned ID  \\[11:0\\])."]
        #[inline(always)]
        pub fn tgt_pid_dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xfff,
            1,
            0,
            u16,
            u16,
            TgtPidValue_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                TgtPidValue_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Specifies the MIPI Instance ID of this I3C block (Provisioned ID  \\[15:12\\])."]
        #[inline(always)]
        pub fn tgt_inst_id(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, TgtPidValue_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,TgtPidValue_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the Part ID of this I3C block (PID\\[31:16\\])."]
        #[inline(always)]
        pub fn tgt_part_id(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TgtPidValue_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                TgtPidValue_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TgtPidValue {
        #[inline(always)]
        fn default() -> TgtPidValue {
            <crate::RegValueT<TgtPidValue_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtCharCtrl_SPEC;
    impl crate::sealed::RegSpec for TgtCharCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "I3C Target Characteristic Register."]
    pub type TgtCharCtrl = crate::RegValueT<TgtCharCtrl_SPEC>;

    impl TgtCharCtrl {
        #[doc = "Max Data Speed Limitation field in Bus Characteristic Register (BCR\\[0\\]). Specifies whether or not this I3C device has a maximum data speed limitation.\n\nIf this bit is set to 0, controller NACK\'s the GETMXDS CCC sent by the Active Controller.\nIf this bit is set to 1, controller returns the data in MAX_DATA_SPEED and MAX_READ_TURNAROUND register in response the GETMXDS CCC sent by the Active Controller. \n\nThe field is reset to its default value upon HW/SW Reset. SW must program the values again after issuing reset."]
        #[inline(always)]
        pub fn max_data_speed_limit(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, TgtCharCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,TgtCharCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn ibi_request_capable(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, TgtCharCtrl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,TgtCharCtrl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn ibi_payload(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, TgtCharCtrl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,TgtCharCtrl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn offline_capable(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, TgtCharCtrl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,TgtCharCtrl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn bridge_identifier(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, TgtCharCtrl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,TgtCharCtrl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "SDR Only or SDR and HDR Capable field in Bus Characteristic Register (BCR\\[5\\]).\n\nThis bit can be modified by the application if it does not want to advertize the Target\'s HDR capability to the Active Controller.\n\nThe field is Reset to its default value upon HW/SW Reset.\nSW must program the values again after issuing reset."]
        #[inline(always)]
        pub fn hdr_capable(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, TgtCharCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,TgtCharCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Role field in Bus Characteristic Register (BCR\\[7:6\\]).\n\nThis bit is set by default as 0x1 (device has Controller capabilities) and the application is not expected to change it.\nHowever, if the application chooses to operate the device as a Target-only device (no controlelr capability), then the Device Role can be overwritten as Target-only.\n\nValues:\n    0x0: I3C Target\n    0x1: I3C Controller capable\n\nThe field is Reset to its default value upon HW/SW Reset.\nSW must program the values again after issuing reset."]
        #[inline(always)]
        pub fn device_role(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, TgtCharCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,TgtCharCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "I3C Device Characteristic Regster (DCR) Value"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TgtCharCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,TgtCharCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "<HIDDEN>"]
        #[inline(always)]
        pub fn hdr_cap(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TgtCharCtrl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,TgtCharCtrl_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TgtCharCtrl {
        #[inline(always)]
        fn default() -> TgtCharCtrl {
            <crate::RegValueT<TgtCharCtrl_SPEC> as RegisterValue<_>>::new(65639)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtMaxLen_SPEC;
    impl crate::sealed::RegSpec for TgtMaxLen_SPEC {
        type DataType = u32;
    }

    #[doc = "I3C Max Write/Read Length Register."]
    pub type TgtMaxLen = crate::RegValueT<TgtMaxLen_SPEC>;

    impl TgtMaxLen {
        #[doc = "I3C Device Max Write Length"]
        #[inline(always)]
        pub fn mwl(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TgtMaxLen_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                TgtMaxLen_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "I3C Device Max Read Length"]
        #[inline(always)]
        pub fn mrl(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TgtMaxLen_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                TgtMaxLen_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TgtMaxLen {
        #[inline(always)]
        fn default() -> TgtMaxLen {
            <crate::RegValueT<TgtMaxLen_SPEC> as RegisterValue<_>>::new(16711935)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MaxReadTurnaround_SPEC;
    impl crate::sealed::RegSpec for MaxReadTurnaround_SPEC {
        type DataType = u32;
    }

    #[doc = "MXDS Maximum Read Turnaround Time."]
    pub type MaxReadTurnaround = crate::RegValueT<MaxReadTurnaround_SPEC>;

    impl MaxReadTurnaround {
        #[doc = "Specifies the maximum read turnaround time (in microseconds (us)) of this I3C device."]
        #[inline(always)]
        pub fn mxds_max_rd_turn(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            MaxReadTurnaround_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffff,
                1,
                0,
                u32,
                u32,
                MaxReadTurnaround_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MaxReadTurnaround {
        #[inline(always)]
        fn default() -> MaxReadTurnaround {
            <crate::RegValueT<MaxReadTurnaround_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MaxDataSpeed_SPEC;
    impl crate::sealed::RegSpec for MaxDataSpeed_SPEC {
        type DataType = u32;
    }

    #[doc = "Maximum Data Speed Register"]
    pub type MaxDataSpeed = crate::RegValueT<MaxDataSpeed_SPEC>;

    impl MaxDataSpeed {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn mxds_max_wr_speed(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,MaxDataSpeed_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the defining byte support of GETMXDS CCC                                                                                                                                                                                                                                   Values: \n- 0x0 (DEF_BYTE_0): Defining byte is not supported for \nGETMXDS CCC.\n- 0x1 (DEF_BYTE_1): Defining byte is supported for \nGETMXDS CCC"]
        #[inline(always)]
        pub fn mxds_def_byte_support(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,MaxDataSpeed_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn mxds_max_rd_speed(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,MaxDataSpeed_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn mxds_clk_data_turn(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0x7,
                1,
                0,
                u8,
                u8,
                MaxDataSpeed_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Specifies the stop support between write and read                                                                                                                                                                                                                                             Values: \n- 0x0 (STOP_PERMIT_0): Stop after write will cancel the \nread.\n- 0x1 (STOP_PERMIT_1): Target permits the write and read \nto be seperated by a STOP"]
        #[inline(always)]
        pub fn mxds_stop_permit(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<19,1,0,MaxDataSpeed_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This 2-bit integer indicates whether this I3C Device initially  acts with a given Activity State, after becoming Active  Controller on the Bus according to the Controller handoff flow                                                                                                                                                                                                                                                                                                                                          Values: \n- 0x0 (ACIVITY_STATE_0): Acts as Activity state 0.\n- 0x1 (ACIVITY_STATE_1): Acts as Activity state 1.\n- 0x2 (ACIVITY_STATE_2): Acts as Activity state 2.\n- 0x3 (ACIVITY_STATE_3): Acts as Activity state 3"]
        #[inline(always)]
        pub fn mxds_activity_state(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                24,
                0x3,
                1,
                0,
                u8,
                u8,
                MaxDataSpeed_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This bit indicates whether the Active Controller should set the  Bus to the Activity State indicated in bits 25:24 before handing  the Controller Role off to this I3C Device as part of the normal flow. \nValues: \n- 0x0 (SET_ACIVITY_STATE_0): The controller will not set \nthe Bus to any Activity state.\n- 0x1 (SET_ACIVITY_STATE_1): The controller will set the \nBus to any Activity state based on the value in 25:24 field \nof register"]
        #[inline(always)]
        pub fn mxds_set_activity_state(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MaxDataSpeed_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<26,1,0,MaxDataSpeed_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MaxDataSpeed {
        #[inline(always)]
        fn default() -> MaxDataSpeed {
            <crate::RegValueT<MaxDataSpeed_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtIntrReq_SPEC;
    impl crate::sealed::RegSpec for TgtIntrReq_SPEC {
        type DataType = u32;
    }

    #[doc = "Target Interrupt Request Register"]
    pub type TgtIntrReq = crate::RegValueT<TgtIntrReq_SPEC>;

    impl TgtIntrReq {
        #[doc = "Target Interrupt Request\n\nWhen set, the Target Controller attempts to issue the TIR on the I3C bus.\nOnce issued and when the Active Controller accepts (ACK), or if the block is unable to issue the TIR, then the block clears this bit automatically and updates the IBI_STS field.\nIf the NACK response is received for the TIR, the block reattempts the TIR upon detecting the next START condition from the Active Controller or after the Bus Available Time. \n\nOnce set, the application cannot clear this bit."]
        #[inline(always)]
        pub fn tir(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, TgtIntrReq_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_ctrl(
            self,
        ) -> crate::common::RegisterField<1, 0x3, 1, 0, u8, u8, TgtIntrReq_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<1,0x3,1,0,u8,u8,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Controller Role Request\n\nWhen set, the block attempts to issue the request to become the Active Controller on the I3C bus.\nOnce that is issued and the Active Controller accepts (ACK), or if the block is unable to issue the request, then the block clears this bit automatically and updates the IBI_STS field.\nIf NACK response is received for the request, the block reattempts the CR upon detecting the next START condition from the Active Controller or after the Bus Available time. \n\nOnce set, the application cannot clear this bit."]
        #[inline(always)]
        pub fn cr(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, TgtIntrReq_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, TgtIntrReq_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ce3_recovery(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, TgtIntrReq_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn mdb(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TgtIntrReq_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_data_length(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TgtIntrReq_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,TgtIntrReq_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TgtIntrReq {
        #[inline(always)]
        fn default() -> TgtIntrReq {
            <crate::RegValueT<TgtIntrReq_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtTirData_SPEC;
    impl crate::sealed::RegSpec for TgtTirData_SPEC {
        type DataType = u32;
    }

    #[doc = "Target Interrupt Request Data Register"]
    pub type TgtTirData = crate::RegValueT<TgtTirData_SPEC>;

    impl TgtTirData {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_data_byte0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TgtTirData_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,TgtTirData_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_data_byte1(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TgtTirData_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,TgtTirData_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_data_byte2(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TgtTirData_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,TgtTirData_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_data_byte3(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, TgtTirData_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,TgtTirData_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TgtTirData {
        #[inline(always)]
        fn default() -> TgtTirData {
            <crate::RegValueT<TgtTirData_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TgtIbiResp_SPEC;
    impl crate::sealed::RegSpec for TgtIbiResp_SPEC {
        type DataType = u32;
    }

    #[doc = "Target IBI Response Register"]
    pub type TgtIbiResp = crate::RegValueT<TgtIbiResp_SPEC>;

    impl TgtIbiResp {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_sts(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, TgtIbiResp_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,TgtIbiResp_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_resp_data_length(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xffff,
            1,
            0,
            u16,
            u16,
            TgtIbiResp_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xffff,
                1,
                0,
                u16,
                u16,
                TgtIbiResp_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TgtIbiResp {
        #[inline(always)]
        fn default() -> TgtIbiResp {
            <crate::RegValueT<TgtIbiResp_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DeviceCtrlExtended_SPEC;
    impl crate::sealed::RegSpec for DeviceCtrlExtended_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Control Extended Register"]
    pub type DeviceCtrlExtended = crate::RegValueT<DeviceCtrlExtended_SPEC>;

    impl DeviceCtrlExtended {
        #[doc = "This bit is used to select the initial device role before the block is enabled.\n\nThis field should only be written before the I3C block is enabled\nThis field is automatically updated by the block once the a role change takes place.\n\nValues:\n    0x0: Primary Controller (starts as the Active Controller and initializes/configures the I3C bus)\n    0x1: Secondary Controller (starts as a Target, but can become the Active Controller)"]
        #[inline(always)]
        pub fn dev_operation_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            u8,
            u8,
            DeviceCtrlExtended_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                u8,
                u8,
                DeviceCtrlExtended_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "In Target mode of operation, this bit serves as a control to ACK/NACK the GETACCCR CCC from the Active Controller. \n\nValues:\n    0x0: ACK GETACCCR CCC\n    0x1: NACK GETACCCR CCC"]
        #[inline(always)]
        pub fn getacccr_ack_ctrl(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, DeviceCtrlExtended_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,DeviceCtrlExtended_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn deep_sleep_cap(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, DeviceCtrlExtended_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,DeviceCtrlExtended_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DeviceCtrlExtended {
        #[inline(always)]
        fn default() -> DeviceCtrlExtended {
            <crate::RegValueT<DeviceCtrlExtended_SPEC> as RegisterValue<_>>::new(1)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclI3COdTiming_SPEC;
    impl crate::sealed::RegSpec for SclI3COdTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL I3C Open Drain Timing Register"]
    pub type SclI3COdTiming = crate::RegValueT<SclI3COdTiming_SPEC>;

    impl SclI3COdTiming {
        #[doc = "I3C Open Drain Low Count.\n\nSCL Open-drain low count for I3C transfers targeted to I3C devices."]
        #[inline(always)]
        pub fn i3c_od_lcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            SclI3COdTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SclI3COdTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I3C Open Drain High Count.\n\nSCL open-drain High count (I3C) for I3C transfers targeted to I3C devices."]
        #[inline(always)]
        pub fn i3c_od_hcnt(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            SclI3COdTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                SclI3COdTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclI3COdTiming {
        #[inline(always)]
        fn default() -> SclI3COdTiming {
            <crate::RegValueT<SclI3COdTiming_SPEC> as RegisterValue<_>>::new(655376)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclI3CPpTiming_SPEC;
    impl crate::sealed::RegSpec for SclI3CPpTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL I3C Push Pull Timing Register"]
    pub type SclI3CPpTiming = crate::RegValueT<SclI3CPpTiming_SPEC>;

    impl SclI3CPpTiming {
        #[doc = "I3C Push Pull Low Count.\n\nSCL Push-pull low count for I3C transfers targeted to I3C devices."]
        #[inline(always)]
        pub fn i3c_pp_lcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            SclI3CPpTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SclI3CPpTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I3C Push Pull High Count.\n\nSCL push-pull High count for I3C transfers targeted to I3C devices."]
        #[inline(always)]
        pub fn i3c_pp_hcnt(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            SclI3CPpTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                SclI3CPpTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclI3CPpTiming {
        #[inline(always)]
        fn default() -> SclI3CPpTiming {
            <crate::RegValueT<SclI3CPpTiming_SPEC> as RegisterValue<_>>::new(655370)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclI2CFmTiming_SPEC;
    impl crate::sealed::RegSpec for SclI2CFmTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL I2C Fast Mode Timing Register"]
    pub type SclI2CFmTiming = crate::RegValueT<SclI2CFmTiming_SPEC>;

    impl SclI2CFmTiming {
        #[doc = "I2C Fast Mode Low Count\n\nThe SCL open-drain low count timing for I2C fast mode transfers."]
        #[inline(always)]
        pub fn i2c_fm_lcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            SclI2CFmTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                SclI2CFmTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I2C Fast Mode High Count\n\nThe SCL open-drain high count timing for I2C fast mode transfers."]
        #[inline(always)]
        pub fn i2c_fm_hcnt(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            SclI2CFmTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                SclI2CFmTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclI2CFmTiming {
        #[inline(always)]
        fn default() -> SclI2CFmTiming {
            <crate::RegValueT<SclI2CFmTiming_SPEC> as RegisterValue<_>>::new(1048592)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclI2CFmpTiming_SPEC;
    impl crate::sealed::RegSpec for SclI2CFmpTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL I2C Fast Mode Plus Timing Register"]
    pub type SclI2CFmpTiming = crate::RegValueT<SclI2CFmpTiming_SPEC>;

    impl SclI2CFmpTiming {
        #[doc = "I2C Fast Mode Plus Low Count\n\nThe SCL open-drain low count timing for I2C fast mode plus transfers."]
        #[inline(always)]
        pub fn i2c_fmp_lcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            SclI2CFmpTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                SclI2CFmpTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I2C Fast Mode Plus High Count\n\nThe SCL open-drain high count timing for I2C fast mode plus transfers."]
        #[inline(always)]
        pub fn i2c_fmp_hcnt(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            SclI2CFmpTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                SclI2CFmpTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclI2CFmpTiming {
        #[inline(always)]
        fn default() -> SclI2CFmpTiming {
            <crate::RegValueT<SclI2CFmpTiming_SPEC> as RegisterValue<_>>::new(1048592)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclExtLcntTiming_SPEC;
    impl crate::sealed::RegSpec for SclExtLcntTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL Extended Low Count Timing Register."]
    pub type SclExtLcntTiming = crate::RegValueT<SclExtLcntTiming_SPEC>;

    impl SclExtLcntTiming {
        #[doc = "I3C Extended Low Count Register 1\n\nSDR1 uses this register field for determining the extended SCL low phase."]
        #[inline(always)]
        pub fn i3c_ext_lcnt_1(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            SclExtLcntTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                SclExtLcntTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I3C Extended Low Count Register 2\n\nSDR2 uses this register field for determining the extended SCL low phase."]
        #[inline(always)]
        pub fn i3c_ext_lcnt_2(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            SclExtLcntTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                SclExtLcntTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I3C Extended Low Count Register 3\n\nSDR3  uses this register field for determining the extended SCL low phase."]
        #[inline(always)]
        pub fn i3c_ext_lcnt_3(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            SclExtLcntTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                SclExtLcntTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "I3C Extended Low Count Register 4\n\nSDR4 uses this register field for determining the extended SCL low phase."]
        #[inline(always)]
        pub fn i3c_ext_lcnt_4(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            SclExtLcntTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                SclExtLcntTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclExtLcntTiming {
        #[inline(always)]
        fn default() -> SclExtLcntTiming {
            <crate::RegValueT<SclExtLcntTiming_SPEC> as RegisterValue<_>>::new(538976288)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclExtTermnLcntTiming_SPEC;
    impl crate::sealed::RegSpec for SclExtTermnLcntTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL Termination Bit Low Count Timing Register"]
    pub type SclExtTermnLcntTiming = crate::RegValueT<SclExtTermnLcntTiming_SPEC>;

    impl SclExtTermnLcntTiming {
        #[doc = "I3C Read Termination Bit Low count.\n\nExtended I3C Read Termination Bit low count for I3C Read transfers.\n\nEffective Termination-Bit Low Period is derived based on the SDR speed as shown below.\n    SDR0 speed: I3C_PP_LCNT + I3C_EXT_TERMN_LCNT\n    SDR1 speed: I3C_EXT_LCNT_1 + I3C_EXT_TERMN_LCNT\n    SDR2 speed: I3C_EXT_LCNT_2 + I3C_EXT_TERMN_LCNT\n    SDR3 speed: I3C_EXT_LCNT_3 + I3C_EXT_TERMN_LCNT\n    SDR4 speed: I3C_EXT_LCNT_4 + I3C_EXT_TERMN_LCNT"]
        #[inline(always)]
        pub fn i3c_ext_termn_lcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            SclExtTermnLcntTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                SclExtTermnLcntTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn stop_hld_cnt(
            self,
        ) -> crate::common::RegisterField<
            28,
            0xf,
            1,
            0,
            u8,
            u8,
            SclExtTermnLcntTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                SclExtTermnLcntTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclExtTermnLcntTiming {
        #[inline(always)]
        fn default() -> SclExtTermnLcntTiming {
            <crate::RegValueT<SclExtTermnLcntTiming_SPEC> as RegisterValue<_>>::new(268435456)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SdaHoldSwitchDlyTiming_SPEC;
    impl crate::sealed::RegSpec for SdaHoldSwitchDlyTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "SDA Hold and Mode Switch Delay Timing Register"]
    pub type SdaHoldSwitchDlyTiming = crate::RegValueT<SdaHoldSwitchDlyTiming_SPEC>;

    impl SdaHoldSwitchDlyTiming {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn sda_od_pp_switch_dly(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            u8,
            u8,
            SdaHoldSwitchDlyTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                u8,
                u8,
                SdaHoldSwitchDlyTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sda_pp_od_switch_dly(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x7,
            1,
            0,
            u8,
            u8,
            SdaHoldSwitchDlyTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x7,
                1,
                0,
                u8,
                u8,
                SdaHoldSwitchDlyTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sda_tx_hold(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x7,
            1,
            0,
            u8,
            u8,
            SdaHoldSwitchDlyTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x7,
                1,
                0,
                u8,
                u8,
                SdaHoldSwitchDlyTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SdaHoldSwitchDlyTiming {
        #[inline(always)]
        fn default() -> SdaHoldSwitchDlyTiming {
            <crate::RegValueT<SdaHoldSwitchDlyTiming_SPEC> as RegisterValue<_>>::new(65536)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BusFreeAvailTiming_SPEC;
    impl crate::sealed::RegSpec for BusFreeAvailTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "Bus Free and Available Timing Register"]
    pub type BusFreeAvailTiming = crate::RegValueT<BusFreeAvailTiming_SPEC>;

    impl BusFreeAvailTiming {
        #[doc = "I3C Bus Free Count Value\n\nThis register field is used only when functioning as the Active Controller.\n\nIn a Pure Bus System, this field represents the tCAS parameter.\nIn a Mixed Bus system, this field is expected to be programmed to tLOW of I2C Timing."]
        #[inline(always)]
        pub fn bus_free_time(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            BusFreeAvailTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                BusFreeAvailTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Bus Available Count Value\n\nThis register field is used only When functioning as a Target.\n\nThis field is used by the block to initiate an IBI after the STOP condition."]
        #[inline(always)]
        pub fn bus_available_time(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            BusFreeAvailTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                BusFreeAvailTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for BusFreeAvailTiming {
        #[inline(always)]
        fn default() -> BusFreeAvailTiming {
            <crate::RegValueT<BusFreeAvailTiming_SPEC> as RegisterValue<_>>::new(2097184)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BusIdleTiming_SPEC;
    impl crate::sealed::RegSpec for BusIdleTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "Bus Idle Timing Register"]
    pub type BusIdleTiming = crate::RegValueT<BusIdleTiming_SPEC>;

    impl BusIdleTiming {
        #[doc = "Bus Idle Count Value\n\nThis field is used by the block to initiate a Hot-Join request if the dynamic address is not valid."]
        #[inline(always)]
        pub fn bus_idle_time(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xfffff,
            1,
            0,
            u32,
            u32,
            BusIdleTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xfffff,
                1,
                0,
                u32,
                u32,
                BusIdleTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for BusIdleTiming {
        #[inline(always)]
        fn default() -> BusIdleTiming {
            <crate::RegValueT<BusIdleTiming_SPEC> as RegisterValue<_>>::new(32)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SclLowCtrExtTimeout_SPEC;
    impl crate::sealed::RegSpec for SclLowCtrExtTimeout_SPEC {
        type DataType = u32;
    }

    #[doc = "SCL LOW Controller Timeout"]
    pub type SclLowCtrExtTimeout = crate::RegValueT<SclLowCtrExtTimeout_SPEC>;

    impl SclLowCtrExtTimeout {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn scl_low_ctr_timeout_count(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3ffffff,
            1,
            0,
            u32,
            u32,
            SclLowCtrExtTimeout_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                SclLowCtrExtTimeout_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SclLowCtrExtTimeout {
        #[inline(always)]
        fn default() -> SclLowCtrExtTimeout {
            <crate::RegValueT<SclLowCtrExtTimeout_SPEC> as RegisterValue<_>>::new(3500000)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ReleaseSdaTiming_SPEC;
    impl crate::sealed::RegSpec for ReleaseSdaTiming_SPEC {
        type DataType = u32;
    }

    #[doc = "Release SDA count value."]
    pub type ReleaseSdaTiming = crate::RegValueT<ReleaseSdaTiming_SPEC>;

    impl ReleaseSdaTiming {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn release_sda_time(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xfffff,
            1,
            0,
            u32,
            u32,
            ReleaseSdaTiming_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xfffff,
                1,
                0,
                u32,
                u32,
                ReleaseSdaTiming_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ReleaseSdaTiming {
        #[inline(always)]
        fn default() -> ReleaseSdaTiming {
            <crate::RegValueT<ReleaseSdaTiming_SPEC> as RegisterValue<_>>::new(20000)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtTxDataPort0_SPEC;
    impl crate::sealed::RegSpec for ExtTxDataPort0_SPEC {
        type DataType = u32;
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 0 TX Data Port Register"]
    pub type ExtTxDataPort0 = crate::RegValueT<ExtTxDataPort0_SPEC>;

    impl ExtTxDataPort0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_data_port_0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ExtTxDataPort0_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                ExtTxDataPort0_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ExtTxDataPort0 {
        #[inline(always)]
        fn default() -> ExtTxDataPort0 {
            <crate::RegValueT<ExtTxDataPort0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtTxDataPort1_SPEC;
    impl crate::sealed::RegSpec for ExtTxDataPort1_SPEC {
        type DataType = u32;
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 1 TX Data Port Register"]
    pub type ExtTxDataPort1 = crate::RegValueT<ExtTxDataPort1_SPEC>;

    impl ExtTxDataPort1 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_data_port_1(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ExtTxDataPort1_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                ExtTxDataPort1_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ExtTxDataPort1 {
        #[inline(always)]
        fn default() -> ExtTxDataPort1 {
            <crate::RegValueT<ExtTxDataPort1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtTxDataPort2_SPEC;
    impl crate::sealed::RegSpec for ExtTxDataPort2_SPEC {
        type DataType = u32;
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 2 TX Data Port Register"]
    pub type ExtTxDataPort2 = crate::RegValueT<ExtTxDataPort2_SPEC>;

    impl ExtTxDataPort2 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_data_port_2(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ExtTxDataPort2_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                ExtTxDataPort2_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ExtTxDataPort2 {
        #[inline(always)]
        fn default() -> ExtTxDataPort2 {
            <crate::RegValueT<ExtTxDataPort2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtTxDataPort3_SPEC;
    impl crate::sealed::RegSpec for ExtTxDataPort3_SPEC {
        type DataType = u32;
    }

    #[doc = "DWC_mipi_i3c Directed read Vendor-specific CCC 3 TX Data Port Register"]
    pub type ExtTxDataPort3 = crate::RegValueT<ExtTxDataPort3_SPEC>;

    impl ExtTxDataPort3 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_data_port_3(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ExtTxDataPort3_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                ExtTxDataPort3_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ExtTxDataPort3 {
        #[inline(always)]
        fn default() -> ExtTxDataPort3 {
            <crate::RegValueT<ExtTxDataPort3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ext01DataBufStsLevel_SPEC;
    impl crate::sealed::RegSpec for Ext01DataBufStsLevel_SPEC {
        type DataType = u32;
    }

    #[doc = "Vendor-specific CCC types 0 and 1 Data Buffer Status Level Register"]
    pub type Ext01DataBufStsLevel = crate::RegValueT<Ext01DataBufStsLevel_SPEC>;

    impl Ext01DataBufStsLevel {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_0_tx_buf_empty_loc(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            Ext01DataBufStsLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Ext01DataBufStsLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_1_tx_buf_empty_loc(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            Ext01DataBufStsLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Ext01DataBufStsLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Ext01DataBufStsLevel {
        #[inline(always)]
        fn default() -> Ext01DataBufStsLevel {
            <crate::RegValueT<Ext01DataBufStsLevel_SPEC> as RegisterValue<_>>::new(131074)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ext23DataBufStsLevel_SPEC;
    impl crate::sealed::RegSpec for Ext23DataBufStsLevel_SPEC {
        type DataType = u32;
    }

    #[doc = "Vendor-specific CCC types 2 and 3 Data Buffer Status Level Register"]
    pub type Ext23DataBufStsLevel = crate::RegValueT<Ext23DataBufStsLevel_SPEC>;

    impl Ext23DataBufStsLevel {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_2_tx_buf_empty_loc(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            Ext23DataBufStsLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                Ext23DataBufStsLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_3_tx_buf_empty_loc(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            Ext23DataBufStsLevel_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Ext23DataBufStsLevel_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Ext23DataBufStsLevel {
        #[inline(always)]
        fn default() -> Ext23DataBufStsLevel {
            <crate::RegValueT<Ext23DataBufStsLevel_SPEC> as RegisterValue<_>>::new(131074)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtCmdReg0_SPEC;
    impl crate::sealed::RegSpec for ExtCmdReg0_SPEC {
        type DataType = u32;
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 0 Register"]
    pub type ExtCmdReg0 = crate::RegValueT<ExtCmdReg0_SPEC>;

    impl ExtCmdReg0 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn tid(
            self,
        ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, ExtCmdReg0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x7,1,0,u8,u8,ExtCmdReg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dl_lsb(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, ExtCmdReg0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,ExtCmdReg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn defining_byte(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, ExtCmdReg0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,ExtCmdReg0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ccc_type(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, ExtCmdReg0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,ExtCmdReg0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ExtCmdReg0 {
        #[inline(always)]
        fn default() -> ExtCmdReg0 {
            <crate::RegValueT<ExtCmdReg0_SPEC> as RegisterValue<_>>::new(56)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtCmdReg1_SPEC;
    impl crate::sealed::RegSpec for ExtCmdReg1_SPEC {
        type DataType = u32;
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 1 Register"]
    pub type ExtCmdReg1 = crate::RegValueT<ExtCmdReg1_SPEC>;

    impl ExtCmdReg1 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn tid(
            self,
        ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, ExtCmdReg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x7,1,0,u8,u8,ExtCmdReg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dl_lsb(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, ExtCmdReg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,ExtCmdReg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn defining_byte(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, ExtCmdReg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,ExtCmdReg1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ccc_type(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, ExtCmdReg1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,ExtCmdReg1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ExtCmdReg1 {
        #[inline(always)]
        fn default() -> ExtCmdReg1 {
            <crate::RegValueT<ExtCmdReg1_SPEC> as RegisterValue<_>>::new(56)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtCmdReg2_SPEC;
    impl crate::sealed::RegSpec for ExtCmdReg2_SPEC {
        type DataType = u32;
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 2 Register"]
    pub type ExtCmdReg2 = crate::RegValueT<ExtCmdReg2_SPEC>;

    impl ExtCmdReg2 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn tid(
            self,
        ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, ExtCmdReg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x7,1,0,u8,u8,ExtCmdReg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dl_lsb(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, ExtCmdReg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,ExtCmdReg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn defining_byte(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, ExtCmdReg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,ExtCmdReg2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ccc_type(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, ExtCmdReg2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,ExtCmdReg2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ExtCmdReg2 {
        #[inline(always)]
        fn default() -> ExtCmdReg2 {
            <crate::RegValueT<ExtCmdReg2_SPEC> as RegisterValue<_>>::new(56)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtCmdReg3_SPEC;
    impl crate::sealed::RegSpec for ExtCmdReg3_SPEC {
        type DataType = u32;
    }

    #[doc = "TID, CCC type value and Defining Byte of Vendor-specific CCC 3 Register"]
    pub type ExtCmdReg3 = crate::RegValueT<ExtCmdReg3_SPEC>;

    impl ExtCmdReg3 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn tid(
            self,
        ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, ExtCmdReg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x7,1,0,u8,u8,ExtCmdReg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dl_lsb(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, ExtCmdReg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,ExtCmdReg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn defining_byte(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, ExtCmdReg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,ExtCmdReg3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ccc_type(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, ExtCmdReg3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,ExtCmdReg3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ExtCmdReg3 {
        #[inline(always)]
        fn default() -> ExtCmdReg3 {
            <crate::RegValueT<ExtCmdReg3_SPEC> as RegisterValue<_>>::new(56)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ExtTxQueueResetCtrl_SPEC;
    impl crate::sealed::RegSpec for ExtTxQueueResetCtrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Individual Vendor CCC buffer reset."]
    pub type ExtTxQueueResetCtrl = crate::RegValueT<ExtTxQueueResetCtrl_SPEC>;

    impl ExtTxQueueResetCtrl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_fifo_rst_0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ExtTxQueueResetCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,ExtTxQueueResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_fifo_rst_1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ExtTxQueueResetCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,ExtTxQueueResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_fifo_rst_2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ExtTxQueueResetCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,ExtTxQueueResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ext_tx_fifo_rst_3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ExtTxQueueResetCtrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,ExtTxQueueResetCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ExtTxQueueResetCtrl {
        #[inline(always)]
        fn default() -> ExtTxQueueResetCtrl {
            <crate::RegValueT<ExtTxQueueResetCtrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable1Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable1Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device1, MSB_PROVISIONAL_ID"]
    pub type DevCharTable1Loc1 = crate::RegValueT<DevCharTable1Loc1_SPEC>;

    impl DevCharTable1Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable1Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable1Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable1Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable1Loc1 {
            <crate::RegValueT<DevCharTable1Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable1Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable1Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device1, LSB_PROVISIONAL_ID"]
    pub type DevCharTable1Loc2 = crate::RegValueT<DevCharTable1Loc2_SPEC>;

    impl DevCharTable1Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable1Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable1Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable1Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable1Loc2 {
            <crate::RegValueT<DevCharTable1Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable1Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable1Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device1, BCR, DCR"]
    pub type DevCharTable1Loc3 = crate::RegValueT<DevCharTable1Loc3_SPEC>;

    impl DevCharTable1Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable1Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable1Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable1Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable1Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable1Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable1Loc3 {
            <crate::RegValueT<DevCharTable1Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable1Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable1Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device1, DEV_DYNAMIC_ADDR"]
    pub type DevCharTable1Loc4 = crate::RegValueT<DevCharTable1Loc4_SPEC>;

    impl DevCharTable1Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable1Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable1Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable1Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable1Loc4 {
            <crate::RegValueT<DevCharTable1Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable2Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable2Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device2"]
    pub type DevCharTable2Loc1 = crate::RegValueT<DevCharTable2Loc1_SPEC>;

    impl DevCharTable2Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable2Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable2Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable2Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable2Loc1 {
            <crate::RegValueT<DevCharTable2Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable2Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable2Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device2"]
    pub type DevCharTable2Loc2 = crate::RegValueT<DevCharTable2Loc2_SPEC>;

    impl DevCharTable2Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable2Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable2Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable2Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable2Loc2 {
            <crate::RegValueT<DevCharTable2Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable2Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable2Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device2"]
    pub type DevCharTable2Loc3 = crate::RegValueT<DevCharTable2Loc3_SPEC>;

    impl DevCharTable2Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable2Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable2Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable2Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable2Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable2Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable2Loc3 {
            <crate::RegValueT<DevCharTable2Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable2Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable2Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device2"]
    pub type DevCharTable2Loc4 = crate::RegValueT<DevCharTable2Loc4_SPEC>;

    impl DevCharTable2Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable2Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable2Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable2Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable2Loc4 {
            <crate::RegValueT<DevCharTable2Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable3Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable3Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device3"]
    pub type DevCharTable3Loc1 = crate::RegValueT<DevCharTable3Loc1_SPEC>;

    impl DevCharTable3Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable3Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable3Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable3Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable3Loc1 {
            <crate::RegValueT<DevCharTable3Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable3Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable3Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device3"]
    pub type DevCharTable3Loc2 = crate::RegValueT<DevCharTable3Loc2_SPEC>;

    impl DevCharTable3Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable3Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable3Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable3Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable3Loc2 {
            <crate::RegValueT<DevCharTable3Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable3Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable3Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device3"]
    pub type DevCharTable3Loc3 = crate::RegValueT<DevCharTable3Loc3_SPEC>;

    impl DevCharTable3Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable3Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable3Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable3Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable3Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable3Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable3Loc3 {
            <crate::RegValueT<DevCharTable3Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable3Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable3Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device3"]
    pub type DevCharTable3Loc4 = crate::RegValueT<DevCharTable3Loc4_SPEC>;

    impl DevCharTable3Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable3Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable3Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable3Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable3Loc4 {
            <crate::RegValueT<DevCharTable3Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable4Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable4Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device4"]
    pub type DevCharTable4Loc1 = crate::RegValueT<DevCharTable4Loc1_SPEC>;

    impl DevCharTable4Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable4Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable4Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable4Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable4Loc1 {
            <crate::RegValueT<DevCharTable4Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable4Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable4Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device4"]
    pub type DevCharTable4Loc2 = crate::RegValueT<DevCharTable4Loc2_SPEC>;

    impl DevCharTable4Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable4Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable4Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable4Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable4Loc2 {
            <crate::RegValueT<DevCharTable4Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable4Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable4Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device4"]
    pub type DevCharTable4Loc3 = crate::RegValueT<DevCharTable4Loc3_SPEC>;

    impl DevCharTable4Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable4Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable4Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable4Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable4Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable4Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable4Loc3 {
            <crate::RegValueT<DevCharTable4Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable4Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable4Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device4"]
    pub type DevCharTable4Loc4 = crate::RegValueT<DevCharTable4Loc4_SPEC>;

    impl DevCharTable4Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable4Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable4Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable4Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable4Loc4 {
            <crate::RegValueT<DevCharTable4Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable5Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable5Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device5"]
    pub type DevCharTable5Loc1 = crate::RegValueT<DevCharTable5Loc1_SPEC>;

    impl DevCharTable5Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable5Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable5Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable5Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable5Loc1 {
            <crate::RegValueT<DevCharTable5Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable5Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable5Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device10"]
    pub type DevCharTable5Loc2 = crate::RegValueT<DevCharTable5Loc2_SPEC>;

    impl DevCharTable5Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable5Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable5Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable5Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable5Loc2 {
            <crate::RegValueT<DevCharTable5Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable5Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable5Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device5"]
    pub type DevCharTable5Loc3 = crate::RegValueT<DevCharTable5Loc3_SPEC>;

    impl DevCharTable5Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable5Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable5Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable5Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable5Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable5Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable5Loc3 {
            <crate::RegValueT<DevCharTable5Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable5Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable5Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device5"]
    pub type DevCharTable5Loc4 = crate::RegValueT<DevCharTable5Loc4_SPEC>;

    impl DevCharTable5Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable5Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable5Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable5Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable5Loc4 {
            <crate::RegValueT<DevCharTable5Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable6Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable6Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device6"]
    pub type DevCharTable6Loc1 = crate::RegValueT<DevCharTable6Loc1_SPEC>;

    impl DevCharTable6Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable6Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable6Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable6Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable6Loc1 {
            <crate::RegValueT<DevCharTable6Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable6Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable6Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device6"]
    pub type DevCharTable6Loc2 = crate::RegValueT<DevCharTable6Loc2_SPEC>;

    impl DevCharTable6Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable6Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable6Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable6Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable6Loc2 {
            <crate::RegValueT<DevCharTable6Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable6Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable6Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device6"]
    pub type DevCharTable6Loc3 = crate::RegValueT<DevCharTable6Loc3_SPEC>;

    impl DevCharTable6Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable6Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable6Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable6Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable6Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable6Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable6Loc3 {
            <crate::RegValueT<DevCharTable6Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable6Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable6Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device6"]
    pub type DevCharTable6Loc4 = crate::RegValueT<DevCharTable6Loc4_SPEC>;

    impl DevCharTable6Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable6Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable6Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable6Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable6Loc4 {
            <crate::RegValueT<DevCharTable6Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable7Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable7Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device3"]
    pub type DevCharTable7Loc1 = crate::RegValueT<DevCharTable7Loc1_SPEC>;

    impl DevCharTable7Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable7Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable7Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable7Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable7Loc1 {
            <crate::RegValueT<DevCharTable7Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable7Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable7Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device7"]
    pub type DevCharTable7Loc2 = crate::RegValueT<DevCharTable7Loc2_SPEC>;

    impl DevCharTable7Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable7Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable7Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable7Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable7Loc2 {
            <crate::RegValueT<DevCharTable7Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable7Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable7Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device7"]
    pub type DevCharTable7Loc3 = crate::RegValueT<DevCharTable7Loc3_SPEC>;

    impl DevCharTable7Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable7Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable7Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable7Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable7Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable7Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable7Loc3 {
            <crate::RegValueT<DevCharTable7Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable7Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable7Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device7"]
    pub type DevCharTable7Loc4 = crate::RegValueT<DevCharTable7Loc4_SPEC>;

    impl DevCharTable7Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable7Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable7Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable7Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable7Loc4 {
            <crate::RegValueT<DevCharTable7Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable8Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable8Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device8"]
    pub type DevCharTable8Loc1 = crate::RegValueT<DevCharTable8Loc1_SPEC>;

    impl DevCharTable8Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable8Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable8Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable8Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable8Loc1 {
            <crate::RegValueT<DevCharTable8Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable8Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable8Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device8"]
    pub type DevCharTable8Loc2 = crate::RegValueT<DevCharTable8Loc2_SPEC>;

    impl DevCharTable8Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable8Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable8Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable8Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable8Loc2 {
            <crate::RegValueT<DevCharTable8Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable8Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable8Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device8"]
    pub type DevCharTable8Loc3 = crate::RegValueT<DevCharTable8Loc3_SPEC>;

    impl DevCharTable8Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable8Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable8Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable8Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable8Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable8Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable8Loc3 {
            <crate::RegValueT<DevCharTable8Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable8Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable8Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device10"]
    pub type DevCharTable8Loc4 = crate::RegValueT<DevCharTable8Loc4_SPEC>;

    impl DevCharTable8Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable8Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable8Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable8Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable8Loc4 {
            <crate::RegValueT<DevCharTable8Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable9Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable9Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device9"]
    pub type DevCharTable9Loc1 = crate::RegValueT<DevCharTable9Loc1_SPEC>;

    impl DevCharTable9Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable9Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable9Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable9Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable9Loc1 {
            <crate::RegValueT<DevCharTable9Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable9Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable9Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device9"]
    pub type DevCharTable9Loc2 = crate::RegValueT<DevCharTable9Loc2_SPEC>;

    impl DevCharTable9Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable9Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable9Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable9Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable9Loc2 {
            <crate::RegValueT<DevCharTable9Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable9Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable9Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device9"]
    pub type DevCharTable9Loc3 = crate::RegValueT<DevCharTable9Loc3_SPEC>;

    impl DevCharTable9Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable9Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable9Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable9Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable9Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable9Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable9Loc3 {
            <crate::RegValueT<DevCharTable9Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable9Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable9Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device9"]
    pub type DevCharTable9Loc4 = crate::RegValueT<DevCharTable9Loc4_SPEC>;

    impl DevCharTable9Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable9Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable9Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable9Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable9Loc4 {
            <crate::RegValueT<DevCharTable9Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable10Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable10Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device10"]
    pub type DevCharTable10Loc1 = crate::RegValueT<DevCharTable10Loc1_SPEC>;

    impl DevCharTable10Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable10Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable10Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable10Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable10Loc1 {
            <crate::RegValueT<DevCharTable10Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable10Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable10Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-2 of Device10"]
    pub type DevCharTable10Loc2 = crate::RegValueT<DevCharTable10Loc2_SPEC>;

    impl DevCharTable10Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable10Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable10Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable10Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable10Loc2 {
            <crate::RegValueT<DevCharTable10Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable10Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable10Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device10"]
    pub type DevCharTable10Loc3 = crate::RegValueT<DevCharTable10Loc3_SPEC>;

    impl DevCharTable10Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable10Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable10Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable10Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable10Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable10Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable10Loc3 {
            <crate::RegValueT<DevCharTable10Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable10Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable10Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device10"]
    pub type DevCharTable10Loc4 = crate::RegValueT<DevCharTable10Loc4_SPEC>;

    impl DevCharTable10Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable10Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable10Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable10Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable10Loc4 {
            <crate::RegValueT<DevCharTable10Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable11Loc1_SPEC;
    impl crate::sealed::RegSpec for DevCharTable11Loc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-1 of Device11"]
    pub type DevCharTable11Loc1 = crate::RegValueT<DevCharTable11Loc1_SPEC>;

    impl DevCharTable11Loc1 {
        #[doc = "The 32 Most Significant Bits (MSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn msb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DevCharTable11Loc1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DevCharTable11Loc1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable11Loc1 {
        #[inline(always)]
        fn default() -> DevCharTable11Loc1 {
            <crate::RegValueT<DevCharTable11Loc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable11Loc2_SPEC;
    impl crate::sealed::RegSpec for DevCharTable11Loc2_SPEC {
        type DataType = u32;
    }

    #[doc = "0"]
    pub type DevCharTable11Loc2 = crate::RegValueT<DevCharTable11Loc2_SPEC>;

    impl DevCharTable11Loc2 {
        #[doc = "The 16 Least Significant Bits (LSBs) from the 48-bit MIPI Provisioned ID"]
        #[inline(always)]
        pub fn lsb_provisional_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DevCharTable11Loc2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DevCharTable11Loc2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable11Loc2 {
        #[inline(always)]
        fn default() -> DevCharTable11Loc2 {
            <crate::RegValueT<DevCharTable11Loc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable11Loc3_SPEC;
    impl crate::sealed::RegSpec for DevCharTable11Loc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-3 of Device11"]
    pub type DevCharTable11Loc3 = crate::RegValueT<DevCharTable11Loc3_SPEC>;

    impl DevCharTable11Loc3 {
        #[doc = "Device Characteristic Register (DCR)"]
        #[inline(always)]
        pub fn dcr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable11Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable11Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Bus Characteristic Register (BCR)"]
        #[inline(always)]
        pub fn bcr(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable11Loc3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable11Loc3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable11Loc3 {
        #[inline(always)]
        fn default() -> DevCharTable11Loc3 {
            <crate::RegValueT<DevCharTable11Loc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevCharTable11Loc4_SPEC;
    impl crate::sealed::RegSpec for DevCharTable11Loc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Characteristic Table Location-4 of Device11"]
    pub type DevCharTable11Loc4 = crate::RegValueT<DevCharTable11Loc4_SPEC>;

    impl DevCharTable11Loc4 {
        #[doc = "Dynamic Address assigned to the device."]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DevCharTable11Loc4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DevCharTable11Loc4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DevCharTable11Loc4 {
        #[inline(always)]
        fn default() -> DevCharTable11Loc4 {
            <crate::RegValueT<DevCharTable11Loc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc1_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc1_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device1"]
    pub type DevAddrTableLoc1 = crate::RegValueT<DevAddrTableLoc1_SPEC>;

    impl DevAddrTableLoc1 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is an I3C Device\n    0x1: Device is a Legacy I2C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc1 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc1 {
            <crate::RegValueT<DevAddrTableLoc1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc2_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc2_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device2"]
    pub type DevAddrTableLoc2 = crate::RegValueT<DevAddrTableLoc2_SPEC>;

    impl DevAddrTableLoc2 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc2_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc2_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc2 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc2 {
            <crate::RegValueT<DevAddrTableLoc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc3_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc3_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device3"]
    pub type DevAddrTableLoc3 = crate::RegValueT<DevAddrTableLoc3_SPEC>;

    impl DevAddrTableLoc3 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc3_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc3_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc3_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc3_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc3_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc3_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc3_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc3_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc3 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc3 {
            <crate::RegValueT<DevAddrTableLoc3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc4_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc4_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device4"]
    pub type DevAddrTableLoc4 = crate::RegValueT<DevAddrTableLoc4_SPEC>;

    impl DevAddrTableLoc4 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc4_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc4_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc4_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc4 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc4 {
            <crate::RegValueT<DevAddrTableLoc4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc5_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc5_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device5"]
    pub type DevAddrTableLoc5 = crate::RegValueT<DevAddrTableLoc5_SPEC>;

    impl DevAddrTableLoc5 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc5_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc5_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc5_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc5_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc5_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc5_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc5_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc5_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc5_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc5_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc5_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc5_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc5_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc5 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc5 {
            <crate::RegValueT<DevAddrTableLoc5_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc6_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc6_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device6"]
    pub type DevAddrTableLoc6 = crate::RegValueT<DevAddrTableLoc6_SPEC>;

    impl DevAddrTableLoc6 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc6_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc6_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc6_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc6_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc6_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc6_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc6_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc6_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc6_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc6_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc6_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc6_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc6_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc6 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc6 {
            <crate::RegValueT<DevAddrTableLoc6_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc7_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc7_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device7"]
    pub type DevAddrTableLoc7 = crate::RegValueT<DevAddrTableLoc7_SPEC>;

    impl DevAddrTableLoc7 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc7_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc7_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc7_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc7_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc7_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc7_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc7_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc7_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc7_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc7_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc7_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc7_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc7_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc7 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc7 {
            <crate::RegValueT<DevAddrTableLoc7_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc8_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc8_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device8"]
    pub type DevAddrTableLoc8 = crate::RegValueT<DevAddrTableLoc8_SPEC>;

    impl DevAddrTableLoc8 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc8_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc8_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc8_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc8_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc8_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc8_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc8_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc8_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc8_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc8_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc8_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc8_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc8_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc8_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc8_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc8_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc8_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc8_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc8 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc8 {
            <crate::RegValueT<DevAddrTableLoc8_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc9_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc9_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device9"]
    pub type DevAddrTableLoc9 = crate::RegValueT<DevAddrTableLoc9_SPEC>;

    impl DevAddrTableLoc9 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc9_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc9_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc9_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc9_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc9_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc9_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc9_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc9_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc9_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc9_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc9_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc9_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc9_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc9_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc9_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc9_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc9_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc9_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc9 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc9 {
            <crate::RegValueT<DevAddrTableLoc9_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc10_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc10_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device10"]
    pub type DevAddrTableLoc10 = crate::RegValueT<DevAddrTableLoc10_SPEC>;

    impl DevAddrTableLoc10 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc10_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc10_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc10_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc10_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc10_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc10_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc10_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc10_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc10_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc10_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc10_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc10_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc10_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc10_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc10_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc10_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc10_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc10_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc10 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc10 {
            <crate::RegValueT<DevAddrTableLoc10_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DevAddrTableLoc11_SPEC;
    impl crate::sealed::RegSpec for DevAddrTableLoc11_SPEC {
        type DataType = u32;
    }

    #[doc = "Device Address Table of Device11"]
    pub type DevAddrTableLoc11 = crate::RegValueT<DevAddrTableLoc11_SPEC>;

    impl DevAddrTableLoc11 {
        #[doc = "Device Static Address."]
        #[inline(always)]
        pub fn dev_static_addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc11_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc11_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_pec_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, DevAddrTableLoc11_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,DevAddrTableLoc11_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibi_with_data(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, DevAddrTableLoc11_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,DevAddrTableLoc11_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tir_reject(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, DevAddrTableLoc11_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,DevAddrTableLoc11_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_reject(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, DevAddrTableLoc11_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,DevAddrTableLoc11_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ts(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, DevAddrTableLoc11_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,DevAddrTableLoc11_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Device Dynamic Address with parity. \n\nThis field consists of a Dynamic Address and a Parity Bit.\nThe LSBs \\[22:16\\] consist of the Dynamic Address to be assigned for the winning I3C device when using ENTDAA command.\nThe MSB \\[23\\] is the odd parity of the 7-bit Dynamic Address used for ENTDAA address assignment (~XOR(DEV_DYNAMIC_ADDR\\[22:16\\])"]
        #[inline(always)]
        pub fn dev_dynamic_addr(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc11_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc11_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "This field is used to set the Device NACK Retry count for the particular device.\n\nIf the Device NACKs for the device address, the block automatically retries the transfer until this count expires.\nIf the Target NACKs for the mentioned number of retries, then the block generates an error response and moves to the Halt state.\n\nThis feature is used for Retry Model for the following features mentioned in the I3C Specification:\n=> Retry Model for Direct GET CCC Commands\n=> The incoming TIR-IBI matches with the Target address initated by the Active Controller"]
        #[inline(always)]
        pub fn dev_nack_retry_cnt(
            self,
        ) -> crate::common::RegisterField<
            29,
            0x3,
            1,
            0,
            u8,
            u8,
            DevAddrTableLoc11_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                29,
                0x3,
                1,
                0,
                u8,
                u8,
                DevAddrTableLoc11_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Legacy I2C Device\n\nValues:\n    0x0: Device is a Legacy I2C Device\n    0x1: Device is an I3C Device"]
        #[inline(always)]
        pub fn legacy_i2c_device(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DevAddrTableLoc11_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,DevAddrTableLoc11_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DevAddrTableLoc11 {
        #[inline(always)]
        fn default() -> DevAddrTableLoc11 {
            <crate::RegValueT<DevAddrTableLoc11_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
