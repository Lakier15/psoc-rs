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
#[doc = r"SD/eMMC Host Controller"]
unsafe impl ::core::marker::Send for super::Sdhc {}
unsafe impl ::core::marker::Sync for super::Sdhc {}
impl super::Sdhc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "MMIO at SDHC wrapper level"]
    #[inline(always)]
    pub const fn wrap(self) -> crate::sdhc::Wrap {
        unsafe { crate::sdhc::_Wrap::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }

    #[doc = "MMIO for Synopsys Mobile Storage Host Controller IP"]
    #[inline(always)]
    pub const fn core(self) -> crate::sdhc::Core {
        unsafe { crate::sdhc::_Core::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(4096usize)) }
    }
}

#[doc = "MMIO at SDHC wrapper level"]
#[non_exhaustive]
pub struct _Wrap;

#[doc = "MMIO at SDHC wrapper level"]
pub type Wrap = &'static _Wrap;

unsafe impl ::core::marker::Sync for _Wrap {}
impl _Wrap {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Top level wrapper control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<wrap::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<wrap::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }
}

unsafe impl AsPtr for _Wrap {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod wrap {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctl_SPEC;
    impl crate::sealed::RegSpec for Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Top level wrapper control"]
    pub type Ctl = crate::RegValueT<Ctl_SPEC>;

    impl Ctl {
        #[doc = "IP Enable:\n0: IP disabled, RAM in DeepSleep, SDHC_CORE regs are inaccessible (any attempts to access will result in AHB Error responses), IP is NOT held in reset but the clocks are gated\n1: IP enabled, normal operation"]
        #[inline(always)]
        pub fn enable(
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
            <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "MMIO for Synopsys Mobile Storage Host Controller IP"]
#[non_exhaustive]
pub struct _Core;

#[doc = "MMIO for Synopsys Mobile Storage Host Controller IP"]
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

    #[doc = "SDMA System Address register"]
    #[inline(always)]
    pub const fn sdmasa_r(
        &self,
    ) -> &'static crate::common::Reg<core::SdmasaR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SdmasaR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Block Size register"]
    #[inline(always)]
    pub const fn blocksize_r(
        &self,
    ) -> &'static crate::common::Reg<core::BlocksizeR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BlocksizeR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "16-bit Block Count register"]
    #[inline(always)]
    pub const fn blockcount_r(
        &self,
    ) -> &'static crate::common::Reg<core::BlockcountR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BlockcountR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6usize),
            )
        }
    }

    #[doc = "Argument register"]
    #[inline(always)]
    pub const fn argument_r(
        &self,
    ) -> &'static crate::common::Reg<core::ArgumentR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ArgumentR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Transfer Mode register"]
    #[inline(always)]
    pub const fn xfer_mode_r(
        &self,
    ) -> &'static crate::common::Reg<core::XferModeR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::XferModeR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Command register"]
    #[inline(always)]
    pub const fn cmd_r(&self) -> &'static crate::common::Reg<core::CmdR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::CmdR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(14usize),
            )
        }
    }

    #[doc = "Response Register 0/1"]
    #[inline(always)]
    pub const fn resp01_r(
        &self,
    ) -> &'static crate::common::Reg<core::Resp01R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Resp01R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Response Register 2/3"]
    #[inline(always)]
    pub const fn resp23_r(
        &self,
    ) -> &'static crate::common::Reg<core::Resp23R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Resp23R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Response Register 4/5"]
    #[inline(always)]
    pub const fn resp45_r(
        &self,
    ) -> &'static crate::common::Reg<core::Resp45R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Resp45R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Response Register 6/7"]
    #[inline(always)]
    pub const fn resp67_r(
        &self,
    ) -> &'static crate::common::Reg<core::Resp67R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Resp67R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Buffer Data Port Register"]
    #[inline(always)]
    pub const fn buf_data_r(
        &self,
    ) -> &'static crate::common::Reg<core::BufDataR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BufDataR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Present State Register"]
    #[inline(always)]
    pub const fn pstate_reg(
        &self,
    ) -> &'static crate::common::Reg<core::PstateReg_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::PstateReg_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Host Control 1 Register"]
    #[inline(always)]
    pub const fn host_ctrl1_r(
        &self,
    ) -> &'static crate::common::Reg<core::HostCtrl1R_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::HostCtrl1R_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Power Control Register"]
    #[inline(always)]
    pub const fn pwr_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::PwrCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::PwrCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(41usize),
            )
        }
    }

    #[doc = "Block Gap Control Register"]
    #[inline(always)]
    pub const fn bgap_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::BgapCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BgapCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(42usize),
            )
        }
    }

    #[doc = "Wakeup Control Register"]
    #[inline(always)]
    pub const fn wup_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::WupCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::WupCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(43usize),
            )
        }
    }

    #[doc = "Clock Control Register"]
    #[inline(always)]
    pub const fn clk_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::ClkCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ClkCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }

    #[doc = "Timeout Control Register"]
    #[inline(always)]
    pub const fn tout_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::ToutCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ToutCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(46usize),
            )
        }
    }

    #[doc = "Software Reset Register"]
    #[inline(always)]
    pub const fn sw_rst_r(
        &self,
    ) -> &'static crate::common::Reg<core::SwRstR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SwRstR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(47usize),
            )
        }
    }

    #[doc = "Normal Interrupt Status Register"]
    #[inline(always)]
    pub const fn normal_int_stat_r(
        &self,
    ) -> &'static crate::common::Reg<core::NormalIntStatR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::NormalIntStatR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Error Interrupt Status Register"]
    #[inline(always)]
    pub const fn error_int_stat_r(
        &self,
    ) -> &'static crate::common::Reg<core::ErrorIntStatR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ErrorIntStatR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(50usize),
            )
        }
    }

    #[doc = "Normal Interrupt Status Enable Register"]
    #[inline(always)]
    pub const fn normal_int_stat_en_r(
        &self,
    ) -> &'static crate::common::Reg<core::NormalIntStatEnR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::NormalIntStatEnR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Error Interrupt Status Enable Register"]
    #[inline(always)]
    pub const fn error_int_stat_en_r(
        &self,
    ) -> &'static crate::common::Reg<core::ErrorIntStatEnR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ErrorIntStatEnR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(54usize),
            )
        }
    }

    #[doc = "Normal Interrupt Signal Enable Register"]
    #[inline(always)]
    pub const fn normal_int_signal_en_r(
        &self,
    ) -> &'static crate::common::Reg<core::NormalIntSignalEnR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::NormalIntSignalEnR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Error Interrupt Signal Enable Register"]
    #[inline(always)]
    pub const fn error_int_signal_en_r(
        &self,
    ) -> &'static crate::common::Reg<core::ErrorIntSignalEnR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ErrorIntSignalEnR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(58usize),
            )
        }
    }

    #[doc = "Auto CMD Status Register"]
    #[inline(always)]
    pub const fn auto_cmd_stat_r(
        &self,
    ) -> &'static crate::common::Reg<core::AutoCmdStatR_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::AutoCmdStatR_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "Host Control 2 Register"]
    #[inline(always)]
    pub const fn host_ctrl2_r(
        &self,
    ) -> &'static crate::common::Reg<core::HostCtrl2R_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::HostCtrl2R_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(62usize),
            )
        }
    }

    #[doc = "Capabilities 1 Register - 0 to 31"]
    #[inline(always)]
    pub const fn capabilities1_r(
        &self,
    ) -> &'static crate::common::Reg<core::Capabilities1R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Capabilities1R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Capabilities Register - 32 to 63"]
    #[inline(always)]
    pub const fn capabilities2_r(
        &self,
    ) -> &'static crate::common::Reg<core::Capabilities2R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Capabilities2R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Current Capabilities Register - 0 to 31"]
    #[inline(always)]
    pub const fn curr_capabilities1_r(
        &self,
    ) -> &'static crate::common::Reg<core::CurrCapabilities1R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::CurrCapabilities1R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "Maximum Current Capabilities Register - 32 to 63"]
    #[inline(always)]
    pub const fn curr_capabilities2_r(
        &self,
    ) -> &'static crate::common::Reg<core::CurrCapabilities2R_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::CurrCapabilities2R_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "Force Event Register for Auto CMD Error Status register"]
    #[inline(always)]
    pub const fn force_auto_cmd_stat_r(
        &self,
    ) -> &'static crate::common::Reg<core::ForceAutoCmdStatR_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::ForceAutoCmdStatR_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Force Event Register for Error Interrupt Status"]
    #[inline(always)]
    pub const fn force_error_int_stat_r(
        &self,
    ) -> &'static crate::common::Reg<core::ForceErrorIntStatR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::ForceErrorIntStatR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(82usize),
            )
        }
    }

    #[doc = "ADMA Error Status Register"]
    #[inline(always)]
    pub const fn adma_err_stat_r(
        &self,
    ) -> &'static crate::common::Reg<core::AdmaErrStatR_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::AdmaErrStatR_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "ADMA System Address Register - Low"]
    #[inline(always)]
    pub const fn adma_sa_low_r(
        &self,
    ) -> &'static crate::common::Reg<core::AdmaSaLowR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::AdmaSaLowR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "ADMA3 Integrated Descriptor Address Register - Low"]
    #[inline(always)]
    pub const fn adma_id_low_r(
        &self,
    ) -> &'static crate::common::Reg<core::AdmaIdLowR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::AdmaIdLowR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(120usize),
            )
        }
    }

    #[doc = "Host Controller Version"]
    #[inline(always)]
    pub const fn host_cntrl_vers_r(
        &self,
    ) -> &'static crate::common::Reg<core::HostCntrlVersR_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::HostCntrlVersR_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(254usize),
            )
        }
    }

    #[doc = "Command Queuing Version register"]
    #[inline(always)]
    pub const fn cqver(&self) -> &'static crate::common::Reg<core::Cqver_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqver_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(384usize),
            )
        }
    }

    #[doc = "Command Queuing Capabilities register"]
    #[inline(always)]
    pub const fn cqcap(&self) -> &'static crate::common::Reg<core::Cqcap_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqcap_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(388usize),
            )
        }
    }

    #[doc = "Command Queuing Configuration register"]
    #[inline(always)]
    pub const fn cqcfg(&self) -> &'static crate::common::Reg<core::Cqcfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqcfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(392usize),
            )
        }
    }

    #[doc = "Command Queuing Control register"]
    #[inline(always)]
    pub const fn cqctl(&self) -> &'static crate::common::Reg<core::Cqctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(396usize),
            )
        }
    }

    #[doc = "Command Queuing Interrupt Status register"]
    #[inline(always)]
    pub const fn cqis(&self) -> &'static crate::common::Reg<core::Cqis_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqis_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(400usize),
            )
        }
    }

    #[doc = "Command Queuing Interrupt Status Enable register"]
    #[inline(always)]
    pub const fn cqise(&self) -> &'static crate::common::Reg<core::Cqise_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqise_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(404usize),
            )
        }
    }

    #[doc = "Command Queuing Interrupt signal enable register"]
    #[inline(always)]
    pub const fn cqisge(
        &self,
    ) -> &'static crate::common::Reg<core::Cqisge_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqisge_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(408usize),
            )
        }
    }

    #[doc = "Command Queuing Interrupt Coalescing register"]
    #[inline(always)]
    pub const fn cqic(&self) -> &'static crate::common::Reg<core::Cqic_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqic_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(412usize),
            )
        }
    }

    #[doc = "Command Queuing Task Descriptor List Base Address register"]
    #[inline(always)]
    pub const fn cqtdlba(
        &self,
    ) -> &'static crate::common::Reg<core::Cqtdlba_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqtdlba_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(416usize),
            )
        }
    }

    #[doc = "Command Queuing DoorBell register"]
    #[inline(always)]
    pub const fn cqtdbr(
        &self,
    ) -> &'static crate::common::Reg<core::Cqtdbr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqtdbr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(424usize),
            )
        }
    }

    #[doc = "Command Queuing TaskClear Notification register"]
    #[inline(always)]
    pub const fn cqtcn(&self) -> &'static crate::common::Reg<core::Cqtcn_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqtcn_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(428usize),
            )
        }
    }

    #[doc = "Device queue status register"]
    #[inline(always)]
    pub const fn cqdqs(&self) -> &'static crate::common::Reg<core::Cqdqs_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqdqs_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(432usize),
            )
        }
    }

    #[doc = "Device pending tasks register"]
    #[inline(always)]
    pub const fn cqdpt(&self) -> &'static crate::common::Reg<core::Cqdpt_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqdpt_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(436usize),
            )
        }
    }

    #[doc = "Command Queuing DoorBell register"]
    #[inline(always)]
    pub const fn cqtclr(
        &self,
    ) -> &'static crate::common::Reg<core::Cqtclr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqtclr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(440usize),
            )
        }
    }

    #[doc = "CQ Send Status Configuration 1 register"]
    #[inline(always)]
    pub const fn cqssc1(
        &self,
    ) -> &'static crate::common::Reg<core::Cqssc1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqssc1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(448usize),
            )
        }
    }

    #[doc = "CQ Send Status Configuration 2 register"]
    #[inline(always)]
    pub const fn cqssc2(
        &self,
    ) -> &'static crate::common::Reg<core::Cqssc2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqssc2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(452usize),
            )
        }
    }

    #[doc = "Command response for direct command register"]
    #[inline(always)]
    pub const fn cqcrdct(
        &self,
    ) -> &'static crate::common::Reg<core::Cqcrdct_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqcrdct_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(456usize),
            )
        }
    }

    #[doc = "Command response mode error mask register"]
    #[inline(always)]
    pub const fn cqrmem(
        &self,
    ) -> &'static crate::common::Reg<core::Cqrmem_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Cqrmem_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(464usize),
            )
        }
    }

    #[doc = "CQ Task Error Information register"]
    #[inline(always)]
    pub const fn cqterri(
        &self,
    ) -> &'static crate::common::Reg<core::Cqterri_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqterri_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(468usize),
            )
        }
    }

    #[doc = "CQ Command response index"]
    #[inline(always)]
    pub const fn cqcri(&self) -> &'static crate::common::Reg<core::Cqcri_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqcri_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(472usize),
            )
        }
    }

    #[doc = "CQ Command response argument register"]
    #[inline(always)]
    pub const fn cqcra(&self) -> &'static crate::common::Reg<core::Cqcra_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Cqcra_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(476usize),
            )
        }
    }

    #[doc = "MSHC version"]
    #[inline(always)]
    pub const fn mshc_ver_id_r(
        &self,
    ) -> &'static crate::common::Reg<core::MshcVerIdR_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::MshcVerIdR_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1280usize),
            )
        }
    }

    #[doc = "MSHC version type"]
    #[inline(always)]
    pub const fn mshc_ver_type_r(
        &self,
    ) -> &'static crate::common::Reg<core::MshcVerTypeR_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::MshcVerTypeR_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1284usize),
            )
        }
    }

    #[doc = "MSHC Control register"]
    #[inline(always)]
    pub const fn mshc_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::MshcCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::MshcCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1288usize),
            )
        }
    }

    #[doc = "MBIU Control register"]
    #[inline(always)]
    pub const fn mbiu_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::MbiuCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::MbiuCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1296usize),
            )
        }
    }

    #[doc = "eMMC Control register"]
    #[inline(always)]
    pub const fn emmc_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::EmmcCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::EmmcCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1324usize),
            )
        }
    }

    #[doc = "eMMC Boot Control register"]
    #[inline(always)]
    pub const fn boot_ctrl_r(
        &self,
    ) -> &'static crate::common::Reg<core::BootCtrlR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::BootCtrlR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1326usize),
            )
        }
    }

    #[doc = "General Purpose Input register"]
    #[inline(always)]
    pub const fn gp_in_r(&self) -> &'static crate::common::Reg<core::GpInR_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::GpInR_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1328usize),
            )
        }
    }

    #[doc = "General Purpose Output register"]
    #[inline(always)]
    pub const fn gp_out_r(
        &self,
    ) -> &'static crate::common::Reg<core::GpOutR_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::GpOutR_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1332usize),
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
    pub struct SdmasaR_SPEC;
    impl crate::sealed::RegSpec for SdmasaR_SPEC {
        type DataType = u32;
    }

    #[doc = "SDMA System Address register"]
    pub type SdmasaR = crate::RegValueT<SdmasaR_SPEC>;

    impl SdmasaR {
        #[doc = "32-bit Block Count (SDMA System Address)\n- SDMA System Address (Host Version 4 Enable = 0): This\nregister contains the system memory address for an\nSDMA transfer in the 32-bit addressing mode. When the\nHost Controller stops an SDMA transfer, this register\npoints to the system address of the next contiguous data\nposition. It can be accessed only if no transaction is\nexecuting. Reading this register during data transfers may\nreturn an invalid value.\n- 32-bit Block Count (Host Version 4 Enable = 1): From the\nHost Controller Version 4.10 specification, this register is\nredefined as 32-bit Block Count. The Host Controller\ndecrements the block count of this register for every block\ntransfer and the data transfer stops when the count\nreaches zero. This register must be accessed when no\ntransaction is executing. Reading this register during data\ntransfers may return invalid value.\nFollowing are the values for BLOCKCNT_SDMASA:\n- 0xFFFF_FFFF - 4G - 1 Block\n- ......\n- 0x0000_0002 - 2 Blocks\n- 0x0000_0001 - 1 Block\n- 0x0000_0000 - Stop Count\nNote:\n- When Host Version 4 Enable = 0, SDMA uses this register as system address and hence Auto CMD23 cannot be used with SDMA since this register is assigned for Auto CMD23 as 32-bit Block Count register. \n-When Host Version 4 Enable = 1, SDMA uses ADMA system address register and this register is reassigned to 32-bit Block Count. This register must be programmed with a non-zero value for data transfer if the 32-bit Block count register is used instead of the 16-bit Block count register. SDMA may use Auto CMD23 if 32-bit Block Count register is used."]
        #[inline(always)]
        pub fn blockcnt_sdmasa(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SdmasaR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SdmasaR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SdmasaR {
        #[inline(always)]
        fn default() -> SdmasaR {
            <crate::RegValueT<SdmasaR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlocksizeR_SPEC;
    impl crate::sealed::RegSpec for BlocksizeR_SPEC {
        type DataType = u16;
    }

    #[doc = "Block Size register"]
    pub type BlocksizeR = crate::RegValueT<BlocksizeR_SPEC>;

    impl BlocksizeR {
        #[doc = "Transfer Block Size\nThese bits specify the block size of data transfers. In case of\nmemory, it is set to 512 bytes. It can be accessed only if no\ntransaction is executing. Read operations during transfers\nmay return an invalid value, and write operations are\nignored. Following are the values for XFER_BLOCK_SIZE:\n- 0x1: 1 byte\n- 0x2: 2 bytes\n- 0x3: 3 bytes\n- ......\n- 0x1FF: 511 byte\n- 0x200: 512 bytes\n- ......\n- 0x800: 2048 bytes\nNote: This register must be programmed with a non-zero\nvalue for data transfer."]
        #[inline(always)]
        pub fn xfer_block_size(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xfff,
            1,
            0,
            u16,
            u16,
            BlocksizeR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xfff,
                1,
                0,
                u16,
                u16,
                BlocksizeR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "SDMA Buffer Boundary\nThese bits specify the size of contiguous buffer in system\nmemory. The SDMA transfer waits at every boundary\nspecified by these fields and the Host Controller generates\nthe DMA interrupt to request the Host Driver to update the\nSDMA System Address register.\nValues:\n- 0x0 (BYTES_4K): 4K bytes SDMA Buffer Boundary\n- 0x1 (BYTES_8K): 8K bytes SDMA Buffer Boundary\n- 0x2 (BYTES_16K): 16K bytes SDMA Buffer Boundary\n- 0x3 (BYTES_32K): 32K bytes SDMA Buffer Boundary\n- 0x4 (BYTES_64K): 64K bytes SDMA Buffer Boundary\n- 0x5 (BYTES_128K): 128K bytes SDMA Buffer Boundary\n- 0x6 (BYTES_256K): 256K bytes SDMA Buffer Boundary\n- 0x7 (BYTES_512K): 512K bytes SDMA Buffer Boundary"]
        #[inline(always)]
        pub fn sdma_buf_bdary(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, BlocksizeR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,BlocksizeR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for BlocksizeR {
        #[inline(always)]
        fn default() -> BlocksizeR {
            <crate::RegValueT<BlocksizeR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlockcountR_SPEC;
    impl crate::sealed::RegSpec for BlockcountR_SPEC {
        type DataType = u16;
    }

    #[doc = "16-bit Block Count register"]
    pub type BlockcountR = crate::RegValueT<BlockcountR_SPEC>;

    impl BlockcountR {
        #[doc = "16-bit Block Count\n- If the Host Version 4 Enable bit is set 0 or the 16-bit Block\nCount register is set to non-zero, the 16-bit Block Count\nregister is selected.\n- If the Host Version 4 Enable bit is set 1 and the 16-bit\nBlock Count register is set to zero, the 32-bit Block Count\nregister is selected.\nFollowing are the values for BLOCK_CNT:\n- 0x0: Stop Count\n- 0x1: 1 Block\n- 0x2: 2 Blocks\n- ... - ...\n- 0xFFFF: 65535 Blocks\nNote: For Host Version 4 Enable = 0, this register must be\nset to 0000h before programming the 32-bit block count\nregister when Auto CMD23 is enabled for non-DMA and\nADMA modes."]
        #[inline(always)]
        pub fn block_cnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            BlockcountR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                BlockcountR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for BlockcountR {
        #[inline(always)]
        fn default() -> BlockcountR {
            <crate::RegValueT<BlockcountR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ArgumentR_SPEC;
    impl crate::sealed::RegSpec for ArgumentR_SPEC {
        type DataType = u32;
    }

    #[doc = "Argument register"]
    pub type ArgumentR = crate::RegValueT<ArgumentR_SPEC>;

    impl ArgumentR {
        #[doc = "Command Argument\nThese bits specify the SD/eMMC command argument that is\nspecified in bits 39-8 of the Command format."]
        #[inline(always)]
        pub fn argument(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ArgumentR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                ArgumentR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ArgumentR {
        #[inline(always)]
        fn default() -> ArgumentR {
            <crate::RegValueT<ArgumentR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct XferModeR_SPEC;
    impl crate::sealed::RegSpec for XferModeR_SPEC {
        type DataType = u16;
    }

    #[doc = "Transfer Mode register"]
    pub type XferModeR = crate::RegValueT<XferModeR_SPEC>;

    impl XferModeR {
        #[doc = "DMA Enable\nThis bit enables the DMA functionality. If this bit is set to 1, a\nDMA operation begins when the Host Driver writes to the\nCommand register. You can select one of the DMA modes by\nusing DMA Select in the Host Control 1 register.\nValues:\n- 0x1 (ENABLED): DMA Data transfer\n- 0x0 (DISABLED): No data transfer or Non-DMA data\ntransfer"]
        #[inline(always)]
        pub fn dma_enable(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Block Count Enable\nThis bit is used to enable the Block Count register, which is\nrelevant for multiple block transfers. If this bit is set to 0, the\nBlock Count register is disabled, which is useful in executing\nan infinite transfer. The Host Driver must set this bit to 0\nwhen ADMA is used.  When 16-bit Block Count register is used, the Host Driver can set this bit to 0 in ADMA2 mode to enable larger data transfer than the maximum of 65535 block counts supported by the 16-bit Block Count register."]
        #[inline(always)]
        pub fn block_count_enable(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Auto Command Enable\nThis field determines use of Auto Command functions.\nNote: In SDIO, this field must be set as 00b (Auto Command\nDisabled).\nValues:\n- 0x0 (AUTO_CMD_DISABLED): Auto Command Disabled\n- 0x1 (AUTO_CMD12_ENABLED): Auto CMD12 Enable\n- 0x2 (AUTO_CMD23_ENABLED): Auto CMD23 Enable\n- 0x3 (AUTO_CMD_AUTO_SEL): Auto CMD Auto Select"]
        #[inline(always)]
        pub fn auto_cmd_enable(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, XferModeR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data Transfer Direction Select\nThis bit defines the direction of DAT line data transfers. This\nbit is set to 1 by the Host Driver to transfer data from the\nSD/eMMC card to the Host Controller and it is set to 0 for all\nother commands.\nValues:\n- 0x1 (READ): Read (Card to Host)\n- 0x0 (WRITE): Write (Host to Card)"]
        #[inline(always)]
        pub fn data_xfer_dir(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Multi/Single Block Select\nThis bit is set when issuing multiple-block transfer\ncommands using the DAT line. If this bit is set to 0, it is not\nnecessary to set the Block Count register."]
        #[inline(always)]
        pub fn multi_blk_sel(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Type R1/R5\nThis bit selects either R1 or R5 as a response type when the\nResponse Error Check is selected.\nError statuses checked in R1:\n- OUT_OF_RANGE\n- ADDRESS_ERROR\n- BLOCK_LEN_ERROR\n- WP_VIOLATION\n- CARD_IS_LOCKED\n- COM_CRC_ERROR\n- CARD_ECC_FAILED\n- CC_ERROR\n- ERROR\nResponse Flags checked in R5:\n- COM_CRC_ERROR\n- ERROR\n- FUNCTION_NUMBER\n- OUT_OF_RANGE\nValues:\n- 0x0 (RESP_R1): R1 (Memory)\n- 0x1 (RESP_R5): R5 (SDIO)"]
        #[inline(always)]
        pub fn resp_type(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Error Check Enable\nThe Host Controller supports response check function to\navoid overhead of response error check by Host driver.\nResponse types of only R1 and R5 can be checked by the\nController. If the Host Controller checks the response error,\nset this bit to 1 and set Response Interrupt Disable to 1. If an\nerror is detected, the Response Error interrupt is generated\nin the Error Interrupt Status register.\nNote:\n- Response error check must not be enabled for any\nresponse type other than R1 and R5.\nValues:\n- 0x0 (DISABLED): Response Error Check is disabled\n- 0x1 (ENABLED): Response Error Check is enabled"]
        #[inline(always)]
        pub fn resp_err_chk_enable(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Interrupt Disable\nThe Host Controller supports response check function to\navoid overhead of response error check by the Host driver.\nResponse types of only R1 and R5 can be checked by the\nController.\nIf Host Driver checks the response error, set this bit to 0 and\nwait for Command Complete Interrupt and then check the\nresponse register.\nIf the Host Controller checks the response error, set this bit\nto 1 and set the Response Error Check Enable bit to 1. The\nCommand Complete Interrupt is disabled by this bit\nregardless of the Command Complete Signal Enable.\nValues:\n- 0x0 (ENABLED): Response Interrupt is enabled\n- 0x1 (DISABLED): Response Interrupt is disabled"]
        #[inline(always)]
        pub fn resp_int_disable(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, XferModeR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,XferModeR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for XferModeR {
        #[inline(always)]
        fn default() -> XferModeR {
            <crate::RegValueT<XferModeR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CmdR_SPEC;
    impl crate::sealed::RegSpec for CmdR_SPEC {
        type DataType = u16;
    }

    #[doc = "Command register"]
    pub type CmdR = crate::RegValueT<CmdR_SPEC>;

    impl CmdR {
        #[doc = "Response Type Select\nThis bit indicates the type of response expected from the\ncard.\nValues:\n- 0x0 (NO_RESP): No Response\n- 0x1 (RESP_LEN_136): Response Length 136\n- 0x2 (RESP_LEN_48): Response Length 48\n- 0x3 (RESP_LEN_48B): Response Length 48; Check\nBusy after response"]
        #[inline(always)]
        pub fn resp_type_select(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CmdR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CmdR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sub Command Flag\nThis bit distinguishes between a main command and a sub\ncommand.\nValues:\n- 0x0 (MAIN): Main Command\n- 0x1 (SUB): Sub Command"]
        #[inline(always)]
        pub fn sub_cmd_flag(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, CmdR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, CmdR_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Command CRC Check Enable\nThis bit enables the Host Controller to check the CRC field in\nthe response. If an error is detected, it is reported as a\nCommand CRC error.\nNote:\n- CRC Check enable must be set to 0 for the command\nwith no response, R3 response, and R4 response.\nValues:\n- 0x0 (DISABLED): Disable\n- 0x1 (ENABLED): Enable"]
        #[inline(always)]
        pub fn cmd_crc_chk_enable(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, CmdR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, CmdR_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Command Index Check Enable\nThis bit enables the Host Controller to check the index field in\nthe response to verify if it has the same value as the\ncommand index. If the value is not the same, it is reported as\na Command Index error.\nNote:\n- Index Check enable must be set to 0 for the command\nwith no response, R2 response, R3 response and R4\nresponse.\nValues:\n- 0x0 (DISABLED): Disable\n- 0x1 (ENABLED): Enable"]
        #[inline(always)]
        pub fn cmd_idx_chk_enable(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, CmdR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, CmdR_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Data Present Select\nThis bit is set to 1 to indicate that data is present and that the\ndata is transferred using the DAT line. This bit is set to 0 in\nthe following instances:\n- Command using the CMD line\n- Command with no data transfer but using busy signal on\nthe DAT\\[0\\] line\n- Resume Command\nValues:\n- 0x0 (NO_DATA): No Data Present\n- 0x1 (DATA): Data Present"]
        #[inline(always)]
        pub fn data_present_sel(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, CmdR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, CmdR_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Command Type\nThese bits indicate the command type.\nNote: While issuing Abort CMD using CMD12/CMD52 or\nreset CMD using CMD0/CMD52, CMD_TYPE field shall be\nset to 0x3.\nValues:\n- 0x3 (ABORT_CMD): Abort\n- 0x2 (RESUME_CMD): Resume\n- 0x1 (SUSPEND_CMD): Suspend\n- 0x0 (NORMAL_CMD): Normal"]
        #[inline(always)]
        pub fn cmd_type(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, CmdR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,CmdR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Index\nThese bits are set to the command number that is specified\nin bits 45-40 of the Command Format."]
        #[inline(always)]
        pub fn cmd_index(
            self,
        ) -> crate::common::RegisterField<8, 0x3f, 1, 0, u8, u8, CmdR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3f,1,0,u8,u8,CmdR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CmdR {
        #[inline(always)]
        fn default() -> CmdR {
            <crate::RegValueT<CmdR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Resp01R_SPEC;
    impl crate::sealed::RegSpec for Resp01R_SPEC {
        type DataType = u32;
    }

    #[doc = "Response Register 0/1"]
    pub type Resp01R = crate::RegValueT<Resp01R_SPEC>;

    impl Resp01R {
        #[doc = "Command Response\nThese bits reflect 39-8 bits of SD/eMMC Response Field.\nNote: For Auto CMD, the 32-bit response (bits 39-8 of the\nResponse Field) is updated in the RESP67_R register."]
        #[inline(always)]
        pub fn resp01(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Resp01R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Resp01R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Resp01R {
        #[inline(always)]
        fn default() -> Resp01R {
            <crate::RegValueT<Resp01R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Resp23R_SPEC;
    impl crate::sealed::RegSpec for Resp23R_SPEC {
        type DataType = u32;
    }

    #[doc = "Response Register 2/3"]
    pub type Resp23R = crate::RegValueT<Resp23R_SPEC>;

    impl Resp23R {
        #[doc = "Command Response\nThese bits reflect 71-40 bits of the SD/eMMC Response"]
        #[inline(always)]
        pub fn resp23(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Resp23R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Resp23R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Resp23R {
        #[inline(always)]
        fn default() -> Resp23R {
            <crate::RegValueT<Resp23R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Resp45R_SPEC;
    impl crate::sealed::RegSpec for Resp45R_SPEC {
        type DataType = u32;
    }

    #[doc = "Response Register 4/5"]
    pub type Resp45R = crate::RegValueT<Resp45R_SPEC>;

    impl Resp45R {
        #[doc = "Command Response\nThese bits reflect 103-72 bits of the Response Field."]
        #[inline(always)]
        pub fn resp45(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Resp45R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Resp45R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Resp45R {
        #[inline(always)]
        fn default() -> Resp45R {
            <crate::RegValueT<Resp45R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Resp67R_SPEC;
    impl crate::sealed::RegSpec for Resp67R_SPEC {
        type DataType = u32;
    }

    #[doc = "Response Register 6/7"]
    pub type Resp67R = crate::RegValueT<Resp67R_SPEC>;

    impl Resp67R {
        #[doc = "Command Response\nThese bits reflect bits 135-104 of SD/EMMC Response\nField.\nNote: For Auto CMD, this register also reflects the 32-bit\nresponse (bits 39-8 of the Response Field)."]
        #[inline(always)]
        pub fn resp67(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Resp67R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Resp67R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Resp67R {
        #[inline(always)]
        fn default() -> Resp67R {
            <crate::RegValueT<Resp67R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BufDataR_SPEC;
    impl crate::sealed::RegSpec for BufDataR_SPEC {
        type DataType = u32;
    }

    #[doc = "Buffer Data Port Register"]
    pub type BufDataR = crate::RegValueT<BufDataR_SPEC>;

    impl BufDataR {
        #[doc = "Buffer Data\nThese bits enable access to the Host Controller packet\nbuffer."]
        #[inline(always)]
        pub fn buf_data(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BufDataR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                BufDataR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for BufDataR {
        #[inline(always)]
        fn default() -> BufDataR {
            <crate::RegValueT<BufDataR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PstateReg_SPEC;
    impl crate::sealed::RegSpec for PstateReg_SPEC {
        type DataType = u32;
    }

    #[doc = "Present State Register"]
    pub type PstateReg = crate::RegValueT<PstateReg_SPEC>;

    impl PstateReg {
        #[doc = "Command Inhibit (CMD)\nThis bit indicates the following :\n- SD/eMMC mode: If this bit is set to 0, it indicates that the\nCMD line is not in use and the Host controller can issue\nan SD/eMMC command using the CMD line. This bit is\nset when the command register is written. This bit is\ncleared when the command response is received. This bit\nis not cleared by the response of auto CMD12/23 but\ncleared by the response of read/write command.\nValues:\n- 0x0 (READY): Host Controller is ready to issue a\ncommand\n- 0x1 (NOT_READY): Host Controller is not ready to issue\na command"]
        #[inline(always)]
        pub fn cmd_inhibit(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command Inhibit (DAT)\nThis bit is applicable for SD/eMMC mode and is generated if\neither DAT line active or Read transfer active is set to 1. If\nthis bit is set to 0, it indicates that the Host Controller can\nissue subsequent SD/eMMC commands.\nValues:\n- 0x0 (READY): Can issue command which used DAT line\n- 0x1 (NOT_READY): Cannot issue command which used\nDAT line"]
        #[inline(always)]
        pub fn cmd_inhibit_dat(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "DAT Line Active (SD/eMMC Mode only)\nThis bit indicates whether one of the DAT lines on the\nSD/eMMC bus is in use.\nIn the case of read transactions, this bit indicates whether a\nread transfer is executing on the SD/eMMC bus.\nIn the case of write transactions, this bit indicates whether a\nwrite transfer is executing on the SD/eMMC bus.\nFor a command with busy, this status indicates whether the\ncommand executing busy is executing on an SD or eMMC\nbus.\nValues:\n- 0x0 (INACTIVE): DAT Line Inactive\n- 0x1 (ACTIVE): DAT Line Active"]
        #[inline(always)]
        pub fn dat_line_active(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "DAT\\[7:4\\] Line Signal Level\nThis bit is used to check the DAT line level to recover from\nerrors and for debugging. These bits reflect the value of the\nsd_dat_in (upper nibble) signal."]
        #[inline(always)]
        pub fn dat_7_4(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, PstateReg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Write Transfer Active\nThis status indicates whether a write transfer is active for\nSD/eMMC mode.\nValues:\n- 0x0 (INACTIVE): No valid data\n- 0x1 (ACTIVE): Transferring data"]
        #[inline(always)]
        pub fn wr_xfer_active(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Read Transfer Active\nThis bit indicates whether a read transfer is active for\nSD/eMMC mode.\nValues:\n- 0x0 (INACTIVE): No valid data\n- 0x1 (ACTIVE): Transferring data"]
        #[inline(always)]
        pub fn rd_xfer_active(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Buffer Write Enable\nThis bit is used for non-DMA transfers. This bit is set if space\nis available for writing data.\nValues:\n- 0x0 (DISABLED): Write disable\n- 0x1 (ENABLED): Write enable"]
        #[inline(always)]
        pub fn buf_wr_enable(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Buffer Read Enable\nThis bit is used for non-DMA transfers. This bit is set if valid\ndata exists in the Host buffer.\nValues:\n- 0x0 (DISABLED): Read disable\n- 0x1 (ENABLED): Read enable"]
        #[inline(always)]
        pub fn buf_rd_enable(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<11,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Card Inserted\nThis bit indicates whether a card has been inserted. The\nHost Controller debounces this signal so that Host Driver\nneed not wait for it to stabilize.\nValues:\n- 0x0 (FALSE): Reset, Debouncing, or No card\n- 0x1 (TRUE): Card Inserted"]
        #[inline(always)]
        pub fn card_inserted(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Card Stable\nThis bit indicates the stability of the Card Detect Pin Level. A\ncard is not detected if this bit is set to 1 and the value of the\nCARD_INSERTED bit is 0.\nValues:\n- 0x0 (FALSE): Reset or Debouncing\n- 0x1 (TRUE): No Card or Inserted"]
        #[inline(always)]
        pub fn card_stable(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Card Detect Pin Level\nThis bit reflects the inverse synchronized value of the\ncard_detect_n signal.\nValues:\n- 0x0 (FALSE): No card present\n- 0x1 (TRUE): Card Present"]
        #[inline(always)]
        pub fn card_detect_pin_level(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Write Protect Switch Pin Level\nThis bit is supported only for memory and combo cards. This\nbit reflects the synchronized value of the card_write_prot\nsignal.\nValues:\n- 0x0 (FALSE): Write protected\n- 0x1 (TRUE): Write enabled"]
        #[inline(always)]
        pub fn wr_protect_sw_lvl(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<19,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "DAT\\[3:0\\] Line Signal Level\nThis bit is used to check the DAT line level to recover from\nerrors and for debugging. These bits reflect the value of the\nsd_dat_in (lower nibble) signal."]
        #[inline(always)]
        pub fn dat_3_0(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, PstateReg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command-Line Signal Level\nThis bit is used to check the CMD line level to recover from\nerrors and for debugging. These bits reflect the value of the\nsd_cmd_in signal."]
        #[inline(always)]
        pub fn cmd_line_lvl(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Host Regulator Voltage Stable\nThis bit is used to check whether the host regulator voltage is\nstable for switching the voltage of UHS-I mode. This bit\nreflects the synchronized value of the host_reg_vol_stable\nsignal.\nValues:\n- 0x0 (FALSE): Host Regulator Voltage is not stable\n- 0x1 (TRUE): Host Regulator Voltage is stable"]
        #[inline(always)]
        pub fn host_reg_vol(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<25,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command Not Issued by Error\nThis bit is set if a command cannot be issued after setting\nthe command register due to an error except the Auto\nCMD12 error.\nValues:\n- 0x0 (FALSE): No error for issuing a command\n- 0x1 (TRUE): Command cannot be issued"]
        #[inline(always)]
        pub fn cmd_issu_err(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<27,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Sub Command Status\nThis bit is used to distinguish between a main command and\na sub command status.\nValues:\n- 0x0 (FALSE): Main Command Status\n- 0x1 (TRUE): Sub Command Status"]
        #[inline(always)]
        pub fn sub_cmd_stat(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, PstateReg_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<28,1,0,PstateReg_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PstateReg {
        #[inline(always)]
        fn default() -> PstateReg {
            <crate::RegValueT<PstateReg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HostCtrl1R_SPEC;
    impl crate::sealed::RegSpec for HostCtrl1R_SPEC {
        type DataType = u8;
    }

    #[doc = "Host Control 1 Register"]
    pub type HostCtrl1R = crate::RegValueT<HostCtrl1R_SPEC>;

    impl HostCtrl1R {
        #[doc = "LED Control\nThis bit is used to caution the user not to remove the card\nwhile the SD card is being accessed. The value is reflected\non the led_ctrl ouput.\nValues:\n- 0x0 (OFF): LED off\n- 0x1 (ON): LED on"]
        #[inline(always)]
        pub fn led_ctrl(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, HostCtrl1R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data Transfer Width\nFor SD/eMMC mode,this bit selects the data transfer width of\nthe Host Controller. The Host Driver sets it to match the data\nwidth of the SD/eMMC card.\nValues:\n- 0x1 (FOUR_BIT): 4-bit mode\n- 0x0 (ONE_BIT): 1-bit mode"]
        #[inline(always)]
        pub fn dat_xfer_width(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, HostCtrl1R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "High Speed Enable (SD/eMMC Mode only)\nBefore setting this bit, the Host Driver checks the High Speed\nSupport in the Capabilities register.\nNote: SDHC always outputs the sd_cmd_out and\nsd_dat_out lines at the rising edge of card clock\nirrespective of this bit.\nValues:\n- 0x1 (HIGH_SPEED): High Speed mode\n- 0x0 (NORMAL_SPEED): Normal Speed mode"]
        #[inline(always)]
        pub fn high_speed_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, HostCtrl1R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dma_sel(
            self,
        ) -> crate::common::RegisterField<3, 0x3, 1, 0, u8, u8, HostCtrl1R_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x3,1,0,u8,u8,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Extended Data Transfer Width\nThis bit controls 8-bit bus width mode of embedded device.\nValues:\n- 0x1 (EIGHT_BIT): 8-bit Bus Width\n- 0x0 (DEFAULT): Bus Width is selected by the Data\nTransfer Width"]
        #[inline(always)]
        pub fn ext_dat_xfer(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, HostCtrl1R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Detect Test Level\nThis bit is enabled while the Card Detect Signal Selection is\nset to 1 and it indicates whether a card inserted or not.\nValues:\n- 0x1 (CARD_INSERTED): Card Inserted\n- 0x0 (No_CARD): No Card"]
        #[inline(always)]
        pub fn card_detect_test_lvl(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, HostCtrl1R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Detect Signal Selection\nThis bit selects a source for card detection. When the source\nfor the card detection is switched, the interrupt must be\ndisabled during the switching period.\nValues:\n- 0x1 (CARD_DT_TEST_LEVEL): Card Detect Test Level\nis selected (for test purpose)\n- 0x0 (card_detect_n): card_detect_n signal is\nselected (for normal use)"]
        #[inline(always)]
        pub fn card_detect_sig_sel(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, HostCtrl1R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,HostCtrl1R_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HostCtrl1R {
        #[inline(always)]
        fn default() -> HostCtrl1R {
            <crate::RegValueT<HostCtrl1R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PwrCtrlR_SPEC;
    impl crate::sealed::RegSpec for PwrCtrlR_SPEC {
        type DataType = u8;
    }

    #[doc = "Power Control Register"]
    pub type PwrCtrlR = crate::RegValueT<PwrCtrlR_SPEC>;

    impl PwrCtrlR {
        #[doc = "SD Bus Power for VDD1\nThis bit enables VDD1 power of the card. This setting is\navailable on the card_if_pwr_en output so that it\ncan be used to control the VDD1 power supply of the card.\nBefore setting this bit, the SD Host Driver sets the SD Bus\nVoltage Select bit. If the Host Controller detects a No Card\nstate, this bit is cleared.\nIn SD mode, if this bit is cleared, the Host Controller stops\nthe SD Clock by clearing the SD_CLK_IN bit in the\nCLK_CTRL_R register.\nValues:\n- 0x0 (OFF): Power off\n- 0x1 (ON): Power on"]
        #[inline(always)]
        pub fn sd_bus_pwr_vdd1(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, PwrCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,PwrCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits are NON-operational (they can be written and read but they have no effect).  In a generic HCI host these would select the card supply voltage.  But, for the applications targeted for this block it is assumed that the card supply voltage is always fixed at the board level.  If for some reason there is a variable power supply then that can be managed through normal GPIO programming separately."]
        #[inline(always)]
        pub fn sd_bus_vol_vdd1(
            self,
        ) -> crate::common::RegisterField<1, 0x7, 1, 0, u8, u8, PwrCtrlR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<1,0x7,1,0,u8,u8,PwrCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PwrCtrlR {
        #[inline(always)]
        fn default() -> PwrCtrlR {
            <crate::RegValueT<PwrCtrlR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BgapCtrlR_SPEC;
    impl crate::sealed::RegSpec for BgapCtrlR_SPEC {
        type DataType = u8;
    }

    #[doc = "Block Gap Control Register"]
    pub type BgapCtrlR = crate::RegValueT<BgapCtrlR_SPEC>;

    impl BgapCtrlR {
        #[doc = "Stop At Block Gap Request\nThis bit is used to stop executing read and write transactions\nat the next block gap for non-DMA, SDMA, and ADMA\ntransfers.\nValues:\n- 0x0 (XFER): Transfer\n- 0x1 (STOP): Stop"]
        #[inline(always)]
        pub fn stop_bg_req(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, BgapCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,BgapCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Continue Request\nThis bit is used to restart the transaction, which was stopped\nusing the Stop At Block Gap Request. The Host Controller\nautomatically clears this bit when the transaction restarts. If\nstop at block gap request is set to 1, any write to this bit is\nignored.\nValues:\n- 0x0 (NO_AFFECT): No Affect\n- 0x1 (RESTART): Restart"]
        #[inline(always)]
        pub fn continue_req(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, BgapCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,BgapCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn rd_wait_ctrl(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, BgapCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,BgapCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Interrupt At Block Gap\nThis bit is valid only in the 4-bit mode of an SDIO card and is\nused to select a sample point in the interrupt cycle. Setting to\n1 enables interrupt detection at the block gap for a multiple\nblock transfer.\nValues:\n- 0x0 (DISABLE): Disabled\n- 0x1 (ENABLE): Enabled"]
        #[inline(always)]
        pub fn int_at_bgap(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, BgapCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,BgapCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for BgapCtrlR {
        #[inline(always)]
        fn default() -> BgapCtrlR {
            <crate::RegValueT<BgapCtrlR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct WupCtrlR_SPEC;
    impl crate::sealed::RegSpec for WupCtrlR_SPEC {
        type DataType = u8;
    }

    #[doc = "Wakeup Control Register"]
    pub type WupCtrlR = crate::RegValueT<WupCtrlR_SPEC>;

    impl WupCtrlR {
        #[doc = "Wakeup Event Enable on SDIO Card Interrupt (through DAT\\[1\\]).\nThis bit enables wakeup event through an SDIO Card Interrupt\nassertion in the Normal Interrupt Status register. This bit can\nbe set to 1 if FN_WUS (Wake Up Support) in CIS is set to 1.\nValues:\n- 0x0 (DISABLED): Disable\n- 0x1 (ENABLED): Enable"]
        #[inline(always)]
        pub fn wup_card_int(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, WupCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,WupCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Wakeup Event Enable on SD Card Insertion\nThis bit enables wakeup event through Card Insertion\nassertion in the Normal Interrupt Status register. FN_WUS\n(Wake Up Support) in CIS does not affect this bit.\nValues:\n- 0x0 (DISABLED): Disable\n- 0x1 (ENABLED): Enable"]
        #[inline(always)]
        pub fn wup_card_insert(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, WupCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,WupCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Wakeup Event Enable on SD Card Removal\nThis bit enables wakeup event through Card Removal\nassertion in the Normal Interrupt Status register. For the\nSDIO card, Wake Up Support (FN_WUS) in the Card\nInformation Structure (CIS) register does not affect this bit.\nValues:\n- 0x0 (DISABLED): Disable\n- 0x1 (ENABLED): Enable"]
        #[inline(always)]
        pub fn wup_card_removal(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, WupCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,WupCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for WupCtrlR {
        #[inline(always)]
        fn default() -> WupCtrlR {
            <crate::RegValueT<WupCtrlR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ClkCtrlR_SPEC;
    impl crate::sealed::RegSpec for ClkCtrlR_SPEC {
        type DataType = u16;
    }

    #[doc = "Clock Control Register"]
    pub type ClkCtrlR = crate::RegValueT<ClkCtrlR_SPEC>;

    impl ClkCtrlR {
        #[doc = "Internal Clock Enable\nThis bit is set to 0 when the Host Driver is not using the Host\nController or the Host Controller awaits a wakeup interrupt.\nThe Host Controller must stop its internal clock to enter a\nvery low power state. Certain registers are not accessible when this bit is off.  So, to be safe turn it on for any register access.\nValues:\n- 0x0 (FALSE): Stop\n- 0x1 (TRUE): Oscillate"]
        #[inline(always)]
        pub fn internal_clk_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ClkCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,ClkCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Internal Clock Stable\nThis bit enables the Host Driver to check the clock stability\ntwice after the Internal Clock Enable bit is set and after the\nPLL Enable bit is set. This bit reflects the synchronized\nvalue of the Internal Clock Stable signal after the Internal Clock\nEnable bit is set to 1 and also reflects the synchronized\nvalue of the Card Clock Stable signal after the PLL Enable bit is\nset to 1.\nValues:\n- 0x0 (FALSE): Not Ready\n- 0x1 (TRUE): Ready"]
        #[inline(always)]
        pub fn internal_clk_stable(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ClkCtrlR_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,ClkCtrlR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "SD/eMMC Clock Enable\nThis bit stops the clk_card output when set to 0. The\nSDCLK Frequency Select bit can be changed when\nthis bit is set to 0.\nValues:\n- 0x0 (FALSE): Disable providing clk_card\n- 0x1 (TRUE): Enable providing clk_card"]
        #[inline(always)]
        pub fn sd_clk_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ClkCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,ClkCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PLL Enable\nThis bit is used to activate the PLL (applicable when Host\nVersion 4 Enable = 1).\nValues:\n- 0x0 (FALSE): PLL is in low power mode\n- 0x1 (TRUE): PLL is enabled"]
        #[inline(always)]
        pub fn pll_enable(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ClkCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,ClkCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Clock Generator Select\nThis bit is used to select the clock generator mode in\nSDCLK Frequency Select.\nValues:\n- 0x0 (FALSE): Divided Clock Mode\n- 0x1 (TRUE): Programmable Clock Mode"]
        #[inline(always)]
        pub fn clk_gen_select(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ClkCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,ClkCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "These bits specify the upper 2 bits of 10-bit SDCLK\nFrequency Select control."]
        #[inline(always)]
        pub fn upper_freq_sel(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, ClkCtrlR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,ClkCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SDCLK Frequency Select\nThese bits are used to select the frequency of the SDCLK\nsignal.\n10-bit Divided Clock Mode:\n- 0x3FF - 1/2046 Divided clock\n- ..........\n- N - 1/2N Divided Clock\n- ..........\n- 0x002 - 1/4 Divided Clock\n- 0x001 - 1/2 Divided Clock\n- 0x000 - Base clock (10MHz - 255 MHz)"]
        #[inline(always)]
        pub fn freq_sel(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, ClkCtrlR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,ClkCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ClkCtrlR {
        #[inline(always)]
        fn default() -> ClkCtrlR {
            <crate::RegValueT<ClkCtrlR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ToutCtrlR_SPEC;
    impl crate::sealed::RegSpec for ToutCtrlR_SPEC {
        type DataType = u8;
    }

    #[doc = "Timeout Control Register"]
    pub type ToutCtrlR = crate::RegValueT<ToutCtrlR_SPEC>;

    impl ToutCtrlR {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn tout_cnt(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, ToutCtrlR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,ToutCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ToutCtrlR {
        #[inline(always)]
        fn default() -> ToutCtrlR {
            <crate::RegValueT<ToutCtrlR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SwRstR_SPEC;
    impl crate::sealed::RegSpec for SwRstR_SPEC {
        type DataType = u8;
    }

    #[doc = "Software Reset Register"]
    pub type SwRstR = crate::RegValueT<SwRstR_SPEC>;

    impl SwRstR {
        #[doc = "Software Reset For All\nThis reset affects the entire Host Controller except for the\ncard detection circuit. During its initialization, the Host Driver\nsets this bit to 1 to reset the Host Controller. All registers are\nreset except the capabilities register. If this bit is set to 1, the\nHost Driver must issue reset command and reinitialize the\ncard.\nValues:\n- 0x0 (FALSE): Work\n- 0x1 (TRUE): Reset"]
        #[inline(always)]
        pub fn sw_rst_all(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SwRstR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SwRstR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Software Reset For CMD line\nThis bit resets only a part of the command circuit to be able\nto issue a command. This reset is effective only for a command\nissuing circuit (including response error statuses related to\nCommand Inhibit (CMD) control) and does not affect the\ndata transfer circuit. Host Controller can continue data\ntransfer even after this reset is executed while handling\nsubcommand-response errors.\nThe following registers and bits are cleared by this bit:\n- Present State register - Command Inhibit (CMD) bit\n- Normal Interrupt Status register - Command Complete bit\n- Error Interrupt Status - Response error statuses related\nto Command Inhibit (CMD) bit\nValues:\n- 0x0 (FALSE): Work\n- 0x1 (TRUE): Reset"]
        #[inline(always)]
        pub fn sw_rst_cmd(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SwRstR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SwRstR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Software Reset For DAT line\nThis bit is used in SD/eMMC mode and it resets only a part\nof the data circuit and the DMA circuit is also reset.\nThe following registers and bits are cleared by this bit:\n- Buffer Data Port register\n- Buffer is cleared and initialized.\n- Present state register\n- Buffer Read Enable\n- Buffer Write Enable\n- Read Transfer Active\n- Write Transfer Active\n- DAT Line Active\n- Command Inhibit (DAT)\n- Block Gap Control register\n- Continue Request\n- Stop At Block Gap Request\n- Normal Interrupt status register\n- Buffer Read Ready\n- Buffer Write Ready\n- DMA Interrupt\n- Block Gap Event\n- Transfer Complete\nValues:\n- 0x0 (FALSE): Work\n- 0x1 (TRUE): Reset"]
        #[inline(always)]
        pub fn sw_rst_dat(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SwRstR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SwRstR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SwRstR {
        #[inline(always)]
        fn default() -> SwRstR {
            <crate::RegValueT<SwRstR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NormalIntStatR_SPEC;
    impl crate::sealed::RegSpec for NormalIntStatR_SPEC {
        type DataType = u16;
    }

    #[doc = "Normal Interrupt Status Register"]
    pub type NormalIntStatR = crate::RegValueT<NormalIntStatR_SPEC>;

    impl NormalIntStatR {
        #[doc = "Command Complete\nIn an SD/eMMC Mode, this bit is set when the end bit of a\nresponse except for Auto CMD12 and Auto CMD23.\nThis interrupt is not generated when the Response Interrupt\nDisable in Transfer Mode Register is set to 1.\nValues:\n- 0x0 (FALSE): No command complete\n- 0x1 (TRUE): Command Complete"]
        #[inline(always)]
        pub fn cmd_complete(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Complete\nThis bit is set when a read/write transfer and a command\nwith status busy is completed.\nValues:\n- 0x0 (FALSE): Not complete\n- 0x1 (TRUE): Command execution is completed"]
        #[inline(always)]
        pub fn xfer_complete(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Block Gap Event\nThis bit is set when both read/write transaction is stopped at\nblock gap due to a Stop at Block Gap Request.\nValues:\n- 0x0 (FALSE): No Block Gap Event\n- 0x1 (TRUE): Transaction stopped at block gap"]
        #[inline(always)]
        pub fn bgap_event(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DMA Interrupt\nThis bit is set if the Host Controller detects the SDMA Buffer\nBoundary during transfer. In case of ADMA, by setting the Int\nfield in the descriptor table, the Host controller generates this\ninterrupt. This interrupt is not generated after a Transfer\nComplete.\nValues:\n- 0x0 (FALSE): No DMA Interrupt\n- 0x1 (TRUE): DMA Interrupt is generated"]
        #[inline(always)]
        pub fn dma_interrupt(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Buffer Write Ready\nThis bit is set if the Buffer Write Enable changes from 0 to 1.\nValues:\n- 0x0 (FALSE): Not ready to write buffer\n- 0x1 (TRUE): Ready to write buffer"]
        #[inline(always)]
        pub fn buf_wr_ready(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Buffer Read Ready\nThis bit is set if the Buffer Read Enable changes from 0 to 1.\nValues:\n- 0x0 (FALSE): Not ready to read buffer\n- 0x1 (TRUE): Ready to read buffer"]
        #[inline(always)]
        pub fn buf_rd_ready(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Insertion\nThis bit is set if the Card Inserted in the Present State\nregister changes from 0 to 1.\nValues:\n- 0x0 (FALSE): Card state stable or Debouncing\n- 0x1 (TRUE): Card Inserted"]
        #[inline(always)]
        pub fn card_insertion(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Removal\nThis bit is set if the Card Inserted in the Present State\nregister changes from 1 to 0.\nValues:\n- 0x0 (FALSE): Card state stable or Debouncing\n- 0x1 (TRUE): Card Removed"]
        #[inline(always)]
        pub fn card_removal(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Interrupt\nThis bit reflects the synchronized value of:\n- DAT\\[1\\] Interrupt Input for SD Mode\nValues:\n- 0x0 (FALSE): No Card Interrupt\n- 0x1 (TRUE): Generate Card Interrupt"]
        #[inline(always)]
        pub fn card_interrupt(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, NormalIntStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<8,1,0,NormalIntStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "FX Event\nThis status is set when R\\[14\\] of response register is set to 1\nand Response Type R1/R5 is set to 0 in Transfer Mode\nregister. This interrupt is used with response check function.\nValues:\n- 0x0 (FALSE): No Event\n- 0x1 (TRUE): FX Event is detected"]
        #[inline(always)]
        pub fn fx_event(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, NormalIntStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<13,1,0,NormalIntStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command Queuing Event\nThis status is set if Command Queuing/Crypto related event\nhas occurred in eMMC/SD mode. Read CQHCI\'s\nCQIS/CRNQIS register for more details. In UHS-II Mode,\nthis bit is irrelevant.\nValues:\n- 0x0 (FALSE): No Event\n- 0x1 (TRUE): Command Queuing Event is detected"]
        #[inline(always)]
        pub fn cqe_event(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, NormalIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,NormalIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Error Interrupt\nIf any of the bits in the Error Interrupt Status register are set,\nthen this bit is set.\nValues:\n- 0x0 (FALSE): No Error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn err_interrupt(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, NormalIntStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<15,1,0,NormalIntStatR_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NormalIntStatR {
        #[inline(always)]
        fn default() -> NormalIntStatR {
            <crate::RegValueT<NormalIntStatR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ErrorIntStatR_SPEC;
    impl crate::sealed::RegSpec for ErrorIntStatR_SPEC {
        type DataType = u16;
    }

    #[doc = "Error Interrupt Status Register"]
    pub type ErrorIntStatR = crate::RegValueT<ErrorIntStatR_SPEC>;

    impl ErrorIntStatR {
        #[doc = "Command Timeout Error\nIn SD/eMMC Mode,this bit is set only if no response is\nreturned within 64 SD clock cycles from the end bit of the\ncommand. If the Host Controller detects a CMD line conflict,\nalong with Command CRC Error bit, this bit is set to 1,\nwithout waiting for 64 SD/eMMC card clock cycles.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Time out"]
        #[inline(always)]
        pub fn cmd_tout_err(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command CRC Error\nCommand CRC Error is generated in SD/eMMC mode for\nfollowing two cases.\n- If a response is returned and the Command Timeout\nError is set to 0 (indicating no timeout), this bit is set to 1\nwhen detecting a CRC error in the command response.\n- The Host Controller detects a CMD line conflict by\nmonitoring the CMD line when a command is issued. If\nthe Host Controller drives the CMD line to 1 level, but\ndetects 0 level on the CMD line at the next SD clock\nedge, then the Host Controller aborts the command (stop\ndriving CMD line) and set this bit to 1. The Command\nTimeout Error is also set to 1 to distinguish a CMD line\nconflict.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): CRC error generated"]
        #[inline(always)]
        pub fn cmd_crc_err(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command End Bit Error\nThis bit is set when detecting that the end bit of a command\nresponse is 0 in SD/eMMC mode.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): End Bit error generated"]
        #[inline(always)]
        pub fn cmd_end_bit_err(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Index Error\nThis bit is set if a Command Index error occurs in the\ncommand respons in SD/eMMC mode.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn cmd_idx_err(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data Timeout Error\nThis bit is set in SD/eMMC mode when detecting one of the\nfollowing timeout conditions:\n- Busy timeout for R1b, R5b type\n- Busy timeout after Write CRC status\n- Write CRC Status timeout\n- Read Data timeout\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Time out"]
        #[inline(always)]
        pub fn data_tout_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data CRC Error\nThis error occurs in SD/eMMC mode when detecting CRC\nerror when transferring read data which uses the DAT line,\nwhen detecting the Write CRC status having a value of other\nthan 010 or when write CRC status timeout.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn data_crc_err(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data End Bit Error\nThis error occurs in SD/eMMC mode either when detecting 0\nat the end bit position of read data that uses the DAT line or\nat the end bit position of the CRC status.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn data_end_bit_err(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Current Limit Error\nBy setting the SD Bus Power bit in the Power Control\nregister, the Host Controller is requested to supply power for\nthe SD Bus. If the Host Controller supports the Current Limit\nfunction, it can be protected from an illegal card by stopping\npower supply to the card in which case this bit indicates a\nfailure status. A reading of 1 for this bit means that the Host\nController is not supplying power to the SD card due to some\nfailure. A reading of 0 for this bit means that the Host\nController is supplying power and no error has occurred. The\nHost Controller may require some sampling time to detect\nthe current limit. DWC_mshc Host Controller does not\nsupport this function, this bit is always set to 0.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Power Fail"]
        #[inline(always)]
        pub fn cur_lmt_err(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Auto CMD Error\nThis error status is used by Auto CMD12 and Auto CMD23 in\nSD/eMMC mode. This bit is set when detecting that any of\nthe bits D00 to D05 in Auto CMD Error Status register has\nchanged from 0 to 1. D07 is effective in case of Auto CMD12.\nAuto CMD Error Status register is valid while this bit is set to\n1 and may be cleared by clearing of this bit.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn auto_cmd_err(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ADMA Error\nThis bit is set when the Host Controller detects error during\nADMA-based data transfer. The error could be due to\nfollowing reasons:\n- Error response received from System bus (Master I/F)\n- ADMA3,ADMA2 Descriptors invalid\n- CQE Task or Transfer descriptors invalid\nWhen the error occurs, the state of the ADMA is saved in the\nADMA Error Status register.\nIn eMMC CQE mode:\nThe Host Controller generates this Interrupt when it detects\nan invalid descriptor data (Valid=0) at the ST_FDS state.\nADMA Error State in the ADMA Error Status indicates that\nan error has occurred in ST_FDS state. The Host Driver may\nfind that Valid bit is not set at the error descriptor.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn adma_err(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tuning_err(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Error\nHost Controller Version 4.00 supports response error check\nfunction to avoid overhead of response error check by Host\nDriver during DMA execution. If Response Error Check\nEnable is set to 1 in the Transfer Mode register, Host\nController Checks R1 or R5 response. If an error is detected\nin a response, this bit is set to 1.This is applicable in\nSD/eMMC mode.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn resp_err(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Boot Acknowledgement Error\nThis bit is set when there is a timeout for boot\nacknowledgement or when detecting boot ack status having\na value other than 010. This is applicable only when boot\nacknowledgement is expected in eMMC mode.\nIn SD mode, this bit is irrelevant.\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn boot_ack_err(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, ErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,ErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ErrorIntStatR {
        #[inline(always)]
        fn default() -> ErrorIntStatR {
            <crate::RegValueT<ErrorIntStatR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NormalIntStatEnR_SPEC;
    impl crate::sealed::RegSpec for NormalIntStatEnR_SPEC {
        type DataType = u16;
    }

    #[doc = "Normal Interrupt Status Enable Register"]
    pub type NormalIntStatEnR = crate::RegValueT<NormalIntStatEnR_SPEC>;

    impl NormalIntStatEnR {
        #[doc = "Command Complete Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_complete_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Complete Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn xfer_complete_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Block Gap Event Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn bgap_event_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DMA Interrupt Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn dma_interrupt_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Buffer Write Ready Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn buf_wr_ready_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Buffer Read Ready Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn buf_rd_ready_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Insertion Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn card_insertion_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Removal Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn card_removal_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Interrupt Status Enable\nIf this bit is set to 0, the Host Controller clears the interrupt\nrequest to the System. The Card Interrupt detection is\nstopped when this bit is cleared and restarted when this bit is\nset to 1. The Host Driver may clear the Card Interrupt Status\nEnable before servicing the Card Interrupt and may set this\nbit again after all interrupt requests from the card are cleared\nto prevent inadvertent interrupts.\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn card_interrupt_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn int_a_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn int_b_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn int_c_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn re_tune_event_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FX Event Status Enable\nThis bit is added from Version 4.10.\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn fx_event_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CQE Event Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cqe_event_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, NormalIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,NormalIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NormalIntStatEnR {
        #[inline(always)]
        fn default() -> NormalIntStatEnR {
            <crate::RegValueT<NormalIntStatEnR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ErrorIntStatEnR_SPEC;
    impl crate::sealed::RegSpec for ErrorIntStatEnR_SPEC {
        type DataType = u16;
    }

    #[doc = "Error Interrupt Status Enable Register"]
    pub type ErrorIntStatEnR = crate::RegValueT<ErrorIntStatEnR_SPEC>;

    impl ErrorIntStatEnR {
        #[doc = "Command Timeout Error Status Enable (SD/eMMC Mode\nonly).\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_tout_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ommand CRC Error Status Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_crc_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command End Bit Error Status Enable (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_end_bit_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Index Error Status Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_idx_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data Timeout Error Status Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn data_tout_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data CRC Error Status Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn data_crc_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data End Bit Error Status Enable (SD/eMMC Mode only).\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn data_end_bit_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Current Limit Error Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cur_lmt_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Auto CMD Error Status Enable (SD/eMMC Mode only).\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn auto_cmd_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ADMA Error Status Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn adma_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Tuning Error Status Enable (UHS-I Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn tuning_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Error Status Enable (SD Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn resp_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Boot Acknowledgment Error (eMMC Mode only)\nSetting this bit to 1 enables setting of Boot Acknowledgment\nError in Error Interrupt Status register\n(ERROR_INT_STAT_R).\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn boot_ack_err_stat_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_err_stat_en1(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_err_stat_en2(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_err_stat_en3(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, ErrorIntStatEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,ErrorIntStatEnR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ErrorIntStatEnR {
        #[inline(always)]
        fn default() -> ErrorIntStatEnR {
            <crate::RegValueT<ErrorIntStatEnR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NormalIntSignalEnR_SPEC;
    impl crate::sealed::RegSpec for NormalIntSignalEnR_SPEC {
        type DataType = u16;
    }

    #[doc = "Normal Interrupt Signal Enable Register"]
    pub type NormalIntSignalEnR = crate::RegValueT<NormalIntSignalEnR_SPEC>;

    impl NormalIntSignalEnR {
        #[doc = "Command Complete Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_complete_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Transfer Complete Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn xfer_complete_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Block Gap Event Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn bgap_event_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DMA Interrupt Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn dma_interrupt_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Buffer Write Ready Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn buf_wr_ready_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Buffer Read Ready Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn buf_rd_ready_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Insertion Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn card_insertion_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Removal Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn card_removal_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Card Interrupt Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn card_interrupt_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn int_a_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn int_b_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn int_c_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn re_tune_event_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FX Event Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn fx_event_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Queuing Engine Event Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cqe_event_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, NormalIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,NormalIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NormalIntSignalEnR {
        #[inline(always)]
        fn default() -> NormalIntSignalEnR {
            <crate::RegValueT<NormalIntSignalEnR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ErrorIntSignalEnR_SPEC;
    impl crate::sealed::RegSpec for ErrorIntSignalEnR_SPEC {
        type DataType = u16;
    }

    #[doc = "Error Interrupt Signal Enable Register"]
    pub type ErrorIntSignalEnR = crate::RegValueT<ErrorIntSignalEnR_SPEC>;

    impl ErrorIntSignalEnR {
        #[doc = "Command Timeout Error Signal Enable (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_tout_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command CRC Error Signal Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_crc_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command End Bit Error Signal Enable (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cmd_end_bit_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Command Index Error Signal Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): No error\n- 0x1 (TRUE): Error"]
        #[inline(always)]
        pub fn cmd_idx_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data Timeout Error Signal Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn data_tout_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data CRC Error Signal Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn data_crc_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Data End Bit Error Signal Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn data_end_bit_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Current Limit Error Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn cur_lmt_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Auto CMD Error Signal Enable (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn auto_cmd_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ADMA Error Signal Enable\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn adma_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tuning_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response Error Signal Enable (SD Mode only)\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn resp_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Boot Acknowledgment Error (eMMC Mode only).\nSetting this bit to 1 enables generating interrupt signal when\nBoot Acknowledgement Error in Error Interrupt Status\nregister is set.\nValues:\n- 0x0 (FALSE): Masked\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn boot_ack_err_signal_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_err_signal_en1(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_err_signal_en2(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_err_signal_en3(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, ErrorIntSignalEnR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,ErrorIntSignalEnR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ErrorIntSignalEnR {
        #[inline(always)]
        fn default() -> ErrorIntSignalEnR {
            <crate::RegValueT<ErrorIntSignalEnR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AutoCmdStatR_SPEC;
    impl crate::sealed::RegSpec for AutoCmdStatR_SPEC {
        type DataType = u16;
    }

    #[doc = "Auto CMD Status Register"]
    pub type AutoCmdStatR = crate::RegValueT<AutoCmdStatR_SPEC>;

    impl AutoCmdStatR {
        #[doc = "Auto CMD12 Not Executed\nIf multiple memory block data transfer is not started due to a\ncommand error, this bit is not set because it is not necessary\nto issue an Auto CMD12. Setting this bit to 1 means that the\nHost Controller cannot issue Auto CMD12 to stop multiple\nmemory block data transfer, due to some error. If this bit is\nset to 1, error status bits (D04-D01) is meaningless.\nThis bit is set to 0 when Auto CMD Error is generated by\nAuto CMD23.\nValues:\n- 0x1 (TRUE): Not Executed\n- 0x0 (FALSE): Executed"]
        #[inline(always)]
        pub fn auto_cmd12_not_exec(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<0,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Auto CMD Timeout Error\nThis bit is set if no response is returned with 64 SDCLK\ncycles from the end bit of the command.\nIf this bit is set to 1, error status bits (D04-D01) are\nmeaningless.\nValues:\n- 0x1 (TRUE): Time out\n- 0x0 (FALSE): No Error"]
        #[inline(always)]
        pub fn auto_cmd_tout_err(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<1,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Auto CMD CRC Error\nThis bit is set when detecting a CRC error in the command\nresponse.\nValues:\n- 0x1 (TRUE): CRC Error Generated\n- 0x0 (FALSE): No Error"]
        #[inline(always)]
        pub fn auto_cmd_crc_err(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<2,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Auto CMD End Bit Error\nThis bit is set when detecting that the end bit of command\nresponse is 0.\nValues:\n- 0x1 (TRUE): End Bit Error Generated\n- 0x0 (FALSE): No Error"]
        #[inline(always)]
        pub fn auto_cmd_ebit_err(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<3,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Auto CMD Index Error\nThis bit is set if the command index error occurs in response\nto a command.\nValues:\n- 0x1 (TRUE): Error\n- 0x0 (FALSE): No Error"]
        #[inline(always)]
        pub fn auto_cmd_idx_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<4,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Auto CMD Response Error\nThis bit is set when Response Error Check Enable in the\nTransfer Mode register is set to 1 and an error is detected in\nR1 response of either Auto CMD12 or CMD13. This status is\nignored if any bit between D00 to D04 is set to 1.\nValues:\n- 0x1 (TRUE): Error\n- 0x0 (FALSE): No Error"]
        #[inline(always)]
        pub fn auto_cmd_resp_err(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<5,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Command Not Issued By Auto CMD12 Error\nIf this bit is set to 1, CMD_wo_DAT is not executed due to an\nAuto CMD12 Error (D04-D01) in this register.\nThis bit is set to 0 when Auto CMD Error is generated by\nAuto CMD23.\nValues:\n- 0x1 (TRUE): Not Issued\n- 0x0 (FALSE): No Error"]
        #[inline(always)]
        pub fn cmd_not_issued_auto_cmd12(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, AutoCmdStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<7,1,0,AutoCmdStatR_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AutoCmdStatR {
        #[inline(always)]
        fn default() -> AutoCmdStatR {
            <crate::RegValueT<AutoCmdStatR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HostCtrl2R_SPEC;
    impl crate::sealed::RegSpec for HostCtrl2R_SPEC {
        type DataType = u16;
    }

    #[doc = "Host Control 2 Register"]
    pub type HostCtrl2R = crate::RegValueT<HostCtrl2R_SPEC>;

    impl HostCtrl2R {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn uhs_mode_sel(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1.8V Signaling Enable\nThis bit controls voltage regulator for I/O cell in SD UHS-I mode. Setting this bit from 0 to 1 starts changing the\nsignal voltage from 3.3V to 1.8V. Host Controller clears this\nbit if switching to 1.8V signaling fails per protocol. The value is reflected on the io_volt_sel output which can then be used to change an external regulator to supply 1.8V instead of 3.3V on the VDDIO pin associated with the CLK/CMD/DAT signals.\nNote: This bit must be set for all UHS-I speed modes\n(SDR12/SDR25/SDR50/DDR50).\nValues:\n- 0x0 (V_3_3): 3.3V Signalling\n- 0x1 (V_1_8): 1.8V Signalling"]
        #[inline(always)]
        pub fn signaling_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, HostCtrl2R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Driver Strength Select\nThese bits are used to select the Host Controller output driver in\n1.8V signaling UHS-I/eMMC speed modes. The value is reflected on the io_drive_strength\\[1:0\\] output.\n- 0x0 (TYPEB): Driver TYPEB is selected\n- 0x1 (TYPEA): Driver TYPEA is selected\n- 0x2 (TYPEC): Driver TYPEC is selected\n- 0x3 (TYPED): Driver TYPED is selected"]
        #[inline(always)]
        pub fn drv_strength_sel(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn exec_tuning(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, HostCtrl2R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sample_clk_sel(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, HostCtrl2R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn uhs2_if_enable(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, HostCtrl2R_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ADMA2 Length Mode\nThis bit selects ADMA2 Length mode to be either 16-bit or\n26-bit.\nValues:\n- 0x0 (FALSE): 16-bit Data Length Mode\n- 0x1 (TRUE): 26-bit Data Length Mode"]
        #[inline(always)]
        pub fn adma2_len_mode(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CMD23 Enable\nIf the card supports CMD23, this bit is set to 1. This bit is\nused to select Auto CMD23 or Auto CMD12 for ADMA3 data\ntransfer.\nValues:\n- 0x0 (FALSE): Auto CMD23 is disabled\n- 0x1 (TRUE): Auto CMD23 is enabled"]
        #[inline(always)]
        pub fn cmd23_enable(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Host Version 4 Enable\nThis bit selects either Version 3.00 compatible mode or\nVersion 4 mode.\nFunctions of following fields are modified for Host Version 4\nmode:\n- SDMA Address: SDMA uses ADMA System Address\n(05Fh-058h) instead of SDMA System Address register\n(003h-000h)\n- ADMA2/ADMA3 selection: ADMA3 is selected by DMA\nselect in Host Control 1 register\n- 32-bit Block Count: SDMA System Address register\n(003h-000h) is modified to 32-bit Block Count register\nNote: It is recommended not to program ADMA3 Integrated\nDescriptor Address registers and\nCommand Queuing registers (if applicable) while operating\nin Host version less than 4 mode (Host Version 4 Enable =\n0).\nValues:\n- 0x0 (FALSE): Version 3.00 compatible mode\n- 0x1 (TRUE): Version 4 mode"]
        #[inline(always)]
        pub fn host_ver4_enable(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn addressing(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Asynchronous Interrupt Enable\nThis bit can be set if a card supports asynchronous\ninterrupts and Asynchronous Interrupt Support is set to 1 in\nthe Capabilities register.\nValues:\n- 0x0 (FALSE): Disabled\n- 0x1 (TRUE): Enabled"]
        #[inline(always)]
        pub fn async_int_enable(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn preset_val_enable(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, HostCtrl2R_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,HostCtrl2R_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for HostCtrl2R {
        #[inline(always)]
        fn default() -> HostCtrl2R {
            <crate::RegValueT<HostCtrl2R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Capabilities1R_SPEC;
    impl crate::sealed::RegSpec for Capabilities1R_SPEC {
        type DataType = u32;
    }

    #[doc = "Capabilities 1 Register - 0 to 31"]
    pub type Capabilities1R = crate::RegValueT<Capabilities1R_SPEC>;

    impl Capabilities1R {
        #[doc = "Timeout Clock Frequency\nThis bit shows the base clock frequency used to detect Data\nTimeout Error. The Timeout Clock unit defines the unit of\ntimeout clock frequency. It can be KHz or MHz.\n- 0x00 - Get information through another method\n- 0x01 - 1KHz / 1MHz\n- 0x02 - 2KHz / 2MHz\n- 0x03 - 3KHz / 3MHz\n- ...........\n- 0x3F - 63KHz / 63MHz"]
        #[inline(always)]
        pub fn tout_clk_freq(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3f,
            1,
            0,
            u8,
            u8,
            Capabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0x3f,
                1,
                0,
                u8,
                u8,
                Capabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Timeout Clock Unit\nThis bit shows the unit of base clock frequency used to\ndetect Data TImeout Error.\nValues:\n- 0x0 (KHZ): KHz\n- 0x1 (MHZ): MHz"]
        #[inline(always)]
        pub fn tout_clk_unit(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<7,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Base Clock Frequency for SD clock\nThese bits indicate the base (maximum) clock frequency for\nthe SD Clock. The definition of these bits depend on the Host\nController Version.\n- 6-Bit Base Clock Frequency: This mode is supported by\nthe Host Controller version 1.00 and 2.00. The upper 2\nbits are not effective and are always 0. The unit values\nare 1 MHz. The supported clock range is 10 MHz to 63\nMHz.\n- 0x00 - Get information through another method\n- 0x01 - 1 MHz\n- 0x02 - 2 MHz\n- .............\n- 0x3F - 63 MHz\n- 0x40-0xFF - Not Supported\n- 8-Bit Base Clock Frequency: This mode is supported by\nthe Host Controller version 3.00. The unit values are 1\nMHz. The supported clock range is 10 MHz to 255 MHz.\n- 0x00 - Get information through another method\n- 0x01 - 1 MHz\n- 0x02 - 2 MHz\n- ............\n- 0xFF - 255 MHz\nIf the frequency is 16.5 MHz, the larger value is set to\n0001001b (17 MHz) because the Host Driver uses this value\nto calculate the clock divider value and it does not exceed\nthe upper limit of the SD Clock frequency. If these bits are all\n0, the Host system has to get information using a different\nmethod."]
        #[inline(always)]
        pub fn base_clk_freq(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            Capabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                Capabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn max_blk_len(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x3,
            1,
            0,
            u8,
            u8,
            Capabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                Capabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "8-bit Support for Embedded Device\nThis bit indicates whether the Host Controller is capable of\nusing an 8-bit bus width mode. This bit is not effective when\nthe Slot Type is set to 10b.\nValues:\n- 0x0 (FALSE): 8-bit Bus Width not Supported\n- 0x1 (TRUE): 8-bit Bus Width Supported"]
        #[inline(always)]
        pub fn embedded_8_bit(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<18,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "ADMA2 Support\nThis bit indicates whether the Host Controller is capable of\nusing ADMA2.\nValues:\n- 0x0 (FALSE): ADMA2 not Supported\n- 0x1 (TRUE): ADMA2 Supported"]
        #[inline(always)]
        pub fn adma2_support(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<19,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "High Speed Support\nThis bit indicates whether the Host Controller and the Host\nSystem supports High Speed mode and they can supply the\nSD Clock frequency from 25 MHz to 50 MHz.\nValues:\n- 0x0 (FALSE): High Speed not Supported\n- 0x1 (TRUE): High Speed Supported"]
        #[inline(always)]
        pub fn high_speed_support(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<21,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "SDMA Support\nThis bit indicates whether the Host Controller is capable of\nusing SDMA to transfer data between the system memory\nand the Host Controller directly.\nValues:\n- 0x0 (FALSE): SDMA not Supported\n- 0x1 (TRUE): SDMA Supported"]
        #[inline(always)]
        pub fn sdma_support(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<22,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Suspense/Resume Support\nThis bit indicates whether the Host Controller supports\nSuspend/Resume functionality. If this bit is 0, the Host Driver\ndoes not issue either Suspend or Resume commands\nbecause the Suspend and Resume mechanism is not\nsupported.\nValues:\n- 0x0 (FALSE): Not Supported\n- 0x1 (TRUE): Supported"]
        #[inline(always)]
        pub fn sus_res_support(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<23,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Voltage Support 3.3V\nValues:\n- 0x0 (FALSE): 3.3V Not Supported\n- 0x1 (TRUE): 3.3V Supported"]
        #[inline(always)]
        pub fn volt_33(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<24,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Voltage Support 3.0V\nValues:\n- 0x0 (FALSE): 3.0V Not Supported\n- 0x1 (TRUE): 3.0V Supported"]
        #[inline(always)]
        pub fn volt_30(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<25,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Voltage Support 1.8V\nValues:\n- 0x0 (FALSE): 1.8V Not Supported\n- 0x1 (TRUE): 1.8V Supported"]
        #[inline(always)]
        pub fn volt_18(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<26,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "64-bit System Address Support for V4\nThis bit sets the Host Controller to support 64-bit System\nAddressing of V4 mode. When this bit is set to 1, full or part\nof 64-bit address must be used to decode the Host Controller\nRegisters so that Host Controller Registers can be placed\nabove system memory area. 64-bit address decode of Host\nController registers is effective regardless of setting to 64-bit\nAddressing in Host Control 2.\nIf this bit is set to 1, 64-bit DMA Addressing for version 4 is\nenabled by setting Host Version 4 Enable\n(HOST_VER4_ENABLE = 1) and by setting 64-bit\nAddressing (ADDRESSING =1) in the Host Control 2\nregister. SDMA can be used and ADMA2 uses 128-bit\nDescriptor.\nValues:\n- 0x0 (FALSE): 64-bit System Address for V4 is Not\nSupported\n- 0x1 (TRUE): 64-bit System Address for V4 is Supported"]
        #[inline(always)]
        pub fn sys_addr_64_v4(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<27,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "64-bit System Address Support for V3\nThis bit sets the Host controller to support 64-bit System\nAddressing of V3 mode.\nSDMA cannot be used in 64-bit Addressing in Version 3\nMode.\nIf this bit is set to 1, 64-bit ADMA2 with using 96-bit\nDescriptor can be enabled by setting Host Version 4 Enable\n(HOST_VER4_ENABLE = 0) and DMA select (DMA_SEL =\n11b).\nValues:\n- 0x0 (FALSE): 64-bit System Address for V3 is Not\nSupported\n- 0x1 (TRUE): 64-bit System Address for V3 is Supported"]
        #[inline(always)]
        pub fn sys_addr_64_v3(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<28,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Asynchronous Interrupt Support (SD Mode only)\nValues:\n- 0x0 (FALSE): Asynchronous Interrupt Not Supported\n- 0x1 (TRUE): Asynchronous Interrupt Supported"]
        #[inline(always)]
        pub fn async_int_support(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, Capabilities1R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<29,1,0,Capabilities1R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Slot Type\nThese bits indicate usage of a slot by a specific Host\nSystem.\nValues:\n- 0x0 (REMOVABLE_SLOT): Removable Card Slot\n- 0x1 (EMBEDDED_SLOT): Embedded Slot for one Device\n- 0x2 (SHARED_SLOT): Shared Bus Slot (SD mode)\n- 0x3 (UHS2_EMBEDDED_SLOT): UHS-II Multiple\nEmbedded Devices"]
        #[inline(always)]
        pub fn slot_type_r(
            self,
        ) -> crate::common::RegisterField<
            30,
            0x3,
            1,
            0,
            u8,
            u8,
            Capabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                Capabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Capabilities1R {
        #[inline(always)]
        fn default() -> Capabilities1R {
            <crate::RegValueT<Capabilities1R_SPEC> as RegisterValue<_>>::new(661415041)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Capabilities2R_SPEC;
    impl crate::sealed::RegSpec for Capabilities2R_SPEC {
        type DataType = u32;
    }

    #[doc = "Capabilities Register - 32 to 63"]
    pub type Capabilities2R = crate::RegValueT<Capabilities2R_SPEC>;

    impl Capabilities2R {
        #[doc = "SDR50 Support (UHS-I only)\nThsi bit indicates that SDR50 is supported. The bit 13\n(USE_TUNING_SDR50) indicates whether SDR50 requires\ntuning or not.\nValues:\n- 0x0 (FALSE): SDR50 is not supported\n- 0x1 (TRUE): SDR50 is supported"]
        #[inline(always)]
        pub fn sdr50_support(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<0,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "SDR104 Support (UHS-I only)\nThis bit mentions that SDR104 requires tuning.\nValues:\n- 0x0 (FALSE): SDR104 is not supported\n- 0x1 (TRUE): SDR104 is supported (NOT ACTUALLY SUPPORTED)"]
        #[inline(always)]
        pub fn sdr104_support(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<1,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "DDR50 Support (UHS-I only)\nValues:\n- 0x0 (FALSE): DDR50 is not supported\n- 0x1 (TRUE): DDR50 is supported"]
        #[inline(always)]
        pub fn ddr50_support(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<2,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "UHS-II Support (UHS-II only)\nThis bit indicates whether Host Controller supports UHS-II.\nValues:\n- 0x0 (FALSE): UHS-II is not supported\n- 0x1 (TRUE): UHS-II is supported"]
        #[inline(always)]
        pub fn uhs2_support(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<3,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Driver Type A Support (UHS-I only)\nThis bit indicates support of Driver Type A for 1.8 Signaling.\nValues:\n- 0x0 (FALSE): Driver Type A is not supported\n- 0x1 (TRUE): Driver Type A is supported"]
        #[inline(always)]
        pub fn drv_typea(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<4,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Driver Type C Support (UHS-I only)\nThis bit indicates support of Driver Type C for 1.8 Signaling.\nValues:\n- 0x0 (FALSE): Driver Type C is not supported\n- 0x1 (TRUE): Driver Type C is supported"]
        #[inline(always)]
        pub fn drv_typec(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<5,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Driver Type D Support (UHS-I only)\nThis bit indicates support of Driver Type D for 1.8 Signaling.\nValues:\n- 0x0 (FALSE): Driver Type D is not supported\n- 0x1 (TRUE): Driver Type D is supported"]
        #[inline(always)]
        pub fn drv_typed(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<6,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn retune_cnt(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                Capabilities2R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Use Tuning for SDR50 (UHS-I only)\nValues:\n- 0x0 (ZERO): SDR50 does not require tuning\n- 0x1 (ONE): SDR50 requires tuning"]
        #[inline(always)]
        pub fn use_tuning_sdr50(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<13,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn re_tuning_modes(
            self,
        ) -> crate::common::RegisterField<
            14,
            0x3,
            1,
            0,
            u8,
            u8,
            Capabilities2R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                14,
                0x3,
                1,
                0,
                u8,
                u8,
                Capabilities2R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Clock Multiplier\nThese bits indicate the clock multiplier of the programmable\nclock generator. Setting these bits to 0 means that the Host\nController does not support a programmable clock generator.\n- 0x0: Clock Multiplier is not Supported\n- 0x1: Clock Multiplier M = 2\n- 0x2: Clock Multiplier M = 3\n- .........\n- 0xFF: Clock Multiplier M = 256"]
        #[inline(always)]
        pub fn clk_mul(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            Capabilities2R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                Capabilities2R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "ADMA3 Support\nThis bit indicates whether the Host Controller is capable of\nusing ADMA3.\nValues:\n- 0x0 (FALSE): ADMA3 not Supported\n- 0x1 (TRUE): ADMA3 Supported"]
        #[inline(always)]
        pub fn adma3_support(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<27,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "1.8V VDD2 Support\nThis bit indicates support of VDD2 for the Host System.\nValues:\n- 0x0 (FALSE): 1.8V VDD2 is not Supported\n- 0x1 (TRUE): 1.8V VDD2 is Supported"]
        #[inline(always)]
        pub fn vdd2_18v_support(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, Capabilities2R_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<28,1,0,Capabilities2R_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Capabilities2R {
        #[inline(always)]
        fn default() -> Capabilities2R {
            <crate::RegValueT<Capabilities2R_SPEC> as RegisterValue<_>>::new(134217847)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CurrCapabilities1R_SPEC;
    impl crate::sealed::RegSpec for CurrCapabilities1R_SPEC {
        type DataType = u32;
    }

    #[doc = "Current Capabilities Register - 0 to 31"]
    pub type CurrCapabilities1R = crate::RegValueT<CurrCapabilities1R_SPEC>;

    impl CurrCapabilities1R {
        #[doc = "Maximum Current for 3.3V\nThis bit specifies the Maximum Current for 3.3V VDD1 power\nsupply for the card.\n- 0: Get information through another method\n- 1: 4mA\n- 2: 8mA\n- 3: 13mA\n- .......\n- 255: 1020mA"]
        #[inline(always)]
        pub fn max_cur_33v(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            CurrCapabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                CurrCapabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Maximum Current for 3.0V\nThis bit specifies the Maximum Current for 3.0V VDD1 power\nsupply for the card.\n- 0: Get information through another method\n- 1: 4mA\n- 2: 8mA\n- 3: 13mA\n- .......\n- 255: 1020mA"]
        #[inline(always)]
        pub fn max_cur_30v(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            CurrCapabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                CurrCapabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Maximum Current for 1.8V\nThis bit specifies the Maximum Current for 1.8V VDD1 power\nsupply for the card.\n- 0: Get information through another method\n- 1: 4mA\n- 2: 8mA\n- 3: 13mA\n- .......\n- 255: 1020mA"]
        #[inline(always)]
        pub fn max_cur_18v(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            CurrCapabilities1R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                CurrCapabilities1R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CurrCapabilities1R {
        #[inline(always)]
        fn default() -> CurrCapabilities1R {
            <crate::RegValueT<CurrCapabilities1R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CurrCapabilities2R_SPEC;
    impl crate::sealed::RegSpec for CurrCapabilities2R_SPEC {
        type DataType = u32;
    }

    #[doc = "Maximum Current Capabilities Register - 32 to 63"]
    pub type CurrCapabilities2R = crate::RegValueT<CurrCapabilities2R_SPEC>;

    impl CurrCapabilities2R {
        #[doc = "Maximum Current for 1.8V VDD2\nThis bit specifies the Maximum Current for 1.8V VDD2 power\nsupply for the UHS-II card.\n- 0: Get information through another method\n- 1: 4mA\n- 2: 8mA\n- 3: 13mA\n- .......\n- 255: 1020mA"]
        #[inline(always)]
        pub fn max_cur_vdd2_18v(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            CurrCapabilities2R_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                CurrCapabilities2R_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CurrCapabilities2R {
        #[inline(always)]
        fn default() -> CurrCapabilities2R {
            <crate::RegValueT<CurrCapabilities2R_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ForceAutoCmdStatR_SPEC;
    impl crate::sealed::RegSpec for ForceAutoCmdStatR_SPEC {
        type DataType = u16;
    }

    #[doc = "Force Event Register for Auto CMD Error Status register"]
    pub type ForceAutoCmdStatR = crate::RegValueT<ForceAutoCmdStatR_SPEC>;

    impl ForceAutoCmdStatR {
        #[doc = "Force Event for Auto CMD12 Not Executed\nValues:\n- 0x1 (TRUE): Auto CMD12 Not Executed Status is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_auto_cmd12_not_exec(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<0,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Force Event for Auto CMD Timeout Error\nValues:\n- 0x1 (TRUE): Auto CMD Timeout Error Status is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_auto_cmd_tout_err(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<1,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Force Event for Auto CMD CRC Error\nValues:\n- 0x1 (TRUE): Auto CMD CRC Error Status is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_auto_cmd_crc_err(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<2,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Force Event for Auto CMD End Bit Error\nValues:\n- 0x1 (TRUE): Auto CMD End Bit Error Status is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_auto_cmd_ebit_err(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<3,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Force Event for Auto CMD Index Error\nValues:\n- 0x1 (TRUE): Auto CMD Index Error Status is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_auto_cmd_idx_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<4,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Force Event for Auto CMD Response Error\nValues:\n- 0x1 (TRUE): Auto CMD Response Error Status is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_auto_cmd_resp_err(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<5,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Force Event for Command Not Issued By Auto CMD12 Error\nValues:\n- 0x1 (TRUE): Command Not Issued By Auto CMD12 Error\nStatus is set\n- 0x0 (FALSE): Not Affected"]
        #[inline(always)]
        pub fn force_cmd_not_issued_auto_cmd12(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, ForceAutoCmdStatR_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<7,1,0,ForceAutoCmdStatR_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ForceAutoCmdStatR {
        #[inline(always)]
        fn default() -> ForceAutoCmdStatR {
            <crate::RegValueT<ForceAutoCmdStatR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ForceErrorIntStatR_SPEC;
    impl crate::sealed::RegSpec for ForceErrorIntStatR_SPEC {
        type DataType = u16;
    }

    #[doc = "Force Event Register for Error Interrupt Status"]
    pub type ForceErrorIntStatR = crate::RegValueT<ForceErrorIntStatR_SPEC>;

    impl ForceErrorIntStatR {
        #[doc = "Force Event for Command Timeout Error (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Command Timeout Error Status is set"]
        #[inline(always)]
        pub fn force_cmd_tout_err(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Command CRC Error (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Command CRC Error Status is set"]
        #[inline(always)]
        pub fn force_cmd_crc_err(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Command End Bit Error (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Command End Bit Error Status is set"]
        #[inline(always)]
        pub fn force_cmd_end_bit_err(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<2,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Command Index Error (SD/eMMC Mode\nonly)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Command Index Error Status is set"]
        #[inline(always)]
        pub fn force_cmd_idx_err(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<3,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Data Timeout Error (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Data Timeout Error Status is set"]
        #[inline(always)]
        pub fn force_data_tout_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Data CRC Error (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Data CRC Error Status is set"]
        #[inline(always)]
        pub fn force_data_crc_err(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<5,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Data End Bit Error (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Data End Bit Error Status is set"]
        #[inline(always)]
        pub fn force_data_end_bit_err(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<6,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Current Limit Error\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Current Limit Error Status is set"]
        #[inline(always)]
        pub fn force_cur_lmt_err(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<7,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Auto CMD Error (SD/eMMC Mode only)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Auto CMD Error Status is set"]
        #[inline(always)]
        pub fn force_auto_cmd_err(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<8,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for ADMA Error\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): ADMA Error Status is set"]
        #[inline(always)]
        pub fn force_adma_err(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<9,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Tuning Error (UHS-I Mode only)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Tuning Error Status is set"]
        #[inline(always)]
        pub fn force_tuning_err(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<10,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Response Error (SD Mode only)\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Response Error Status is set"]
        #[inline(always)]
        pub fn force_resp_err(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<11,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Force Event for Boot Ack error\nValues:\n- 0x0 (FALSE): Not Affected\n- 0x1 (TRUE): Boot ack Error Status is set"]
        #[inline(always)]
        pub fn force_boot_ack_err(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<12,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn force_vendor_err1(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<13,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn force_vendor_err2(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<14,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn force_vendor_err3(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, ForceErrorIntStatR_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,ForceErrorIntStatR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for ForceErrorIntStatR {
        #[inline(always)]
        fn default() -> ForceErrorIntStatR {
            <crate::RegValueT<ForceErrorIntStatR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AdmaErrStatR_SPEC;
    impl crate::sealed::RegSpec for AdmaErrStatR_SPEC {
        type DataType = u8;
    }

    #[doc = "ADMA Error Status Register"]
    pub type AdmaErrStatR = crate::RegValueT<AdmaErrStatR_SPEC>;

    impl AdmaErrStatR {
        #[doc = "ADMA Error States\nThese bits indicate the state of ADMA when an error occurs\nduring ADMA data transfer.\nValues:\n- 0x0 (ST_STOP): Stop DMA - SYS_ADR register points to\na location next to the error descriptor\n- 0x1 (ST_FDS): Fetch Descriptor - SYS_ADR register\npoints to the error descriptor\n- 0x2 (UNUSED): Never set this state\n- 0x3 (ST_TFR): Transfer Data - SYS_ADR register points\nto a location next to the error descriptor"]
        #[inline(always)]
        pub fn adma_err_states(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, AdmaErrStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,AdmaErrStatR_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "ADMA Length Mismatch Error States\nThis error occurs in the following instances:\n- While the Block Count Enable is being set, the total data\nlength specified by the Descriptor table is different from\nthat specified by the Block Count and Block Length\n- When the total data length cannot be divided by the block\nlength\nValues:\n- 0x0 (NO_ERR): No Error\n- 0x1 (ERROR): Error"]
        #[inline(always)]
        pub fn adma_len_err(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, AdmaErrStatR_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<2,1,0,AdmaErrStatR_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AdmaErrStatR {
        #[inline(always)]
        fn default() -> AdmaErrStatR {
            <crate::RegValueT<AdmaErrStatR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AdmaSaLowR_SPEC;
    impl crate::sealed::RegSpec for AdmaSaLowR_SPEC {
        type DataType = u32;
    }

    #[doc = "ADMA System Address Register - Low"]
    pub type AdmaSaLowR = crate::RegValueT<AdmaSaLowR_SPEC>;

    impl AdmaSaLowR {
        #[doc = "ADMA System Address\nThese bits indicate the lower 32 bits of the ADMA system\naddress.\n- SDMA: If Host Version 4 Enable is set to 1, this register\nstores the system address of the data location\n- ADMA2: This register stores the byte address of the\nexecuting command of the descriptor table\n- ADMA3: This register is set by ADMA3. ADMA2\nincrements the address of this register that points to the\nnext line, every time a Descriptor line is fetched."]
        #[inline(always)]
        pub fn adma_sa_low(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            AdmaSaLowR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                AdmaSaLowR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for AdmaSaLowR {
        #[inline(always)]
        fn default() -> AdmaSaLowR {
            <crate::RegValueT<AdmaSaLowR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AdmaIdLowR_SPEC;
    impl crate::sealed::RegSpec for AdmaIdLowR_SPEC {
        type DataType = u32;
    }

    #[doc = "ADMA3 Integrated Descriptor Address Register - Low"]
    pub type AdmaIdLowR = crate::RegValueT<AdmaIdLowR_SPEC>;

    impl AdmaIdLowR {
        #[doc = "ADMA Integrated Descriptor Address\nThese bits indicate the lower 32-bit of the ADMA Integrated\nDescriptor address. The start address of Integrated\nDescriptor is set to these register bits. The ADMA3 fetches\none Descriptor Address and increments these bits to indicate\nthe next Descriptor address."]
        #[inline(always)]
        pub fn adma_id_low(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            AdmaIdLowR_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                AdmaIdLowR_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for AdmaIdLowR {
        #[inline(always)]
        fn default() -> AdmaIdLowR {
            <crate::RegValueT<AdmaIdLowR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HostCntrlVersR_SPEC;
    impl crate::sealed::RegSpec for HostCntrlVersR_SPEC {
        type DataType = u16;
    }

    #[doc = "Host Controller Version"]
    pub type HostCntrlVersR = crate::RegValueT<HostCntrlVersR_SPEC>;

    impl HostCntrlVersR {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn spec_version_num(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            HostCntrlVersR_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                HostCntrlVersR_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vendor_version_num(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            HostCntrlVersR_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                HostCntrlVersR_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for HostCntrlVersR {
        #[inline(always)]
        fn default() -> HostCntrlVersR {
            <crate::RegValueT<HostCntrlVersR_SPEC> as RegisterValue<_>>::new(5)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqver_SPEC;
    impl crate::sealed::RegSpec for Cqver_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Version register"]
    pub type Cqver = crate::RegValueT<Cqver_SPEC>;

    impl Cqver {
        #[doc = "This bit indicates the eMMC version suffix (2nd digit right of\ndecimal point) in BCD format."]
        #[inline(always)]
        pub fn emmc_ver_suffix(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cqver_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cqver_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit indicates the eMMC minor version (1st digit right of\ndecimal point) in BCD format."]
        #[inline(always)]
        pub fn emmc_ver_minor(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Cqver_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Cqver_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit indicates the eMMC major version (1st digit left of\ndecimal point) in BCD format."]
        #[inline(always)]
        pub fn emmc_ver_major(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Cqver_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,Cqver_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqver {
        #[inline(always)]
        fn default() -> Cqver {
            <crate::RegValueT<Cqver_SPEC> as RegisterValue<_>>::new(1296)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqcap_SPEC;
    impl crate::sealed::RegSpec for Cqcap_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Capabilities register"]
    pub type Cqcap = crate::RegValueT<Cqcap_SPEC>;

    impl Cqcap {
        #[doc = "Internal Timer Clock Frequency Value (ITCFVAL)\nThis field scales the frequency of the timer clock provided by\nITCFMUL. The Final clock frequency of actual timer clock is\ncalculated as ITCFVAL* ITCFMUL."]
        #[inline(always)]
        pub fn itcfval(
            self,
        ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cqcap_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cqcap_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn itcfmul(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, Cqcap_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,Cqcap_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Crypto Support\nThis bit indicates whether the Host Controller supports\ncryptographic operations.\nValues:\n- 0x0 (FALSE): Crypto not Supported\n- 0x1 (TRUE): Crypto Supported"]
        #[inline(always)]
        pub fn crypto_support(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, Cqcap_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<28,1,0,Cqcap_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqcap {
        #[inline(always)]
        fn default() -> Cqcap {
            <crate::RegValueT<Cqcap_SPEC> as RegisterValue<_>>::new(4296)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqcfg_SPEC;
    impl crate::sealed::RegSpec for Cqcfg_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Configuration register"]
    pub type Cqcfg = crate::RegValueT<Cqcfg_SPEC>;

    impl Cqcfg {
        #[doc = "Enable command queuing engine (CQE).\nWhen CQE is disable, the software controls the eMMC bus\nusing the registers between the addresses 0x000 to 0x1FF.\nBefore the software writes to this bit, the software verifies\nthat the eMMC host controller is in idle state and there are no\nongoing commands or data transfers. When software wants\nto exit command queuing mode, it clears all previous tasks (if\nany) before setting this bit to 0.\nValues:\n- 0x1 (CQE_ENABLE): Enable command queuing\n- 0x0 (CQE_DISABLE): Disable command queuing"]
        #[inline(always)]
        pub fn cq_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Cqcfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Cqcfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn cr_general_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Cqcfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Cqcfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bit Value Description\nThis bit indicates the size of task descriptor used in host\nmemory. This bit can only be configured when Command\nQueuing Enable bit is 0 (command queuing is disabled).\nValues:\n- 0x1 (TASK_DESC_128b): Task descriptor size is 128 bits\n- 0x0 (TASK_DESC_64b): Task descriptor size is 64 bits"]
        #[inline(always)]
        pub fn task_desc_size(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Cqcfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,Cqcfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This bit indicates to the hardware whether the Task\nDescriptor in slot #31 of the TDL is a data transfer descriptor\nor a direct-command descriptor. CQE uses this bit when a\ntask is issued in slot #31, to determine how to decode the\nTask Descriptor.\nValues:\n- 0x1 (SLOT31_DCMD_ENABLE): Task descriptor in slot\n#31 is a DCMD Task Descriptor\n- 0x0 (SLOT31_DCMD_DISABLE): Task descriptor in slot\n#31 is a data Transfer Task Descriptor"]
        #[inline(always)]
        pub fn dcmd_en(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Cqcfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,Cqcfg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqcfg {
        #[inline(always)]
        fn default() -> Cqcfg {
            <crate::RegValueT<Cqcfg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqctl_SPEC;
    impl crate::sealed::RegSpec for Cqctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Control register"]
    pub type Cqctl = crate::RegValueT<Cqctl_SPEC>;

    impl Cqctl {
        #[doc = "Halt request and resume\nValues:\n- 0x1 (HALT_CQE): Software writes 1 to this bit when it\nwants to acquire software control over the eMMC bus and\nto disable CQE from issuing command on the bus.\nFor example, issuing a Discard Task command\n(CMDQ_TASK_MGMT). When the software writes 1, CQE\ncompletes the ongoing task (if any in progress). After the\ntask is completed and the CQE is in idle state, CQE does not\nissue new commands and indicates to the software by\nsetting this bit to 1. The software can poll on this bit until it is\nset to 1 and only then send commands on the eMMC bus.\n- 0x0 (RESUME_CQE): Software writes 0 to this bit to exit\nfrom the halt state and resume CQE activity."]
        #[inline(always)]
        pub fn halt(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Cqctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Cqctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Clear all tasks\nThis bit can only be written when the controller is halted. This\nbit does not clear tasks in the device. The software has to\nuse the CMDQ_TASK_MGMT command to clear device\'s\nqueue.\nValues:\n- 0x1 (CLEAR_ALL_TASKS): Clears all the tasks in the\ncontroller\n- 0x0 (NO_EFFECT): Programming 0 has no effect"]
        #[inline(always)]
        pub fn clr_all_tasks(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Cqctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,Cqctl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqctl {
        #[inline(always)]
        fn default() -> Cqctl {
            <crate::RegValueT<Cqctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqis_SPEC;
    impl crate::sealed::RegSpec for Cqis_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Interrupt Status register"]
    pub type Cqis = crate::RegValueT<Cqis_SPEC>;

    impl Cqis {
        #[doc = "Halt complete interrupt\nThis status bit is asserted (only if CQISE.HAC_STE=1) when\nhalt bit in the CQCTL register transitions from 0 to 1\nindicating that the host controller has completed its current\nongoing task and has entered halt state. A value of 1 clears\nthis status bit.\nValues:\n- 0x1 (SET): HAC Interrupt is set\n- 0x0 (NOTSET): HAC Interrupt is not set"]
        #[inline(always)]
        pub fn hac(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Cqis_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Cqis_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Task complete interrupt\nThis status bit is asserted (if CQISE.TCC_STE=1) when at\nleast one of the following conditions are met:\n- A task is completed and the INT bit is set in its Task\nDescriptor\n- Interrupt caused by Interrupt Coalescing logic due to\ntimeout\n- Interrupt Coalescing logic reached the configured\nthreshold\nA value of 1 clears this status bit\nValues:\n- 0x1 (SET): TCC Interrupt is set\n- 0x0 (NOTSET): TCC Interrupt is not set"]
        #[inline(always)]
        pub fn tcc(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Cqis_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Cqis_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Response error detected interrupt\nThis status bit is asserted (if CQISE.RED_STE=1) when a\nresponse is received with an error bit set in the device status\nfield. Configure the CQRMEM register to identify device\nstatus bit fields that may trigger an interrupt and that are\nmasked. A value of 1 clears this status bit.\nValues:\n- 0x1 (SET): RED Interrupt is set\n- 0x0 (NOTSET): RED Interrupt is not set"]
        #[inline(always)]
        pub fn red(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Cqis_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Cqis_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Task cleared interrupt\nThis status bit is asserted (if CQISE.TCL_STE=1) when a\ntask clear operation is completed by CQE. The completed\ntask clear operation is either an individual task clear (by\nwriting CQTCLR) or clearing of all tasks (by writing CQCTL).\nA value of 1 clears this status bit.\nValues:\n- 0x1 (SET): TCL Interrupt is set\n- 0x0 (NOTSET): TCL Interrupt is not set"]
        #[inline(always)]
        pub fn tcl(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Cqis_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Cqis_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn gce(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cqis_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Cqis_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn icce(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Cqis_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Cqis_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for Cqis {
        #[inline(always)]
        fn default() -> Cqis {
            <crate::RegValueT<Cqis_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqise_SPEC;
    impl crate::sealed::RegSpec for Cqise_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Interrupt Status Enable register"]
    pub type Cqise = crate::RegValueT<Cqise_SPEC>;

    impl Cqise {
        #[doc = "Halt complete interrupt status enable\nValues:\n- 0x1 (INT_STS_ENABLE): CQIS.HAC is set when its\ninterrupt condition is active\n- 0x0 (INT_STS_DISABLE): CQIS.HAC is disabled"]
        #[inline(always)]
        pub fn hac_ste(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Cqise_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Cqise_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Task complete interrupt status enable\nValues:\n- 0x1 (INT_STS_ENABLE): CQIS.TCC is set when its\ninterrupt condition is active\n- 0x0 (INT_STS_DISABLE): CQIS.TCC is disabled"]
        #[inline(always)]
        pub fn tcc_ste(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Cqise_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Cqise_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response error detected interrupt status enable\nValues:\n- 0x1 (INT_STS_ENABLE): CQIS.RED is set when its\ninterrupt condition is active\n- 0x0 (INT_STS_DISABLE): CQIS.RED is disabled"]
        #[inline(always)]
        pub fn red_ste(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Cqise_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Cqise_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Task cleared interrupt status enable\nValues:\n- 0x1 (INT_STS_ENABLE): CQIS.TCL is set when its\ninterrupt condition is active\n- 0x0 (INT_STS_DISABLE): CQIS.TCL is disabled"]
        #[inline(always)]
        pub fn tcl_ste(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Cqise_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Cqise_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "General Crypto Error interrupt status enable\nValues:\n- 0x1 (INT_STS_ENABLE): CQIS.GCE is set when its\ninterrupt condition is active\n- 0x0 (INT_STS_DISABLE): CQIS.GCE is disabled                                Bit only available if DWC_MSHC_CRYPTO_SUPPORT = 1"]
        #[inline(always)]
        pub fn gce_ste(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cqise_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,Cqise_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Invalid Crypto Configuration Error interrupt status enable\nValues:\n- 0x1 (INT_STS_ENABLE): CQIS.ICCE is set when its\ninterrupt condition is active\n- 0x0 (INT_STS_DISABLE): CQIS.ICCE is disabled                                Bit only available if DWC_MSHC_CRYPTO_SUPPORT = 1"]
        #[inline(always)]
        pub fn icce_ste(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Cqise_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,Cqise_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqise {
        #[inline(always)]
        fn default() -> Cqise {
            <crate::RegValueT<Cqise_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqisge_SPEC;
    impl crate::sealed::RegSpec for Cqisge_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Interrupt signal enable register"]
    pub type Cqisge = crate::RegValueT<Cqisge_SPEC>;

    impl Cqisge {
        #[doc = "Halt complete interrupt signal enable\nValues:\n- 0x1 (INT_SIG_ENABLE): CQIS.HAC interrupt signal\ngeneration is active\n- 0x0 (INT_SIG_DISABLE): CQIS.HAC interrupt signal\ngeneration is disabled"]
        #[inline(always)]
        pub fn hac_sge(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Cqisge_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Cqisge_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Task complete interrupt signal enable\nValues:\n- 0x1 (INT_SIG_ENABLE): CQIS.TCC interrupt signal\ngeneration is active\n- 0x0 (INT_SIG_DISABLE): CQIS.TCC interrupt signal\ngeneration is disabled"]
        #[inline(always)]
        pub fn tcc_sge(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Cqisge_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Cqisge_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Response error detected interrupt signal enable\nValues:\n- 0x1 (INT_SIG_ENABLE): CQIS.RED interrupt signal\ngeneration is active\n- 0x0 (INT_SIG_DISABLE): CQIS.RED interrupt signal\ngeneration is disabled"]
        #[inline(always)]
        pub fn red_sge(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Cqisge_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Cqisge_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Task cleared interrupt signal enable\nValues:\n- 0x1 (INT_SIG_ENABLE): CQIS.TCL interrupt signal\ngeneration is active\n- 0x0 (INT_SIG_DISABLE): CQIS.TCL interrupt signal\ngeneration is disabled"]
        #[inline(always)]
        pub fn tcl_sge(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Cqisge_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Cqisge_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "General Crypto Error interrupt signal enable\nValues:\n- 0x1 (INT_SIG_ENABLE): CQIS.GCE interrupt signal\ngeneration is active\n- 0x0 (INT_SIG_DISABLE): CQIS.GCE interrupt signal\ngeneration is disabled                                                               Bit only available if DWC_MSHC_CRYPTO_SUPPORT = 1"]
        #[inline(always)]
        pub fn gce_sge(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cqisge_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,Cqisge_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Invalid Crypto Configuration Error interrupt signal enable\nValues:\n- 0x1 (INT_SIG_ENABLE): CQIS.ICCE interrupt signal\ngeneration is active\n- 0x0 (INT_SIG_DISABLE): CQIS.ICCE interrupt signal\ngeneration is disabled                                                                Bit only available if DWC_MSHC_CRYPTO_SUPPORT = 1"]
        #[inline(always)]
        pub fn icce_sge(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Cqisge_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,Cqisge_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqisge {
        #[inline(always)]
        fn default() -> Cqisge {
            <crate::RegValueT<Cqisge_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqic_SPEC;
    impl crate::sealed::RegSpec for Cqic_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Interrupt Coalescing register"]
    pub type Cqic = crate::RegValueT<Cqic_SPEC>;

    impl Cqic {
        #[doc = "Interrupt Coalescing Timeout Value\nSoftware uses this field to configure the maximum time\nallowed between the completion of a task on the bus and the\ngeneration of an interrupt.\nTimer Operation: The timer is reset by software during the\ninterrupt service routine. It starts running when the first data\ntransfer task with INT=0 is completed, after the timer was\nreset. When the timer reaches the value configured in\nICTOVAL field, it generates an interrupt and stops.\nThe timer\'s unit is equal to 1024 clock periods of the clock\nwhose frequency is specified in the Internal Timer Clock\nFrequency field CQCAP register.\n- 0x0: Timer is disabled. Timeout-based interrupt is not\ngenerated\n- 0x1: Timeout on 01x1024 cycles of timer clock frequency\n- 0x2: Timeout on 02x1024 cycles of timer clock frequency\n- ........\n- 0x7f: Timeout on 127x1024 cycles of timer clock\nfrequency\nIn order to write to this field, the TOUT_VAL_WEN bit must\nbe set at the same write operation."]
        #[inline(always)]
        pub fn tout_val(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, Cqic_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,Cqic_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "When software writes 1 to this bit, the value TOUT_VAL is\nupdated with the contents written on the same cycle.\nValues:\n- 0x1 (WEN_SET): Sets TOUT_VAL_WEN\n- 0x0 (WEN_CLR): clears TOUT_VAL_WEN"]
        #[inline(always)]
        pub fn tout_val_wen(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Cqic_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<7, 1, 0, Cqic_SPEC, crate::common::W>::from_register(
                self, 0,
            )
        }

        #[doc = "Interrupt Coalescing Counter Threshold filed\nSoftware uses this field to configure the number of task\ncompletions (only tasks with INT=0 in the Task Descriptor),\nwhich are required in order to generate an interrupt.\nCounter Operation: As data transfer tasks with INT=0\ncomplete, they are counted by CQE. The counter is reset by\nsoftware during the interrupt service routine. The counter\nstops counting when it reaches the value configured in\nINTC_TH, and generates interrupt.\n- 0x0: Interrupt coalescing feature disabled\n- 0x1: Interrupt coalescing interrupt generated after 1 task\nwhen INT=0 completes\n- 0x2: Interrupt coalescing interrupt generated after 2 tasks\nwhen INT=0 completes\n- ........\n- 0x1f: Interrupt coalescing interrupt generated after 31\ntasks when INT=0 completes\nTo write to this field, the INTC_TH_WEN bit must be set\nduring the same write operation."]
        #[inline(always)]
        pub fn intc_th(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Cqic_SPEC, crate::common::W>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,Cqic_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Interrupt Coalescing Counter Threshold Write Enable\nWhen software writes 1 to this bit, the value INTC_TH is\nupdated with the contents written on the same cycle.\nValues:\n- 0x1 (WEN_SET): Sets INTC_TH_WEN\n- 0x0 (WEN_CLR): Clears INTC_TH_WEN"]
        #[inline(always)]
        pub fn intc_th_wen(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, Cqic_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<15, 1, 0, Cqic_SPEC, crate::common::W>::from_register(
                self, 0,
            )
        }

        #[doc = "Counter and Timer Reset\nWhen host driver writes 1, the interrupt coalescing timer and\ncounter are reset.\nValues:\n- 0x1 (ASSERT_INTC_RESET): Interrupt coalescing timer\nand counter are reset\n- 0x0 (NO_EFFECT): No Effect"]
        #[inline(always)]
        pub fn intc_rst(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Cqic_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<16, 1, 0, Cqic_SPEC, crate::common::W>::from_register(
                self, 0,
            )
        }

        #[doc = "Interrupt Coalescing Status Bit\nThis bit indicates to the software whether any tasks (with\nINT=0) have completed and counted towards interrupt\ncoalescing (that is, this is set if and only if INTC counter > 0).\nValues:\n- 0x1 (INTC_ATLEAST1_COMP): At least one INT0 task\ncompletion has been counted (INTC counter > 0)\n- 0x0 (INTC_NO_TASK_COMP): INT0 Task completions\nhave not occurred since last counter reset (INTC counter\n== 0)"]
        #[inline(always)]
        pub fn intc_stat(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, Cqic_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<20, 1, 0, Cqic_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Interrupt Coalescing Enable Bit\nValues:\n- 0x1 (ENABLE_INT_COALESCING): Interrupt coalescing\nmechanism is active. Interrupts are counted and timed,\nand coalesced interrupts are generated\n- 0x0 (DISABLE_INT_COALESCING): Interrupt coalescing\nmechanism is disabled (Default)."]
        #[inline(always)]
        pub fn intc_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Cqic_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Cqic_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqic {
        #[inline(always)]
        fn default() -> Cqic {
            <crate::RegValueT<Cqic_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqtdlba_SPEC;
    impl crate::sealed::RegSpec for Cqtdlba_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing Task Descriptor List Base Address register"]
    pub type Cqtdlba = crate::RegValueT<Cqtdlba_SPEC>;

    impl Cqtdlba {
        #[doc = "This register stores the LSB bits (31:0) of the byte address of\nthe head of the Task Descriptor List in system memory.\nThe size of the task descriptor list is 32 * (Task Descriptor\nsize + Transfer Descriptor size) as configured by the host\ndriver. This address is set on 1 KB boundary. The lower 10\nbits of this register are set to 0 by the software and are\nignored by CQE."]
        #[inline(always)]
        pub fn tdlba(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cqtdlba_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqtdlba_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqtdlba {
        #[inline(always)]
        fn default() -> Cqtdlba {
            <crate::RegValueT<Cqtdlba_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqtdbr_SPEC;
    impl crate::sealed::RegSpec for Cqtdbr_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing DoorBell register"]
    pub type Cqtdbr = crate::RegValueT<Cqtdbr_SPEC>;

    impl Cqtdbr {
        #[doc = "The software configures TDLBA and TDLBAU, and enable\nCQE in CQCFG before using this register.\nWriting 1 to bit n of this register triggers CQE to start\nprocessing the task encoded in slot n of the TDL. Writing 0\nby the software does not have any impact on the hardware,\nand does not change the value of the register bit.\nCQE always processes tasks according to the order\nsubmitted to the list by CQTDBR write transactions. CQE\nprocesses Data Transfer tasks by reading the Task\nDescriptor and sending QUEUED_TASK_PARAMS (CMD44)\nand QUEUED_TASK_ADDRESS (CMD45) commands to\nthe device. CQE processes DCMD tasks (in slot #31, when\nenabled) by reading the Task Descriptor, and generating the\ncommand encoded by its index and argument.\nThe corresponding bit is cleared to 0 by CQE in one of the\nfollowing events:\n- A task execution is completed (with success or error).\n- The task is cleared using CQTCLR register.\n- All tasks are cleared using CQCTL register.\n- CQE is disabled using CQCFG register.\nSoftware may initiate multiple tasks at the same time (batch\nsubmission) by writing 1 to multiple bits of this register in the\nsame transaction. In the case of batch submission, CQE\nprocesses the tasks in order of the task index, starting with\nthe lowest index. If one or more tasks in the batch are\nmarked with QBR, the ordering of execution is based on said\nprocessing order."]
        #[inline(always)]
        pub fn dbr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cqtdbr_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqtdbr_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqtdbr {
        #[inline(always)]
        fn default() -> Cqtdbr {
            <crate::RegValueT<Cqtdbr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqtcn_SPEC;
    impl crate::sealed::RegSpec for Cqtcn_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing TaskClear Notification register"]
    pub type Cqtcn = crate::RegValueT<Cqtcn_SPEC>;

    impl Cqtcn {
        #[doc = "Task Completion Notification\nEach of the 32 bits are bit mapped to the 32 tasks.\n- Bit-N(1): Task-N has completed execution (with success\nor errors)\n- Bit-N(0): Task-N has not completed, could be pending or\nnot submitted.\nOn task completion, software may read this register to know\ntasks that have completed. After reading this register,\nsoftware may clear the relevant bit fields by writing 1 to the\ncorresponding bits."]
        #[inline(always)]
        pub fn tcn(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cqtcn_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqtcn_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqtcn {
        #[inline(always)]
        fn default() -> Cqtcn {
            <crate::RegValueT<Cqtcn_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqdqs_SPEC;
    impl crate::sealed::RegSpec for Cqdqs_SPEC {
        type DataType = u32;
    }

    #[doc = "Device queue status register"]
    pub type Cqdqs = crate::RegValueT<Cqdqs_SPEC>;

    impl Cqdqs {
        #[doc = "Device Queue Status\nEach of the 32 bits are bit mapped to the 32 tasks.\n- Bit-N(1): Device has marked task N as ready for\nexecution\n- Bit-N(0): Task-N is not ready for execution. This task\ncould be pending in device or not submitted.\nHost controller updates this register with response of the\nDevice Queue Status command."]
        #[inline(always)]
        pub fn dqs(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cqdqs_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqdqs_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqdqs {
        #[inline(always)]
        fn default() -> Cqdqs {
            <crate::RegValueT<Cqdqs_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqdpt_SPEC;
    impl crate::sealed::RegSpec for Cqdpt_SPEC {
        type DataType = u32;
    }

    #[doc = "Device pending tasks register"]
    pub type Cqdpt = crate::RegValueT<Cqdpt_SPEC>;

    impl Cqdpt {
        #[doc = "Device-Pending Tasks\nEach of the 32 bits are bit mapped to the 32 tasks.\n- Bit-N(1): Task-N has been successfully queued into the\ndevice and is awaiting execution\n- Bit-N(0): Task-N is not yet queued.\nBit n of this register is set if and only if\nQUEUED_TASK_PARAMS (CMD44) and\nQUEUED_TASK_ADDRESS (CMD45) were sent for this\nspecific task and if this task has not been executed.\nThe controller sets this bit after receiving a successful\nresponse for CMD45. CQE clears this bit after the task has\ncompleted execution.\nSoftware reads this register in the task-discard procedure to\ndetermine if the task is queued in the device."]
        #[inline(always)]
        pub fn dpt(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cqdpt_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqdpt_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqdpt {
        #[inline(always)]
        fn default() -> Cqdpt {
            <crate::RegValueT<Cqdpt_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqtclr_SPEC;
    impl crate::sealed::RegSpec for Cqtclr_SPEC {
        type DataType = u32;
    }

    #[doc = "Command Queuing DoorBell register"]
    pub type Cqtclr = crate::RegValueT<Cqtclr_SPEC>;

    impl Cqtclr {
        #[doc = "Writing 1 to bit n of this register orders CQE to clear a task\nthat the software has previously issued.\nThis bit can only be written when CQE is in Halt state as\nindicated in CQCFG register Halt bit. When software writes 1\nto a bit in this register, CQE updates the value to 1, and\nstarts clearing the data structures related to the task. CQE\nclears the bit fields (sets a value of 0) in CQTCLR and in\nCQTDBR once the clear operation is complete. Software\nmust poll on the CQTCLR until it is cleared to verify that a\nclear operation was done."]
        #[inline(always)]
        pub fn tclr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cqtclr_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqtclr_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqtclr {
        #[inline(always)]
        fn default() -> Cqtclr {
            <crate::RegValueT<Cqtclr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqssc1_SPEC;
    impl crate::sealed::RegSpec for Cqssc1_SPEC {
        type DataType = u32;
    }

    #[doc = "CQ Send Status Configuration 1 register"]
    pub type Cqssc1 = crate::RegValueT<Cqssc1_SPEC>;

    impl Cqssc1 {
        #[doc = "This field configures the polling period to be used when\nusing periodic SEND_QUEUE_STATUS (CMD13) polling.\nPeriodic polling is used when tasks are pending in the\ndevice, but no data transfer is in progress. When a\nSEND_QUEUE_STATUS response indicates that no task is\nready for execution, CQE counts the configured time until it\nissues the next SEND_QUEUE_STATUS.\nTimer units are clock periods of the clock whose frequency is\nspecified in the Internal Timer Clock Frequency field CQCAP\nregister. The minimum value is 0001h (1 clock period) and\nthe maximum value is FFFFh (65535 clock periods).\nFor example, a CQCAP field value of 0 indicates a 19.2 MHz\nclock frequency (period = 52.08 ns). If the setting in\nCQSSC1.CIT is 1000h, the calculated polling period is\n4096*52.08 ns= 213.33 ns.\nShould be programmed only when CQCFG.CQ_EN is \'0\'."]
        #[inline(always)]
        pub fn sqscmd_idle_tmr(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Cqssc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Cqssc1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This field indicates when SQS CMD is sent while data\ntransfer is in progress.\nA value of \'n\' indicates that CQE sends status command on\nthe CMD line, during the transfer of data block BLOCK_CNTn,\non the data lines, where BLOCK_CNT is the number of\nblocks in the current transaction.\n- 0x0: SEND_QUEUE_STATUS (CMD13) command is not\nsent during the transaction. Instead, it is sent only when\nthe data lines are idle.\n- 0x1: SEND_QUEUE_STATUS command is to be sent\nduring the last block of the transaction.\n- 0x2: SEND_QUEUE_STATUS command when last 2\nblocks are pending.\n- 0x3: SEND_QUEUE_STATUS command when last 3\nblocks are pending.\n- ........\n- 0xf: SEND_QUEUE_STATUS command when last 15\nblocks are pending.\nShould be programmed only when CQCFG.CQ_EN is \'0\'"]
        #[inline(always)]
        pub fn sqscmd_blk_cnt(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Cqssc1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Cqssc1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqssc1 {
        #[inline(always)]
        fn default() -> Cqssc1 {
            <crate::RegValueT<Cqssc1_SPEC> as RegisterValue<_>>::new(69632)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqssc2_SPEC;
    impl crate::sealed::RegSpec for Cqssc2_SPEC {
        type DataType = u32;
    }

    #[doc = "CQ Send Status Configuration 2 register"]
    pub type Cqssc2 = crate::RegValueT<Cqssc2_SPEC>;

    impl Cqssc2 {
        #[doc = "This field provides CQE with the contents of the 16-bit RCA\nfield in SEND_QUEUE_STATUS (CMD13) command\nargument.\nCQE copies this field to bits 31:16 of the argument when\ntransmitting SEND_ QUEUE_STATUS (CMD13) command."]
        #[inline(always)]
        pub fn sqscmd_rca(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Cqssc2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Cqssc2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqssc2 {
        #[inline(always)]
        fn default() -> Cqssc2 {
            <crate::RegValueT<Cqssc2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqcrdct_SPEC;
    impl crate::sealed::RegSpec for Cqcrdct_SPEC {
        type DataType = u32;
    }

    #[doc = "Command response for direct command register"]
    pub type Cqcrdct = crate::RegValueT<Cqcrdct_SPEC>;

    impl Cqcrdct {
        #[doc = "This register contains the response of the command\ngenerated by the last direct command (DCMD) task that was\nsent.\nContents of this register are valid only after bit 31 of\nCQTDBR register is cleared by the controller."]
        #[inline(always)]
        pub fn dcmd_resp(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cqcrdct_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqcrdct_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqcrdct {
        #[inline(always)]
        fn default() -> Cqcrdct {
            <crate::RegValueT<Cqcrdct_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqrmem_SPEC;
    impl crate::sealed::RegSpec for Cqrmem_SPEC {
        type DataType = u32;
    }

    #[doc = "Command response mode error mask register"]
    pub type Cqrmem = crate::RegValueT<Cqrmem_SPEC>;

    impl Cqrmem {
        #[doc = "The bits of this field are bit mapped to the device response.\nThis bit is used as an interrupt mask on the device status\nfiled that is received in R1/R1b responses.\n- 1: When a R1/R1b response is received, with a bit i in the\ndevice status set, a RED interrupt is generated.\n- 0: When a R1/R1b response is received, bit i in the device\nstatus is ignored.\nThe reset value of this register is set to trigger an interrupt on\nall \'Error\' type bits in the device status.\nNote: Responses to CMD13 (SQS) encode the QSR so that\nthey are ignored by this logic."]
        #[inline(always)]
        pub fn resp_err_mask(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cqrmem_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqrmem_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqrmem {
        #[inline(always)]
        fn default() -> Cqrmem {
            <crate::RegValueT<Cqrmem_SPEC> as RegisterValue<_>>::new(4260995200)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqterri_SPEC;
    impl crate::sealed::RegSpec for Cqterri_SPEC {
        type DataType = u32;
    }

    #[doc = "CQ Task Error Information register"]
    pub type Cqterri = crate::RegValueT<Cqterri_SPEC>;

    impl Cqterri {
        #[doc = "This field captures the index of the command that was\nexecuted on the command line when the error occurred."]
        #[inline(always)]
        pub fn resp_err_cmd_indx(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Cqterri_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Cqterri_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This field captures the ID of the task which was executed on\nthe command line when the error occurred."]
        #[inline(always)]
        pub fn resp_err_taskid(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, Cqterri_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,Cqterri_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit is updated when an error is detected while a\ncommand transaction was in progress.\nValues:\n- 0x1 (SET): Response-related error is detected. Check\ncontents of RESP_ERR_TASKID and\nRESP_ERR_CMD_INDX fields\n- 0x0 (NOT_SET): Ignore contents of RESP_ERR_TASKID\nand RESP_ERR_CMD_INDX"]
        #[inline(always)]
        pub fn resp_err_fields_valid(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, Cqterri_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<15,1,0,Cqterri_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This field captures the index of the command that was\nexecuted and whose data transfer has errors."]
        #[inline(always)]
        pub fn trans_err_cmd_indx(
            self,
        ) -> crate::common::RegisterField<16, 0x3f, 1, 0, u8, u8, Cqterri_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x3f,1,0,u8,u8,Cqterri_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This field captures the ID of the task that was executed and\nwhose data transfer has errors."]
        #[inline(always)]
        pub fn trans_err_taskid(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, Cqterri_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,Cqterri_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "This bit is updated when an error is detected while a data\ntransfer transaction was in progress.\nValues:\n- 0x1 (SET): data transfer related error detected. Check\ncontents of TRANS_ERR_TASKID and\nTRANS_ERR_CMD_INDX fields\n- 0x0 (NOT_SET): Ignore contents of\nTRANS_ERR_TASKID and TRANS_ERR_CMD_INDX"]
        #[inline(always)]
        pub fn trans_err_fields_valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Cqterri_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,Cqterri_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqterri {
        #[inline(always)]
        fn default() -> Cqterri {
            <crate::RegValueT<Cqterri_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqcri_SPEC;
    impl crate::sealed::RegSpec for Cqcri_SPEC {
        type DataType = u32;
    }

    #[doc = "CQ Command response index"]
    pub type Cqcri = crate::RegValueT<Cqcri_SPEC>;

    impl Cqcri {
        #[doc = "Last Command Response index\nThis field stores the index of the last received command\nresponse. Controller updates the value every time a\ncommand response is received."]
        #[inline(always)]
        pub fn cmd_resp_indx(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Cqcri_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Cqcri_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cqcri {
        #[inline(always)]
        fn default() -> Cqcri {
            <crate::RegValueT<Cqcri_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cqcra_SPEC;
    impl crate::sealed::RegSpec for Cqcra_SPEC {
        type DataType = u32;
    }

    #[doc = "CQ Command response argument register"]
    pub type Cqcra = crate::RegValueT<Cqcra_SPEC>;

    impl Cqcra {
        #[doc = "Last Command Response argument\nThis field stores the argument of the last received command\nresponse. Controller updates the value every time a\ncommand response is received."]
        #[inline(always)]
        pub fn cmd_resp_arg(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Cqcra_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Cqcra_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Cqcra {
        #[inline(always)]
        fn default() -> Cqcra {
            <crate::RegValueT<Cqcra_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MshcVerIdR_SPEC;
    impl crate::sealed::RegSpec for MshcVerIdR_SPEC {
        type DataType = u32;
    }

    #[doc = "MSHC version"]
    pub type MshcVerIdR = crate::RegValueT<MshcVerIdR_SPEC>;

    impl MshcVerIdR {
        #[doc = "Current release number\nThis field indicates the Synopsys DesignWare Cores\nDWC_mshc/DWC_mshc_lite current release number that is\nread by an application.\nFor example, release number \'1.60a\' is represented in\nASCII as 0x313630. Lower 8 bits read from this register can\nbe ignored by the application.\nAn application reading this register in conjunction with the\nMSHC_VER_TYPE_R register, gathers details of the current\nrelease."]
        #[inline(always)]
        pub fn mshc_ver_id(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            MshcVerIdR_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MshcVerIdR_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MshcVerIdR {
        #[inline(always)]
        fn default() -> MshcVerIdR {
            <crate::RegValueT<MshcVerIdR_SPEC> as RegisterValue<_>>::new(825700394)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MshcVerTypeR_SPEC;
    impl crate::sealed::RegSpec for MshcVerTypeR_SPEC {
        type DataType = u32;
    }

    #[doc = "MSHC version type"]
    pub type MshcVerTypeR = crate::RegValueT<MshcVerTypeR_SPEC>;

    impl MshcVerTypeR {
        #[doc = "Current release type\nThis field indicates the Synopsys DesignWare Cores\nDWC_mshc/DWC_mshc_lite current release type that is\nread by an application.\nFor example, release type is \'ga\' is represented in ASCII as\n0x6761. Lower 16 bits read from this register can be ignored\nby the application.\nAn application reading this register in conjunction with the\nMSHC_VER_ID_R register, gathers details of the current\nrelease."]
        #[inline(always)]
        pub fn mshc_ver_type(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            MshcVerTypeR_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MshcVerTypeR_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MshcVerTypeR {
        #[inline(always)]
        fn default() -> MshcVerTypeR {
            <crate::RegValueT<MshcVerTypeR_SPEC> as RegisterValue<_>>::new(1734421034)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MshcCtrlR_SPEC;
    impl crate::sealed::RegSpec for MshcCtrlR_SPEC {
        type DataType = u8;
    }

    #[doc = "MSHC Control register"]
    pub type MshcCtrlR = crate::RegValueT<MshcCtrlR_SPEC>;

    impl MshcCtrlR {
        #[doc = "Command conflict check\nThis bit enables command conflict check.\nNote: DWC_mshc controller monitors the CMD line\nwhenever a command is issued and checks whether the\nvalue driven on sd_cmd_out matches the value on\nsd_cmd_in at next subsequent edge of cclk_tx to determine\ncommand conflict error. This bit is cleared only if the feed\nback delay (including IO Pad delay) is more than\n(t_card_clk_period - t_setup), where t_setup is the setup\ntime of a flop in DWC_mshc. The I/O pad delay is consistent\nacross CMD and DATA lines, and it is within the value:\n(2*t_card_clk_period - t_setup)\nValues:\n- 0x0 (DISABLE_CMD_CONFLICT_CHK): Disable\ncommand conflict check\n- 0x1 (CMD_CONFLICT_CHK_LAT1): Check for command\nconflict after 1 card clock cycle"]
        #[inline(always)]
        pub fn cmd_conflict_check(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MshcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,MshcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Internal clock gating disable control\nThis bit must be used to disable IP\'s internal clock gating\nwhen required. when disabled clocks are not gated. Clocks\nto the core (except hclk) must be stopped when\nprogramming this bit.\nValues:\n- 0x0 (ENABLE): Internal clock gates are active and clock\ngating is controlled internally\n- 0x1 (DISABLE): Internal clock gating is disabled, clocks\nare not gated internally"]
        #[inline(always)]
        pub fn sw_cg_dis(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MshcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MshcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MshcCtrlR {
        #[inline(always)]
        fn default() -> MshcCtrlR {
            <crate::RegValueT<MshcCtrlR_SPEC> as RegisterValue<_>>::new(1)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MbiuCtrlR_SPEC;
    impl crate::sealed::RegSpec for MbiuCtrlR_SPEC {
        type DataType = u8;
    }

    #[doc = "MBIU Control register"]
    pub type MbiuCtrlR = crate::RegValueT<MbiuCtrlR_SPEC>;

    impl MbiuCtrlR {
        #[doc = "Undefined INCR Burst\nControls generation of undefined length INCR transfer on\nMaster interface.\nValues:\n- 0x0 (FALSE): Undefined INCR type burst is the least\npreferred burst on AHB Master I/F\n- 0x1 (TRUE): Undefined INCR type burst is the most\npreferred burst on AHB Master I/F"]
        #[inline(always)]
        pub fn undefl_incr_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MbiuCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,MbiuCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "INCR4 Burst\nControls generation of INCR4 transfers on Master interface.\nValues:\n- 0x0 (FALSE): AHB INCR4 burst type is not generated on\nMaster I/F\n- 0x1 (TRUE): AHB INCR4 burst type can be generated on\nMaster I/F"]
        #[inline(always)]
        pub fn burst_incr4_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MbiuCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MbiuCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "INCR8 Burst\nControls generation of INCR8 transfers on Master interface.\nValues:\n- 0x0 (FALSE): AHB INCR8 burst type is not generated on\nMaster I/F\n- 0x1 (TRUE): AHB INCR8 burst type can be generated on\nMaster I/F"]
        #[inline(always)]
        pub fn burst_incr8_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MbiuCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,MbiuCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "INCR16 Burst\nControls generation of INCR16 transfers on Master\ninterface.\nValues:\n- 0x0 (FALSE): AHB INCR16 burst type is not generated on\nMaster I/F\n- 0x1 (TRUE): AHB INCR16 burst type can be generated\non Master I/F"]
        #[inline(always)]
        pub fn burst_incr16_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MbiuCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MbiuCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MbiuCtrlR {
        #[inline(always)]
        fn default() -> MbiuCtrlR {
            <crate::RegValueT<MbiuCtrlR_SPEC> as RegisterValue<_>>::new(1)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct EmmcCtrlR_SPEC;
    impl crate::sealed::RegSpec for EmmcCtrlR_SPEC {
        type DataType = u16;
    }

    #[doc = "eMMC Control register"]
    pub type EmmcCtrlR = crate::RegValueT<EmmcCtrlR_SPEC>;

    impl EmmcCtrlR {
        #[doc = "eMMC Card present\nThis bit indicates the type of card connected. An application\nprogram this bit based on the card connected to SDHC.\nValues:\n- 0x1 (EMMC_CARD): Card connected to SDHC is an\neMMC card\n- 0x0 (NON_EMMC_CARD): Card connected to SDHC is\na non-eMMC card"]
        #[inline(always)]
        pub fn card_is_emmc(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, EmmcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,EmmcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Disable Data CRC Check\nThis bit controls masking of CRC16 error for Card Write in\neMMC mode. This is useful in bus testing (CMD19) for an\neMMC device. In bus testing, an eMMC card does not send\nCRC status for a block, which may generate CRC error. This\nCRC error can be masked using this bit during bus testing.\nValues:\n- 0x1 (DISABLE): DATA CRC check is disabled\n- 0x0 (ENABLE): DATA CRC check is enabled"]
        #[inline(always)]
        pub fn disable_data_crc_chk(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, EmmcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,EmmcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "EMMC Device Reset signal control.\nThis register field controls the card_emmc_reset_n output of SDHC\nValues:\n- 0x1 (RST_DEASSERT): Reset to eMMC device is\ndeasserted\n- 0x0 (RST_ASSERT): Reset to eMMC device asserted\n(active low)"]
        #[inline(always)]
        pub fn emmc_rst_n(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, EmmcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,EmmcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Output Enable (OE) control for EMMC Device Reset signal (card_emmc_reset_n).\nValues:\n- 0x1 (ENABLE): OE for card_emmc_reset_n is 1\n- 0x0 (DISABLE): OE for card_emmc_reset_n is 0"]
        #[inline(always)]
        pub fn emmc_rst_n_oe(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, EmmcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,EmmcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Scheduler algorithm selected for execution\nThis bit selects the Algorithm used for selecting one of the\nmany ready tasks for execution.\nValues:\n- 0x0 (PRI_REORDER_PLUS_FCFS): Priority based\nreordering with FCFS to resolve equal priority tasks\n- 0x1 (FCFS_ONLY): First come First serve, in the order of\nDBR rings"]
        #[inline(always)]
        pub fn cqe_algo_sel(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, EmmcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,EmmcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable or Disable CQE\'s PREFETCH feature\nThis field allows Software to disable CQE\'s data prefetch\nfeature when set to 1.\nValues:\n- 0x0 (PREFETCH_ENABLE): CQE can Prefetch data for\nsucessive WRITE transfers and pipeline sucessive READ\ntransfers\n- 0x1 (PREFETCH_DISABLE): Prefetch for WRITE and\nPipeline for READ are disabled"]
        #[inline(always)]
        pub fn cqe_prefetch_disable(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, EmmcCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,EmmcCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for EmmcCtrlR {
        #[inline(always)]
        fn default() -> EmmcCtrlR {
            <crate::RegValueT<EmmcCtrlR_SPEC> as RegisterValue<_>>::new(12)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BootCtrlR_SPEC;
    impl crate::sealed::RegSpec for BootCtrlR_SPEC {
        type DataType = u16;
    }

    #[doc = "eMMC Boot Control register"]
    pub type BootCtrlR = crate::RegValueT<BootCtrlR_SPEC>;

    impl BootCtrlR {
        #[doc = "Mandatory Boot Enable\nThis bit is used to initiate the mandatory boot operation. The\napplication sets this bit along with VALIDATE_BOOT bit.\nWriting 0 is ignored. The SDHC clears this bit after the\nboot transfer is completed or terminated.\nValues:\n- 0x1 (MAN_BOOT_EN): Mandatory boot enable\n- 0x0 (MAN_BOOT_DIS): Mandatory boot disable"]
        #[inline(always)]
        pub fn man_boot_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, BootCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,BootCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Validate Mandatory Boot Enable bit\nThis bit is used to validate the MAN_BOOT_EN bit.\nValues:\n- 0x1 (TRUE): Validate Mandatory boot enable bit\n- 0x0 (FALSE): Ignore Mandatory boot Enable bit"]
        #[inline(always)]
        pub fn validate_boot(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, BootCtrlR_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<7,1,0,BootCtrlR_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Boot Acknowledge Enable\nWhen this bit set, SDHC checks for boot acknowledge\nstart pattern of 0-1-0 during boot operation. This bit is\napplicable for both mandatory and alternate boot mode.\nValues:\n- 0x1 (TRUE): Boot Ack enable\n- 0x0 (FALSE): Boot Ack disable"]
        #[inline(always)]
        pub fn boot_ack_enable(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, BootCtrlR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,BootCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn boot_tout_cnt(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, BootCtrlR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,BootCtrlR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for BootCtrlR {
        #[inline(always)]
        fn default() -> BootCtrlR {
            <crate::RegValueT<BootCtrlR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GpInR_SPEC;
    impl crate::sealed::RegSpec for GpInR_SPEC {
        type DataType = u32;
    }

    #[doc = "General Purpose Input register"]
    pub type GpInR = crate::RegValueT<GpInR_SPEC>;

    impl GpInR {
        #[doc = "It reflects the value of gp_in ports.\nNOT USED - ALWAYS READS 0"]
        #[inline(always)]
        pub fn gp_in(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, GpInR_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0, 1, 0, GpInR_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }
    }
    impl ::core::default::Default for GpInR {
        #[inline(always)]
        fn default() -> GpInR {
            <crate::RegValueT<GpInR_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GpOutR_SPEC;
    impl crate::sealed::RegSpec for GpOutR_SPEC {
        type DataType = u32;
    }

    #[doc = "General Purpose Output register"]
    pub type GpOutR = crate::RegValueT<GpOutR_SPEC>;

    impl GpOutR {
        #[doc = "0: Force card_detect_n input to 0\n1:  Normal card_detect_n operation allowing card detection from a device pin"]
        #[inline(always)]
        pub fn card_detect_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, GpOutR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "card_mech_write_prot, despite its name, is an active low signal (per the SD Host Controller Standard spec it is officially called SDWP#).  Consider that in the following:\n0: Force card_mech_write_prot input to 0 internally; this forces write protection to be active\n1: Allow card_mech_write_prot to work normally per the device\'s pin state"]
        #[inline(always)]
        pub fn card_mech_write_prot_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, GpOutR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Active high output enable for the LED output signal (led_ctrl) controlled through HOST_CTRL1_R.LED_CTRL:\n0: disable OE associated with the led_ctrl output\n1: enable OE associated with the led_ctrl output"]
        #[inline(always)]
        pub fn led_ctrl_oe(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, GpOutR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Active high output enable for the card clock output (clk_card) which is gated by CLK_CTRL_R.SD_CLK_EN:\n0: disable OE to the clk_card output\n1: enable OE to the clk_card output"]
        #[inline(always)]
        pub fn card_clock_oe(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, GpOutR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Active high output enable for the card interface power enable output (card_if_pwr_en) controlled through PWR_CTRL_R.SD_BUS_PWR_VDD1:\n0: disable OE to the card_if_pwr_en output\n1: enable OE to the card_if_pwr_en output"]
        #[inline(always)]
        pub fn card_if_pwr_en_oe(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, GpOutR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Active high output enable for the IO voltage selection signal (io_volt_sel) controlled through HOST_CTRL_2.SIGNALING_EN:\n0: disable OE to the io_volt_sel output\n1: enable OE to the io_volt_sel output"]
        #[inline(always)]
        pub fn io_volt_sel_oe(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, GpOutR_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn card_clock_out_dly(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, GpOutR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Delay CARD_CLOCK input internally to optimally sample CMD/DAT; set according to interface mode:\n00: SD Default Speed, SD SDR12, eMMC Legacy\n01: SD SDR25, SD SDR50\n10: SD High Speed, eMMC High Speed SDR\n11: SD DDR50, eMMC DDR"]
        #[inline(always)]
        pub fn card_clock_in_dly(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, GpOutR_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,GpOutR_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for GpOutR {
        #[inline(always)]
        fn default() -> GpOutR {
            <crate::RegValueT<GpOutR_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
