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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:51 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"SMIF subsystem (1 SMIF cores, no bridge, 1 cache_block and 1 Q_LPI expander)"]
unsafe impl ::core::marker::Send for super::Smif {}
unsafe impl ::core::marker::Sync for super::Smif {}
impl super::Smif {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "Serial Memory Interface"]
    #[inline(always)]
    pub const fn cache_block(self) -> crate::smif::CacheBlock {
        unsafe {
            crate::smif::_CacheBlock::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(65536usize))
        }
    }

    #[doc = "Serial Memory Interface"]
    #[inline(always)]
    pub const fn core(self) -> crate::smif::Core {
        unsafe { crate::smif::_Core::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(131072usize)) }
    }
}

#[doc = "Serial Memory Interface"]
#[non_exhaustive]
pub struct _CacheBlock;

#[doc = "Serial Memory Interface"]
pub type CacheBlock = &'static _CacheBlock;

unsafe impl ::core::marker::Sync for _CacheBlock {}
impl _CacheBlock {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Hardware Parameter register"]
    #[inline(always)]
    pub const fn hwparams(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Hwparams_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Hwparams_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Control Register"]
    #[inline(always)]
    pub const fn ctrl(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<cache_block::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Non-secure access information"]
    #[inline(always)]
    pub const fn nsec_access(
        &self,
    ) -> &'static crate::common::Reg<cache_block::NsecAccess_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::NsecAccess_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Maintenance control for the entire cache"]
    #[inline(always)]
    pub const fn maint_ctrl_all(
        &self,
    ) -> &'static crate::common::Reg<cache_block::MaintCtrlAll_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<cache_block::MaintCtrlAll_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Maintenance control for individual lines"]
    #[inline(always)]
    pub const fn maint_ctrl_lines(
        &self,
    ) -> &'static crate::common::Reg<cache_block::MaintCtrlLines_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<cache_block::MaintCtrlLines_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Maintenance status for the cache"]
    #[inline(always)]
    pub const fn maint_status(
        &self,
    ) -> &'static crate::common::Reg<cache_block::MaintStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::MaintStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Secure Interrupt Request Status register"]
    #[inline(always)]
    pub const fn secirqstat(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secirqstat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Secirqstat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "Secure Interrupt Status Clear register"]
    #[inline(always)]
    pub const fn secirqsclr(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secirqsclr_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<cache_block::Secirqsclr_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "Secure Interrupt Enable register"]
    #[inline(always)]
    pub const fn secirqen(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secirqen_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<cache_block::Secirqen_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "Secure transfer error information 1"]
    #[inline(always)]
    pub const fn secirqinfo1(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secirqinfo1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Secirqinfo1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "Secure transfer error information 2"]
    #[inline(always)]
    pub const fn secirqinfo2(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secirqinfo2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Secirqinfo2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "Non-secure Interrupt Request Status register"]
    #[inline(always)]
    pub const fn nsecirqstat(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecirqstat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecirqstat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(320usize),
            )
        }
    }

    #[doc = "Non-secure Interrupt Status Clear register"]
    #[inline(always)]
    pub const fn nsecirqsclr(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecirqsclr_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecirqsclr_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(324usize),
            )
        }
    }

    #[doc = "Non-secure Interrupt Enable register"]
    #[inline(always)]
    pub const fn nsecirqen(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecirqen_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecirqen_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(328usize),
            )
        }
    }

    #[doc = "Non-secure transfer error information 1"]
    #[inline(always)]
    pub const fn nsecirqinfo1(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecirqinfo1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecirqinfo1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(332usize),
            )
        }
    }

    #[doc = "Non-secure transfer error information 2"]
    #[inline(always)]
    pub const fn nsecirqinfo2(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecirqinfo2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecirqinfo2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(336usize),
            )
        }
    }

    #[doc = "Secure transfers Hit register"]
    #[inline(always)]
    pub const fn sechit(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Sechit_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Sechit_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(768usize),
            )
        }
    }

    #[doc = "Secure transfers Miss register"]
    #[inline(always)]
    pub const fn secmiss(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secmiss_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Secmiss_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(772usize),
            )
        }
    }

    #[doc = "Secure transfers statistic counters control"]
    #[inline(always)]
    pub const fn secstatctrl(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Secstatctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<cache_block::Secstatctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(776usize),
            )
        }
    }

    #[doc = "Non-secure transfers Hit register"]
    #[inline(always)]
    pub const fn nsechit(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsechit_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Nsechit_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(784usize),
            )
        }
    }

    #[doc = "Non-secure transfers Miss register"]
    #[inline(always)]
    pub const fn nsecmiss(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecmiss_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecmiss_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(788usize),
            )
        }
    }

    #[doc = "Non-secure transfers statistic counters control"]
    #[inline(always)]
    pub const fn nsecstatctrl(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Nsecstatctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<cache_block::Nsecstatctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(792usize),
            )
        }
    }

    #[doc = "Saved Value Register 0 - Secure Hit"]
    #[inline(always)]
    pub const fn pmsvr0(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmsvr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pmsvr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1536usize),
            )
        }
    }

    #[doc = "Saved Value Register 1 - Secure Miss"]
    #[inline(always)]
    pub const fn pmsvr1(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmsvr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pmsvr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1540usize),
            )
        }
    }

    #[doc = "Saved Value Register 2 - Non-secure Hit"]
    #[inline(always)]
    pub const fn pmsvr2(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmsvr2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pmsvr2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1544usize),
            )
        }
    }

    #[doc = "Saved Value Register 3 - Non-secure Miss"]
    #[inline(always)]
    pub const fn pmsvr3(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmsvr3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pmsvr3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1548usize),
            )
        }
    }

    #[doc = "PMU Snapshot Status Register"]
    #[inline(always)]
    pub const fn pmsssr(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmsssr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pmsssr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1664usize),
            )
        }
    }

    #[doc = "PMU Snapshot Capture Register"]
    #[inline(always)]
    pub const fn pmsscr(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmsscr_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<cache_block::Pmsscr_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(1776usize),
            )
        }
    }

    #[doc = "PMU Snapshot Reset Register"]
    #[inline(always)]
    pub const fn pmssrr(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pmssrr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<cache_block::Pmssrr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1780usize),
            )
        }
    }

    #[doc = "Peripheral ID 4"]
    #[inline(always)]
    pub const fn pidr4(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4048usize),
            )
        }
    }

    #[doc = "Peripheral ID 5"]
    #[inline(always)]
    pub const fn pidr5(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr5_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr5_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4052usize),
            )
        }
    }

    #[doc = "Peripheral ID 6"]
    #[inline(always)]
    pub const fn pidr6(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr6_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr6_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4056usize),
            )
        }
    }

    #[doc = "Peripheral ID 7"]
    #[inline(always)]
    pub const fn pidr7(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr7_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr7_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4060usize),
            )
        }
    }

    #[doc = "Peripheral ID 0"]
    #[inline(always)]
    pub const fn pidr0(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4064usize),
            )
        }
    }

    #[doc = "Peripheral ID 1"]
    #[inline(always)]
    pub const fn pidr1(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4068usize),
            )
        }
    }

    #[doc = "Peripheral ID 2"]
    #[inline(always)]
    pub const fn pidr2(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4072usize),
            )
        }
    }

    #[doc = "Peripheral ID 3"]
    #[inline(always)]
    pub const fn pidr3(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Pidr3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Pidr3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4076usize),
            )
        }
    }

    #[doc = "Component ID 0"]
    #[inline(always)]
    pub const fn cidr0(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Cidr0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Cidr0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4080usize),
            )
        }
    }

    #[doc = "Component ID 1"]
    #[inline(always)]
    pub const fn cidr1(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Cidr1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Cidr1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4084usize),
            )
        }
    }

    #[doc = "Component ID 2"]
    #[inline(always)]
    pub const fn cidr2(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Cidr2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Cidr2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4088usize),
            )
        }
    }

    #[doc = "Component ID 3"]
    #[inline(always)]
    pub const fn cidr3(
        &self,
    ) -> &'static crate::common::Reg<cache_block::Cidr3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<cache_block::Cidr3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4092usize),
            )
        }
    }

    #[doc = "MMIO regs for cacheblock (anything other than cache IP related MMIO regs)"]
    #[inline(always)]
    pub const fn mmio(self) -> crate::smif::cache_block::Mmio {
        unsafe {
            crate::smif::cache_block::_Mmio::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "SMIF Cacheblock MPC"]
    #[inline(always)]
    pub const fn cacheblk_ahb(self) -> crate::smif::cache_block::CacheblkAhb {
        unsafe {
            crate::smif::cache_block::_CacheblkAhb::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(16384usize),
            )
        }
    }
}

unsafe impl AsPtr for _CacheBlock {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod cache_block {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hwparams_SPEC;
    impl crate::sealed::RegSpec for Hwparams_SPEC {
        type DataType = u32;
    }

    #[doc = "Hardware Parameter register"]
    pub type Hwparams = crate::RegValueT<Hwparams_SPEC>;

    impl Hwparams {
        #[doc = "The endianness of the module 0 - LE, 1 - BE8, 2 - BE32"]
        #[inline(always)]
        pub fn endianness(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Hwparams_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "XOM supported 1-ON, 0-OFF"]
        #[inline(always)]
        pub fn xom(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "SNAPSHOTTING supported 1-ON, 0-OFF"]
        #[inline(always)]
        pub fn snapshotting(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Cache memory size in address bits. The actual size is this value to the power of 2 (11->2KB,..,16->64KB)"]
        #[inline(always)]
        pub fn cache_mem_size(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Hwparams_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "The cache generates transactions with this ID"]
        #[inline(always)]
        pub fn master_id(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Hwparams_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Value of the input configuration port that controls the function to disable automatic maintenance at enabling the cache"]
        #[inline(always)]
        pub fn dis_cache_en_maint(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Value of the input configuration port that controls the function to disable automatic maintenance at disabling the cache"]
        #[inline(always)]
        pub fn dis_cache_dis_maint(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<25,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Value of the input configuration port that controls the function to disable automatic clean at power down"]
        #[inline(always)]
        pub fn dis_pwr_down_maint(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Value of the input configuration port that controls whether the cache should be enabled automatically after power up"]
        #[inline(always)]
        pub fn power_on_enable(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<27,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Respond with error (1) or RAZ/WI (0) for illegal APB operations. These are transfers that are any of: non-privileged, instruction, unaligned or incomplete write strobes"]
        #[inline(always)]
        pub fn apb_violation_resp(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<30,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Respond with error (1) or RAZ/WI (0) for illegal AHB operations (eg. XOM). Fixed to 0 if XOM render parameter is OFF"]
        #[inline(always)]
        pub fn ahb_violation_resp(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Hwparams_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,Hwparams_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Hwparams {
        #[inline(always)]
        fn default() -> Hwparams {
            <crate::RegValueT<Hwparams_SPEC> as RegisterValue<_>>::new(1092488968)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctrl_SPEC;
    impl crate::sealed::RegSpec for Ctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Control Register"]
    pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

    impl Ctrl {
        #[doc = "Enable cache (1-enabled, 0-disabled)"]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Force Write-Through policy"]
        #[inline(always)]
        pub fn force_wt(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "When set, power-down LPI requests are denied. Does not affect clock LPI requests."]
        #[inline(always)]
        pub fn deny_powerdown(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Allow non-secure to see if the cache is enabled"]
        #[inline(always)]
        pub fn allow_nsec_enable_read(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Allow non-secure to trigger maintenance (only for lines and only non-secure views of cache lines)"]
        #[inline(always)]
        pub fn allow_nsec_maint_lines(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Allow non-secure to read and control non-secure statistics counter registers and receive saturation interrupt"]
        #[inline(always)]
        pub fn allow_nsec_nsecstat(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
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
    pub struct NsecAccess_SPEC;
    impl crate::sealed::RegSpec for NsecAccess_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure access information"]
    pub type NsecAccess = crate::RegValueT<NsecAccess_SPEC>;

    impl NsecAccess {
        #[doc = "Enable cache (1-enabled, 0-disabled). Only valid if bit NSEC_ENABLE_READ_ALLOWED is set"]
        #[inline(always)]
        pub fn cache_enabled(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, NsecAccess_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,NsecAccess_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure is allowed to see the cache enabled state"]
        #[inline(always)]
        pub fn nsec_enable_read_allowed(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, NsecAccess_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,NsecAccess_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure is allowed to trigger maintenance (only for lines)"]
        #[inline(always)]
        pub fn nsec_maint_lines_allowed(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, NsecAccess_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17,1,0,NsecAccess_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure is allowed to read and control non-secure statistics counters and receives saturation interrupt"]
        #[inline(always)]
        pub fn nsec_nsecstat_allowed(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, NsecAccess_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,NsecAccess_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NsecAccess {
        #[inline(always)]
        fn default() -> NsecAccess {
            <crate::RegValueT<NsecAccess_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MaintCtrlAll_SPEC;
    impl crate::sealed::RegSpec for MaintCtrlAll_SPEC {
        type DataType = u32;
    }

    #[doc = "Maintenance control for the entire cache"]
    pub type MaintCtrlAll = crate::RegValueT<MaintCtrlAll_SPEC>;

    impl MaintCtrlAll {
        #[doc = "Trigger Cleaning on all cache (can be used together with invalidate)"]
        #[inline(always)]
        pub fn trig_clean_all(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MaintCtrlAll_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<0,1,0,MaintCtrlAll_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Trigger Invalidate on all cache (can be used together with cleaning)"]
        #[inline(always)]
        pub fn trig_invalidate_all(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MaintCtrlAll_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<1,1,0,MaintCtrlAll_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MaintCtrlAll {
        #[inline(always)]
        fn default() -> MaintCtrlAll {
            <crate::RegValueT<MaintCtrlAll_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MaintCtrlLines_SPEC;
    impl crate::sealed::RegSpec for MaintCtrlLines_SPEC {
        type DataType = u32;
    }

    #[doc = "Maintenance control for individual lines"]
    pub type MaintCtrlLines = crate::RegValueT<MaintCtrlLines_SPEC>;

    impl MaintCtrlLines {
        #[doc = "Trigger Cleaning on addressed cache line"]
        #[inline(always)]
        pub fn trig_clean(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MaintCtrlLines_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<0,1,0,MaintCtrlLines_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Trigger Invalidate on addressed cache line"]
        #[inline(always)]
        pub fn trig_invalidate(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MaintCtrlLines_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<1,1,0,MaintCtrlLines_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Cache maintenance is performed on the secure or non-secure view of the address. (It is possible to have both the secure and non-secure views of the same address allocated in the cache.) 0 - Secure, 1 - Non-secure; For non-secure accesses, this is ignored, and the non-secure is selected always"]
        #[inline(always)]
        pub fn security(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MaintCtrlLines_SPEC, crate::common::W>
        {
            crate::common::RegisterFieldBool::<2,1,0,MaintCtrlLines_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Address to look up in the cache and perform invalidate or cleaning on matching cache line. Use bits \\[31:5\\] of the address."]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<
            5,
            0x7ffffff,
            1,
            0,
            u32,
            u32,
            MaintCtrlLines_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                5,
                0x7ffffff,
                1,
                0,
                u32,
                u32,
                MaintCtrlLines_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MaintCtrlLines {
        #[inline(always)]
        fn default() -> MaintCtrlLines {
            <crate::RegValueT<MaintCtrlLines_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MaintStatus_SPEC;
    impl crate::sealed::RegSpec for MaintStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Maintenance status for the cache"]
    pub type MaintStatus = crate::RegValueT<MaintStatus_SPEC>;

    impl MaintStatus {
        #[doc = "Cache enable status. Reading 1 means the cache is enabled, 0 the cache is disabled"]
        #[inline(always)]
        pub fn cache_enabled(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MaintStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MaintStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Ongoing Enable or Disable. Reading 1 means the cache is in progress of being disabled or enabled and the CACHE_ENABLED bit will change when done."]
        #[inline(always)]
        pub fn ongoing_en_dis(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MaintStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,MaintStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Reading 1 means a cache maintenance operation is in progress (clean and/or invalidate or enable/disable)."]
        #[inline(always)]
        pub fn ongoing_maint(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MaintStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MaintStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Reading 1 means a full cache cleaning operation is in progress triggered by a power down request."]
        #[inline(always)]
        pub fn ongoing_pwr_maint(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MaintStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,MaintStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Reading 1 means the cache doesnt have dirty data."]
        #[inline(always)]
        pub fn cache_is_clean(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MaintStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MaintStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MaintStatus {
        #[inline(always)]
        fn default() -> MaintStatus {
            <crate::RegValueT<MaintStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secirqstat_SPEC;
    impl crate::sealed::RegSpec for Secirqstat_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure Interrupt Request Status register"]
    pub type Secirqstat = crate::RegValueT<Secirqstat_SPEC>;

    impl Secirqstat {
        #[doc = "Enable operation completed, cache is operational"]
        #[inline(always)]
        pub fn enable_done(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Disable operation completed, cache is bypassed"]
        #[inline(always)]
        pub fn disable_done(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Manual maintenance operation (clean and/or invalidate) started by secure software finished"]
        #[inline(always)]
        pub fn maint_done(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Secure software attempted maintenance or enable/disable of cache while such an operation was already in progress and the new request was ignored."]
        #[inline(always)]
        pub fn maint_ignored(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Secure transaction error on master side (any bus error, data type access to XOM)"]
        #[inline(always)]
        pub fn tr_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Secure statistics counters saturated and stopped"]
        #[inline(always)]
        pub fn secure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure statistics counters saturated and stopped (when ALLOW_NSEC_NSECSTAT is not set)"]
        #[inline(always)]
        pub fn nsecure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Secirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,Secirqstat_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Secirqstat {
        #[inline(always)]
        fn default() -> Secirqstat {
            <crate::RegValueT<Secirqstat_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secirqsclr_SPEC;
    impl crate::sealed::RegSpec for Secirqsclr_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure Interrupt Status Clear register"]
    pub type Secirqsclr = crate::RegValueT<Secirqsclr_SPEC>;

    impl Secirqsclr {
        #[doc = "Clear ENABLE_DONE interrupt"]
        #[inline(always)]
        pub fn enable_done(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<0,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear secure DISABLE_DONE interrupt"]
        #[inline(always)]
        pub fn disable_done(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<1,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear secure MAINT_DONE interrupt"]
        #[inline(always)]
        pub fn maint_done(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<2,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear secure MAINT_IGNORED interrupt"]
        #[inline(always)]
        pub fn maint_ignored(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<3,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear secure TR_ERR Interrupt"]
        #[inline(always)]
        pub fn tr_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<4,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear SECURE_CNT_SAT interrupt"]
        #[inline(always)]
        pub fn secure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<5,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear NSECURE_CNT_SAT interrupt"]
        #[inline(always)]
        pub fn nsecure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Secirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<6,1,0,Secirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Secirqsclr {
        #[inline(always)]
        fn default() -> Secirqsclr {
            <crate::RegValueT<Secirqsclr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secirqen_SPEC;
    impl crate::sealed::RegSpec for Secirqen_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure Interrupt Enable register"]
    pub type Secirqen = crate::RegValueT<Secirqen_SPEC>;

    impl Secirqen {
        #[doc = "Enable ENABLE_DONE interrupt"]
        #[inline(always)]
        pub fn enable_done(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable secure DISABLE_DONE interrupt"]
        #[inline(always)]
        pub fn disable_done(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable secure MAINT_DONE interrupt"]
        #[inline(always)]
        pub fn maint_done(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable secure MAINT_IGNORED interrupt"]
        #[inline(always)]
        pub fn maint_ignored(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable secure TR_ERR Interrupt"]
        #[inline(always)]
        pub fn tr_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable SECURE_CNT_SAT interrupt"]
        #[inline(always)]
        pub fn secure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable NSECURE_CNT_SAT interrupt"]
        #[inline(always)]
        pub fn nsecure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Secirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,Secirqen_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Secirqen {
        #[inline(always)]
        fn default() -> Secirqen {
            <crate::RegValueT<Secirqen_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secirqinfo1_SPEC;
    impl crate::sealed::RegSpec for Secirqinfo1_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure transfer error information 1"]
    pub type Secirqinfo1 = crate::RegValueT<Secirqinfo1_SPEC>;

    impl Secirqinfo1 {
        #[doc = "Address used by the secure transfer that caused the SECURE_TR_ERR"]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Secirqinfo1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Secirqinfo1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Secirqinfo1 {
        #[inline(always)]
        fn default() -> Secirqinfo1 {
            <crate::RegValueT<Secirqinfo1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secirqinfo2_SPEC;
    impl crate::sealed::RegSpec for Secirqinfo2_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure transfer error information 2"]
    pub type Secirqinfo2 = crate::RegValueT<Secirqinfo2_SPEC>;

    impl Secirqinfo2 {
        #[doc = "HMASTER ID of the secure transfer that caused the error"]
        #[inline(always)]
        pub fn master(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Secirqinfo2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Secirqinfo2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Origin of the secure transfer that received the bus error"]
        #[inline(always)]
        pub fn error_src(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Secirqinfo2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Secirqinfo2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Secirqinfo2 {
        #[inline(always)]
        fn default() -> Secirqinfo2 {
            <crate::RegValueT<Secirqinfo2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecirqstat_SPEC;
    impl crate::sealed::RegSpec for Nsecirqstat_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure Interrupt Request Status register"]
    pub type Nsecirqstat = crate::RegValueT<Nsecirqstat_SPEC>;

    impl Nsecirqstat {
        #[doc = "Manual maintenance operation (clean and/or invalidate) started by non-secure software finished"]
        #[inline(always)]
        pub fn maint_done(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Nsecirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,Nsecirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure software attempted maintenance or enable/disable of cache while such an operation was already in progress and the new request was ignored."]
        #[inline(always)]
        pub fn maint_ignored(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Nsecirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,Nsecirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure transaction error on master side.The details of the transaction are saved in the NSECIRQINFOx registers."]
        #[inline(always)]
        pub fn tr_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Nsecirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,Nsecirqstat_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Non-secure statistics counters saturated and stopped (when ALLOW_NSEC_NSECSTAT is not set)"]
        #[inline(always)]
        pub fn nsecure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Nsecirqstat_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,Nsecirqstat_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Nsecirqstat {
        #[inline(always)]
        fn default() -> Nsecirqstat {
            <crate::RegValueT<Nsecirqstat_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecirqsclr_SPEC;
    impl crate::sealed::RegSpec for Nsecirqsclr_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure Interrupt Status Clear register"]
    pub type Nsecirqsclr = crate::RegValueT<Nsecirqsclr_SPEC>;

    impl Nsecirqsclr {
        #[doc = "Clear non-secure MAINT_DONE interrupt"]
        #[inline(always)]
        pub fn maint_done(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Nsecirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<2,1,0,Nsecirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear non-secure MAINT_IGNORED interrupt"]
        #[inline(always)]
        pub fn maint_ignored(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Nsecirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<3,1,0,Nsecirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear non-secure TR_ERR Interrupt"]
        #[inline(always)]
        pub fn tr_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Nsecirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<4,1,0,Nsecirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }

        #[doc = "Clear NSECURE_CNT_SAT interrupt"]
        #[inline(always)]
        pub fn nsecure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Nsecirqsclr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<6,1,0,Nsecirqsclr_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Nsecirqsclr {
        #[inline(always)]
        fn default() -> Nsecirqsclr {
            <crate::RegValueT<Nsecirqsclr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecirqen_SPEC;
    impl crate::sealed::RegSpec for Nsecirqen_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure Interrupt Enable register"]
    pub type Nsecirqen = crate::RegValueT<Nsecirqen_SPEC>;

    impl Nsecirqen {
        #[doc = "Enable non-secure MAINT_DONE interrupt"]
        #[inline(always)]
        pub fn maint_done(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Nsecirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Nsecirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable non-secure MAINT_IGNORED interrupt"]
        #[inline(always)]
        pub fn maint_ignored(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Nsecirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Nsecirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable non-secure TR_ERR Interrupt"]
        #[inline(always)]
        pub fn tr_err(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Nsecirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,Nsecirqen_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enable NSECURE_CNT_SAT interrupt"]
        #[inline(always)]
        pub fn nsecure_cnt_sat(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Nsecirqen_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,Nsecirqen_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Nsecirqen {
        #[inline(always)]
        fn default() -> Nsecirqen {
            <crate::RegValueT<Nsecirqen_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecirqinfo1_SPEC;
    impl crate::sealed::RegSpec for Nsecirqinfo1_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure transfer error information 1"]
    pub type Nsecirqinfo1 = crate::RegValueT<Nsecirqinfo1_SPEC>;

    impl Nsecirqinfo1 {
        #[doc = "Address used by the non-secure transfer that caused NSECURE_TR_ERR"]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Nsecirqinfo1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Nsecirqinfo1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Nsecirqinfo1 {
        #[inline(always)]
        fn default() -> Nsecirqinfo1 {
            <crate::RegValueT<Nsecirqinfo1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecirqinfo2_SPEC;
    impl crate::sealed::RegSpec for Nsecirqinfo2_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure transfer error information 2"]
    pub type Nsecirqinfo2 = crate::RegValueT<Nsecirqinfo2_SPEC>;

    impl Nsecirqinfo2 {
        #[doc = "HMASTER ID of the non-secure transfer that caused the error"]
        #[inline(always)]
        pub fn master(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Nsecirqinfo2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Nsecirqinfo2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Origin of the non-secure transfer that received the bus error"]
        #[inline(always)]
        pub fn error_src(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Nsecirqinfo2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Nsecirqinfo2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Nsecirqinfo2 {
        #[inline(always)]
        fn default() -> Nsecirqinfo2 {
            <crate::RegValueT<Nsecirqinfo2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sechit_SPEC;
    impl crate::sealed::RegSpec for Sechit_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure transfers Hit register"]
    pub type Sechit = crate::RegValueT<Sechit_SPEC>;

    impl Sechit {
        #[doc = "Number of secure transfers that hit the cache"]
        #[inline(always)]
        pub fn sechitcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Sechit_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Sechit_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Sechit {
        #[inline(always)]
        fn default() -> Sechit {
            <crate::RegValueT<Sechit_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secmiss_SPEC;
    impl crate::sealed::RegSpec for Secmiss_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure transfers Miss register"]
    pub type Secmiss = crate::RegValueT<Secmiss_SPEC>;

    impl Secmiss {
        #[doc = "Number of secure transfers that missed the cache"]
        #[inline(always)]
        pub fn secmisscnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Secmiss_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Secmiss_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Secmiss {
        #[inline(always)]
        fn default() -> Secmiss {
            <crate::RegValueT<Secmiss_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Secstatctrl_SPEC;
    impl crate::sealed::RegSpec for Secstatctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure transfers statistic counters control"]
    pub type Secstatctrl = crate::RegValueT<Secstatctrl_SPEC>;

    impl Secstatctrl {
        #[doc = "Enable statistics counters for secure transactions"]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Secstatctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,Secstatctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Reset statistics counters for secure transactions"]
        #[inline(always)]
        pub fn reset(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Secstatctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,Secstatctrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Secstatctrl {
        #[inline(always)]
        fn default() -> Secstatctrl {
            <crate::RegValueT<Secstatctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsechit_SPEC;
    impl crate::sealed::RegSpec for Nsechit_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure transfers Hit register"]
    pub type Nsechit = crate::RegValueT<Nsechit_SPEC>;

    impl Nsechit {
        #[doc = "Number of non-secure transfers that hit the cache"]
        #[inline(always)]
        pub fn nsechitcnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Nsechit_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Nsechit_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Nsechit {
        #[inline(always)]
        fn default() -> Nsechit {
            <crate::RegValueT<Nsechit_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecmiss_SPEC;
    impl crate::sealed::RegSpec for Nsecmiss_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure transfers Miss register"]
    pub type Nsecmiss = crate::RegValueT<Nsecmiss_SPEC>;

    impl Nsecmiss {
        #[doc = "Number of non-secure transfers that missed the cache"]
        #[inline(always)]
        pub fn nsecmisscnt(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Nsecmiss_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Nsecmiss_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Nsecmiss {
        #[inline(always)]
        fn default() -> Nsecmiss {
            <crate::RegValueT<Nsecmiss_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nsecstatctrl_SPEC;
    impl crate::sealed::RegSpec for Nsecstatctrl_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure transfers statistic counters control"]
    pub type Nsecstatctrl = crate::RegValueT<Nsecstatctrl_SPEC>;

    impl Nsecstatctrl {
        #[doc = "Enable statistics counters for non-secure transactions"]
        #[inline(always)]
        pub fn enable(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Nsecstatctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,Nsecstatctrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Reset statistics counters for non-secure transactions"]
        #[inline(always)]
        pub fn reset(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Nsecstatctrl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<1,1,0,Nsecstatctrl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Nsecstatctrl {
        #[inline(always)]
        fn default() -> Nsecstatctrl {
            <crate::RegValueT<Nsecstatctrl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmsvr0_SPEC;
    impl crate::sealed::RegSpec for Pmsvr0_SPEC {
        type DataType = u32;
    }

    #[doc = "Saved Value Register 0 - Secure Hit"]
    pub type Pmsvr0 = crate::RegValueT<Pmsvr0_SPEC>;

    impl Pmsvr0 {
        #[doc = "Secure hit counter snapshot"]
        #[inline(always)]
        pub fn shcs(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Pmsvr0_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pmsvr0_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pmsvr0 {
        #[inline(always)]
        fn default() -> Pmsvr0 {
            <crate::RegValueT<Pmsvr0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmsvr1_SPEC;
    impl crate::sealed::RegSpec for Pmsvr1_SPEC {
        type DataType = u32;
    }

    #[doc = "Saved Value Register 1 - Secure Miss"]
    pub type Pmsvr1 = crate::RegValueT<Pmsvr1_SPEC>;

    impl Pmsvr1 {
        #[doc = "Secure miss counter snapshot"]
        #[inline(always)]
        pub fn smcs(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Pmsvr1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pmsvr1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pmsvr1 {
        #[inline(always)]
        fn default() -> Pmsvr1 {
            <crate::RegValueT<Pmsvr1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmsvr2_SPEC;
    impl crate::sealed::RegSpec for Pmsvr2_SPEC {
        type DataType = u32;
    }

    #[doc = "Saved Value Register 2 - Non-secure Hit"]
    pub type Pmsvr2 = crate::RegValueT<Pmsvr2_SPEC>;

    impl Pmsvr2 {
        #[doc = "Non-secure hit counter snapshot"]
        #[inline(always)]
        pub fn nshcs(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Pmsvr2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pmsvr2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pmsvr2 {
        #[inline(always)]
        fn default() -> Pmsvr2 {
            <crate::RegValueT<Pmsvr2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmsvr3_SPEC;
    impl crate::sealed::RegSpec for Pmsvr3_SPEC {
        type DataType = u32;
    }

    #[doc = "Saved Value Register 3 - Non-secure Miss"]
    pub type Pmsvr3 = crate::RegValueT<Pmsvr3_SPEC>;

    impl Pmsvr3 {
        #[doc = "Non-secure miss counter snapshot"]
        #[inline(always)]
        pub fn nsmcs(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Pmsvr3_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pmsvr3_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pmsvr3 {
        #[inline(always)]
        fn default() -> Pmsvr3 {
            <crate::RegValueT<Pmsvr3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmsssr_SPEC;
    impl crate::sealed::RegSpec for Pmsssr_SPEC {
        type DataType = u32;
    }

    #[doc = "PMU Snapshot Status Register"]
    pub type Pmsssr = crate::RegValueT<Pmsssr_SPEC>;

    impl Pmsssr {
        #[doc = "No capture. Indicates whether the PMU counters have been captured"]
        #[inline(always)]
        pub fn nc(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmsssr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Pmsssr_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmsssr {
        #[inline(always)]
        fn default() -> Pmsssr {
            <crate::RegValueT<Pmsssr_SPEC> as RegisterValue<_>>::new(1)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmsscr_SPEC;
    impl crate::sealed::RegSpec for Pmsscr_SPEC {
        type DataType = u32;
    }

    #[doc = "PMU Snapshot Capture Register"]
    pub type Pmsscr = crate::RegValueT<Pmsscr_SPEC>;

    impl Pmsscr {
        #[doc = "Provides a mechanism for software to initiate a sample. Writing 1 initiates a capture immediately. Writing 0 is ignored."]
        #[inline(always)]
        pub fn ss(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmsscr_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<0,1,0,Pmsscr_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmsscr {
        #[inline(always)]
        fn default() -> Pmsscr {
            <crate::RegValueT<Pmsscr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmssrr_SPEC;
    impl crate::sealed::RegSpec for Pmssrr_SPEC {
        type DataType = u32;
    }

    #[doc = "PMU Snapshot Reset Register"]
    pub type Pmssrr = crate::RegValueT<Pmssrr_SPEC>;

    impl Pmssrr {
        #[doc = "Reset secure hit counter when making snapshot. Miss counter copies this value"]
        #[inline(always)]
        pub fn rp_shc(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Pmssrr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,Pmssrr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Reset secure miss counter when making snapshot. Mirrors RP_SHC as the 2 counters are grouped and should not be reset separately"]
        #[inline(always)]
        pub fn rp_smc(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Pmssrr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,Pmssrr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Reset non-secure hit counter when making snapshot. Miss counter copies this value"]
        #[inline(always)]
        pub fn rp_nshc(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Pmssrr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,Pmssrr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Reset non-secure miss counter when making snapshot. Mirrors RP_NSHC as the 2 counters are grouped and should not be reset separately"]
        #[inline(always)]
        pub fn rp_nsmc(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pmssrr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,Pmssrr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pmssrr {
        #[inline(always)]
        fn default() -> Pmssrr {
            <crate::RegValueT<Pmssrr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr4_SPEC;
    impl crate::sealed::RegSpec for Pidr4_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 4"]
    pub type Pidr4 = crate::RegValueT<Pidr4_SPEC>;

    impl Pidr4 {
        #[doc = "JEP106 Continuation Code."]
        #[inline(always)]
        pub fn des_2(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pidr4_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pidr4_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "4KB Count."]
        #[inline(always)]
        pub fn size(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pidr4_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pidr4_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pidr4 {
        #[inline(always)]
        fn default() -> Pidr4 {
            <crate::RegValueT<Pidr4_SPEC> as RegisterValue<_>>::new(4)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr5_SPEC;
    impl crate::sealed::RegSpec for Pidr5_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 5"]
    pub type Pidr5 = crate::RegValueT<Pidr5_SPEC>;

    impl Pidr5 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pidr5_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pidr5_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pidr5 {
        #[inline(always)]
        fn default() -> Pidr5 {
            <crate::RegValueT<Pidr5_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr6_SPEC;
    impl crate::sealed::RegSpec for Pidr6_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 6"]
    pub type Pidr6 = crate::RegValueT<Pidr6_SPEC>;

    impl Pidr6 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pidr6_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pidr6_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pidr6 {
        #[inline(always)]
        fn default() -> Pidr6 {
            <crate::RegValueT<Pidr6_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr7_SPEC;
    impl crate::sealed::RegSpec for Pidr7_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 7"]
    pub type Pidr7 = crate::RegValueT<Pidr7_SPEC>;

    impl Pidr7 {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn rsvd(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Pidr7_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Pidr7_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Pidr7 {
        #[inline(always)]
        fn default() -> Pidr7 {
            <crate::RegValueT<Pidr7_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr0_SPEC;
    impl crate::sealed::RegSpec for Pidr0_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 0"]
    pub type Pidr0 = crate::RegValueT<Pidr0_SPEC>;

    impl Pidr0 {
        #[doc = "Part Number \\[7:0\\]."]
        #[inline(always)]
        pub fn part_0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Pidr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Pidr0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn res0_0(
            self,
        ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Pidr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Pidr0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pidr0 {
        #[inline(always)]
        fn default() -> Pidr0 {
            <crate::RegValueT<Pidr0_SPEC> as RegisterValue<_>>::new(49)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr1_SPEC;
    impl crate::sealed::RegSpec for Pidr1_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 1"]
    pub type Pidr1 = crate::RegValueT<Pidr1_SPEC>;

    impl Pidr1 {
        #[doc = "Part Number \\[11:8\\]."]
        #[inline(always)]
        pub fn part_1(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pidr1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pidr1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "JEP106 Identity Code \\[3:0\\]."]
        #[inline(always)]
        pub fn des_0(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pidr1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pidr1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pidr1 {
        #[inline(always)]
        fn default() -> Pidr1 {
            <crate::RegValueT<Pidr1_SPEC> as RegisterValue<_>>::new(184)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr2_SPEC;
    impl crate::sealed::RegSpec for Pidr2_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 2"]
    pub type Pidr2 = crate::RegValueT<Pidr2_SPEC>;

    impl Pidr2 {
        #[doc = "JEP106 Identity Code \\[6:4\\]."]
        #[inline(always)]
        pub fn des_1(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Pidr2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,Pidr2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "JEDEC."]
        #[inline(always)]
        pub fn jedec(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Pidr2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3, 1, 0, Pidr2_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Revision Code."]
        #[inline(always)]
        pub fn revision(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pidr2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pidr2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn res0_0(
            self,
        ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Pidr2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Pidr2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pidr2 {
        #[inline(always)]
        fn default() -> Pidr2 {
            <crate::RegValueT<Pidr2_SPEC> as RegisterValue<_>>::new(11)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pidr3_SPEC;
    impl crate::sealed::RegSpec for Pidr3_SPEC {
        type DataType = u32;
    }

    #[doc = "Peripheral ID 3"]
    pub type Pidr3 = crate::RegValueT<Pidr3_SPEC>;

    impl Pidr3 {
        #[doc = "Customer Modified."]
        #[inline(always)]
        pub fn cmod(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pidr3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pidr3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Manufacturer revision number."]
        #[inline(always)]
        pub fn revand(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Pidr3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Pidr3_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pidr3 {
        #[inline(always)]
        fn default() -> Pidr3 {
            <crate::RegValueT<Pidr3_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cidr0_SPEC;
    impl crate::sealed::RegSpec for Cidr0_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID 0"]
    pub type Cidr0 = crate::RegValueT<Cidr0_SPEC>;

    impl Cidr0 {
        #[doc = "Preamble."]
        #[inline(always)]
        pub fn prmbl_0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Cidr0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Cidr0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cidr0 {
        #[inline(always)]
        fn default() -> Cidr0 {
            <crate::RegValueT<Cidr0_SPEC> as RegisterValue<_>>::new(13)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cidr1_SPEC;
    impl crate::sealed::RegSpec for Cidr1_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID 1"]
    pub type Cidr1 = crate::RegValueT<Cidr1_SPEC>;

    impl Cidr1 {
        #[doc = "Preamble."]
        #[inline(always)]
        pub fn prmbl_1(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cidr1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cidr1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Component class."]
        #[inline(always)]
        pub fn class(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Cidr1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Cidr1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cidr1 {
        #[inline(always)]
        fn default() -> Cidr1 {
            <crate::RegValueT<Cidr1_SPEC> as RegisterValue<_>>::new(240)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cidr2_SPEC;
    impl crate::sealed::RegSpec for Cidr2_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID 2"]
    pub type Cidr2 = crate::RegValueT<Cidr2_SPEC>;

    impl Cidr2 {
        #[doc = "Preamble."]
        #[inline(always)]
        pub fn prmbl_2(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Cidr2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Cidr2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn res0_0(
            self,
        ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Cidr2_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Cidr2_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cidr2 {
        #[inline(always)]
        fn default() -> Cidr2 {
            <crate::RegValueT<Cidr2_SPEC> as RegisterValue<_>>::new(5)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cidr3_SPEC;
    impl crate::sealed::RegSpec for Cidr3_SPEC {
        type DataType = u32;
    }

    #[doc = "Component ID 3"]
    pub type Cidr3 = crate::RegValueT<Cidr3_SPEC>;

    impl Cidr3 {
        #[doc = "Preamble."]
        #[inline(always)]
        pub fn prmbl_3(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Cidr3_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,Cidr3_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Cidr3 {
        #[inline(always)]
        fn default() -> Cidr3 {
            <crate::RegValueT<Cidr3_SPEC> as RegisterValue<_>>::new(177)
        }
    }

    #[doc = "MMIO regs for cacheblock (anything other than cache IP related MMIO regs)"]
    #[non_exhaustive]
    pub struct _Mmio;

    #[doc = "MMIO regs for cacheblock (anything other than cache IP related MMIO regs)"]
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

        #[doc = "Bypass wrap to increment conversion logic"]
        #[inline(always)]
        pub const fn bypass_wi(
            &self,
        ) -> &'static crate::common::Reg<mmio::BypassWi_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::BypassWi_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "The cache generates transactions (linefill and eviction Write-Back) that are marked with the value specified by MASTER_ID on hmaster_m."]
        #[inline(always)]
        pub const fn master_id(
            &self,
        ) -> &'static crate::common::Reg<mmio::MasterId_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::MasterId_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "This signal turns on/off cache enable maintenance."]
        #[inline(always)]
        pub const fn dis_cache_en_maint(
            &self,
        ) -> &'static crate::common::Reg<mmio::DisCacheEnMaint_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::DisCacheEnMaint_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "This signal turns on/off cache disable maintenance."]
        #[inline(always)]
        pub const fn dis_cache_dis_maint(
            &self,
        ) -> &'static crate::common::Reg<mmio::DisCacheDisMaint_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::DisCacheDisMaint_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "This signal controls if the APB interface of cache responds with an error to illegal operations on the APB interface. Illegal operations on the APB interface include \nWriting with no full write strobe, Accessing non-word aligned addresses, Instruction accesses, Non-privileged accesses\n1 - The Cache responds with an APB error. Read data is masked with zeros and write data is ignored.\n0 - The Cache sends an OK response. Read data is masked with zeros and write data is ignored."]
        #[inline(always)]
        pub const fn apb_violation_resp(
            &self,
        ) -> &'static crate::common::Reg<mmio::ApbViolationResp_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::ApbViolationResp_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "SW control to put SMIF.6 in active or clock gated mode"]
        #[inline(always)]
        pub const fn mmio_active_en(
            &self,
        ) -> &'static crate::common::Reg<mmio::MmioActiveEn_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::MmioActiveEn_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "This signal configures the cache to enable the cache \nautomatically after powerup."]
        #[inline(always)]
        pub const fn power_on_enable(
            &self,
        ) -> &'static crate::common::Reg<mmio::PowerOnEnable_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::PowerOnEnable_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(24usize),
                )
            }
        }

        #[doc = "Controls if cache SRAMs are retained during DPSLP"]
        #[inline(always)]
        pub const fn mmio_cache_ret_en(
            &self,
        ) -> &'static crate::common::Reg<mmio::MmioCacheRetEn_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::MmioCacheRetEn_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(28usize),
                )
            }
        }

        #[doc = "This signal turns on/off powerdown maintenance."]
        #[inline(always)]
        pub const fn dis_pwr_down_maint(
            &self,
        ) -> &'static crate::common::Reg<mmio::DisPwrDownMaint_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::DisPwrDownMaint_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "Region 0 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region0_base(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region0Base_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region0Base_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Region 0 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region0_limit(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region0Limit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region0Limit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Region 1 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region1_base(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region1Base_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region1Base_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(44usize),
                )
            }
        }

        #[doc = "Region 1 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region1_limit(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region1Limit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region1Limit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(48usize),
                )
            }
        }

        #[doc = "Region 2 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region2_base(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region2Base_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region2Base_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(52usize),
                )
            }
        }

        #[doc = "Region 2 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region2_limit(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region2Limit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region2Limit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(56usize),
                )
            }
        }

        #[doc = "Region 3 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region3_base(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region3Base_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region3Base_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(60usize),
                )
            }
        }

        #[doc = "Region 3 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        #[inline(always)]
        pub const fn region3_limit(
            &self,
        ) -> &'static crate::common::Reg<mmio::Region3Limit_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<mmio::Region3Limit_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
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
        pub struct BypassWi_SPEC;
        impl crate::sealed::RegSpec for BypassWi_SPEC {
            type DataType = u32;
        }

        #[doc = "Bypass wrap to increment conversion logic"]
        pub type BypassWi = crate::RegValueT<BypassWi_SPEC>;

        impl BypassWi {
            #[doc = "0 = Do Not Bypass wrap to increment conversion logic\n1 = Bypass wrap to increment conversion logic"]
            #[inline(always)]
            pub fn bypass_wi(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, BypassWi_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,BypassWi_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for BypassWi {
            #[inline(always)]
            fn default() -> BypassWi {
                <crate::RegValueT<BypassWi_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MasterId_SPEC;
        impl crate::sealed::RegSpec for MasterId_SPEC {
            type DataType = u32;
        }

        #[doc = "The cache generates transactions (linefill and eviction Write-Back) that are marked with the value specified by MASTER_ID on hmaster_m."]
        pub type MasterId = crate::RegValueT<MasterId_SPEC>;

        impl MasterId {
            #[doc = "The cache generates transactions (linefill and eviction Write-Back) that are marked with the given value on hmaster_m."]
            #[inline(always)]
            pub fn master_id(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, MasterId_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    MasterId_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MasterId {
            #[inline(always)]
            fn default() -> MasterId {
                <crate::RegValueT<MasterId_SPEC> as RegisterValue<_>>::new(30)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DisCacheEnMaint_SPEC;
        impl crate::sealed::RegSpec for DisCacheEnMaint_SPEC {
            type DataType = u32;
        }

        #[doc = "This signal turns on/off cache enable maintenance."]
        pub type DisCacheEnMaint = crate::RegValueT<DisCacheEnMaint_SPEC>;

        impl DisCacheEnMaint {
            #[doc = "The dis_cache_en_maint port determines if the AHB Cache starts the predefined cache maintenance before the cache enable command would take effect.\n\ndis_cache_en_maint = 1\nThe AHB Cache does not start any maintenance before applying the cache enable command.\n\nCaution\nIf cache enable maintenance is disabled, the software must manage the AHB Cache. It must invalidate the content before cache enable if:\n- The cache RAMs have not been invalidated after the last power cycle.\n- The content is not valid anymore.\nOtherwise the data in the cacheable regions is corrupted.\n\ndis_cache_en_maint = 0, \nThe AHB Cache starts invalidate all maintenance before it applies the cache enable command that it has received on the APB interface. While the cache enable maintenance is running, the AHB Cache works as if it were disabled. The traffic is not affected. When the invalidation is completed, the next NSEQ transaction on the AHB slave interface is looked up in the cache according to its transaction attributes.\n\nThe status of ongoing enable or disable related maintenance can be read at\nMAINT_STATUS.ONGOING_EN_DIS status register bit.\n\nThe effective enabled or disabled status can be read at MAINT_STATUS.CACHE_ENABLED status register bit."]
            #[inline(always)]
            pub fn dis_cache_en_maint(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DisCacheEnMaint_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DisCacheEnMaint_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DisCacheEnMaint {
            #[inline(always)]
            fn default() -> DisCacheEnMaint {
                <crate::RegValueT<DisCacheEnMaint_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DisCacheDisMaint_SPEC;
        impl crate::sealed::RegSpec for DisCacheDisMaint_SPEC {
            type DataType = u32;
        }

        #[doc = "This signal turns on/off cache disable maintenance."]
        pub type DisCacheDisMaint = crate::RegValueT<DisCacheDisMaint_SPEC>;

        impl DisCacheDisMaint {
            #[doc = "The dis_cache_dis_maint determines if the AHB Cache starts the predefined cache maintenance before the cache disable command would take effect.\n\ndis_cache_dis_maint = 1\nThe AHB Cache drains the internal buffers but does not complete any other maintenance before applying the cache disable command. It only waits for any ongoing Burst on the AHB slave interface to finish.\nCaution\nIf cache disable maintenance is disabled, the software must manage the AHB Cache. If there is any dirty data in the cache RAMs, the software must clean the cache before disable. Otherwise, the main memory is not updated.\n\ndis_cache_dis_maint = 0,\nThe AHB Cache starts clean all maintenance before it applies the cache disable command that it has received on the APB interface. While this maintenance is running, the AHB Cache stalls the AHB slave interface. After accepting the disable command, the AHB Cache stalls the AHB traffic at the next NSEQ transaction on the AHB slave interface. Then it runs a clean all maintenance process and when it is completed the disable becomes effective and the AHB slave interface is released.\n\nThe status of ongoing disable related maintenance can be read at MAINT_STATUS.ONGOING_EN_DIS status register bit.\n\nThe effective enabled or disabled status can be read at MAINT_STATUS.CACHE_ENABLED status register bit."]
            #[inline(always)]
            pub fn dis_cache_dis_maint(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DisCacheDisMaint_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DisCacheDisMaint_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DisCacheDisMaint {
            #[inline(always)]
            fn default() -> DisCacheDisMaint {
                <crate::RegValueT<DisCacheDisMaint_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct ApbViolationResp_SPEC;
        impl crate::sealed::RegSpec for ApbViolationResp_SPEC {
            type DataType = u32;
        }

        #[doc = "This signal controls if the APB interface of cache responds with an error to illegal operations on the APB interface. Illegal operations on the APB interface include \nWriting with no full write strobe, Accessing non-word aligned addresses, Instruction accesses, Non-privileged accesses\n1 - The Cache responds with an APB error. Read data is masked with zeros and write data is ignored.\n0 - The Cache sends an OK response. Read data is masked with zeros and write data is ignored."]
        pub type ApbViolationResp = crate::RegValueT<ApbViolationResp_SPEC>;

        impl ApbViolationResp {
            #[doc = "This bit controls if the APB interface of cache responds with an error to illegal operations on the APB interface. Illegal operations on the APB interface include \nWriting with no full write strobe, Accessing non-word aligned addresses, Instruction accesses, Non-privileged accesses\n\n1 - The AHB Cache responds with an APB error. Read data is masked with zeros and write data is ignored.\n\n0 - The AHB Cache sends an OK response. Read data is masked with zeros and write data is ignored."]
            #[inline(always)]
            pub fn apb_violation_resp(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, ApbViolationResp_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,ApbViolationResp_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for ApbViolationResp {
            #[inline(always)]
            fn default() -> ApbViolationResp {
                <crate::RegValueT<ApbViolationResp_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MmioActiveEn_SPEC;
        impl crate::sealed::RegSpec for MmioActiveEn_SPEC {
            type DataType = u32;
        }

        #[doc = "SW control to put SMIF.6 in active or clock gated mode"]
        pub type MmioActiveEn = crate::RegValueT<MmioActiveEn_SPEC>;

        impl MmioActiveEn {
            #[doc = "SW control to put SMIF.6 in active or clock gated mode\n\n0 - Software writes this value to put SMIF.6 in clock gated mode w/ clocks gated\n\n1 - Software writes this value to put SMIF.6 in active mode w/ clocks from MXSPERI restored"]
            #[inline(always)]
            pub fn mmio_active_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, MmioActiveEn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,MmioActiveEn_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for MmioActiveEn {
            #[inline(always)]
            fn default() -> MmioActiveEn {
                <crate::RegValueT<MmioActiveEn_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct PowerOnEnable_SPEC;
        impl crate::sealed::RegSpec for PowerOnEnable_SPEC {
            type DataType = u32;
        }

        #[doc = "This signal configures the cache to enable the cache \nautomatically after powerup."]
        pub type PowerOnEnable = crate::RegValueT<PowerOnEnable_SPEC>;

        impl PowerOnEnable {
            #[doc = "The power_on_enable port can be set so that the AHB Cache is enabled when the LPI interfaces first reach QRUN state after reset. The cache enable bit is combinatorially driven from this bit. With a default of 0, cache comes up disabled upon cold start. \n\nBefore enabling the cache, the SW should set this bit to 1 (if it intends to have the cache come-up enabled after power-down/power-up sequence). The expected behaviour here is that this bit is retained during cache power down and when cache is subsequently powered down and back up, this bit would drive the cache enable bit to 1, thereby automatically enabling the cache. \n\nIf the SW wants to use the cache contents upon return from deep sleep, it should make sure to have set dis_cache_en_maint set to 1 prior to going into deep sleep. Setting dis_cache_en_maint to 1 has an effect of preventing a cache from doing a force invalidate of cache lines prior to enable. \n\npower_on_enable = 1\nThe cache is enabled automatically after powerup. This signal is affected by the dis_cache_en_maint.\n\npower_on_enable = 0\nThe cache waits for software to enable the cache through the APB programming interface."]
            #[inline(always)]
            pub fn power_on_enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, PowerOnEnable_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,PowerOnEnable_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for PowerOnEnable {
            #[inline(always)]
            fn default() -> PowerOnEnable {
                <crate::RegValueT<PowerOnEnable_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MmioCacheRetEn_SPEC;
        impl crate::sealed::RegSpec for MmioCacheRetEn_SPEC {
            type DataType = u32;
        }

        #[doc = "Controls if cache SRAMs are retained during DPSLP"]
        pub type MmioCacheRetEn = crate::RegValueT<MmioCacheRetEn_SPEC>;

        impl MmioCacheRetEn {
            #[doc = "mmio_cache_ret_en = 1\nThe cache SRAM array retains contents even when cache controller is powered down.\n\nmmio_cache_ret_en = 0\nThe cache SRAM array does not retain its contents even when cache controller is powered down.\n\nNOTE This bit controls the retention only in DPSLP mode. In DPSLP_RAM and DPSLP_OFF modes cache is never retained regarless of the setting of this bit."]
            #[inline(always)]
            pub fn mmio_cache_ret_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, MmioCacheRetEn_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,MmioCacheRetEn_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for MmioCacheRetEn {
            #[inline(always)]
            fn default() -> MmioCacheRetEn {
                <crate::RegValueT<MmioCacheRetEn_SPEC> as RegisterValue<_>>::new(1)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct DisPwrDownMaint_SPEC;
        impl crate::sealed::RegSpec for DisPwrDownMaint_SPEC {
            type DataType = u32;
        }

        #[doc = "This signal turns on/off powerdown maintenance."]
        pub type DisPwrDownMaint = crate::RegValueT<DisPwrDownMaint_SPEC>;

        impl DisPwrDownMaint {
            #[doc = "The dis_pwr_down_maint port determines if the AHB Cache starts the predefined cache maintenance process before accepting a powerdown request.\n\ndis_pwr_down_maint = 1\nIf there is no deny condition, the AHB Cache merges any data from its internal buffers into the cache RAMs and accepts the power quiescence request immediately.\n\ndis_pwr_down_maint = 0\nThe AHB Cache checks the cache clean status whenever a power quiescence request is received through the power Q-Channel interface. If the cache status is clean and otherwise idle, then it accepts the quiescence request. If the cache status is dirty but otherwise idle, it starts a clean all maintenance process. The AHB Cache delays the response and only denies the request if a dirty line is actually found in the cache memory during the maintenance operation. During powerdown maintenance, any AHB activity that would cause a power quiescence request to be denied (except for the maintenance driven activity) results in the maintenance being aborted. Any subsequent quiescence request is denied while the maintenance is in progress. The status of the powerdown maintenance can be monitored\n- On the pwr_maintenance output port. This port is driven high only while this process is running.\n- By reading the MAINT_STATUS.ONGOING_PWR_MAINT status register bit."]
            #[inline(always)]
            pub fn dis_pwr_down_maint(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, DisPwrDownMaint_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,DisPwrDownMaint_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for DisPwrDownMaint {
            #[inline(always)]
            fn default() -> DisPwrDownMaint {
                <crate::RegValueT<DisPwrDownMaint_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region0Base_SPEC;
        impl crate::sealed::RegSpec for Region0Base_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 0 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region0Base = crate::RegValueT<Region0Base_SPEC>;

        impl Region0Base {
            #[doc = "Determines the base address of a region 0 within a SMIF external memory address space\n\nThe region 0 is hit when REGION0_LIMIT.ENABLE bit is set to 1 and transfer address is inside the range defined by REGION0_BASE.ADDR and REGION0_LIMIT.ADDR:\n        REGION0_BASE.ADDR <= address\\[26:12\\] <= REGION0_LIMIT.ADDR\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration."]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region0Base_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region0Base_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region0Base {
            #[inline(always)]
            fn default() -> Region0Base {
                <crate::RegValueT<Region0Base_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region0Limit_SPEC;
        impl crate::sealed::RegSpec for Region0Limit_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 0 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region0Limit = crate::RegValueT<Region0Limit_SPEC>;

        impl Region0Limit {
            #[doc = "Region 0 Enable\n\nBy default, all regions are disabled (all transfers are interpreted as non-cacheable)"]
            #[inline(always)]
            pub fn enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Region0Limit_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Region0Limit_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field defines transaction attributes for the region 0 and indicates how the transaction should be handled within a Cache Block:\n    \\[5\\] R:  Read Allocate\n    \\[4\\] W: Write Allocate\n    \\[3\\] L:   Lookup \n    \\[2\\] M:  Modifiable\n    \\[1\\] B:   Bufferable\n\nThe following ATTR values are supported:\n      5\'b00000 - Non-Cacheable, Non-Bufferable (reset value)                 - nCnB\n      5\'b00001 - Non-Cacheable,        Bufferable                                    - nCB\n      5\'b01110 - Cacheable,         Write Through,            Write Allocate  - WTWA\n      5\'b10110 - Cacheable,         Write Through, Read             Allocate  - WTRA\n      5\'b11110 - Cacheable,         Write Through, Read & Write Allocate  - WTRWA\n      5\'b01111 - Cacheable,         Write Back   ,              Write Allocate  - WBWA\n      5\'b10111 - Cacheable,         Write Back   ,  Read             Allocate  - WBRA\n      5\'b11111 - Cacheable,         Write Back   ,  Read & Write Allocate  - WBRWA\n\nIf region is enabled and transaction address is hitting the predefined region address range, corresponding ATTR field is used to overwrite transaction HPROT bits"]
            #[inline(always)]
            pub fn attr(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1f,
                1,
                0,
                u8,
                u8,
                Region0Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Region0Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the end address of a region 0 within a SMIF external memory address space\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region0Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region0Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region0Limit {
            #[inline(always)]
            fn default() -> Region0Limit {
                <crate::RegValueT<Region0Limit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region1Base_SPEC;
        impl crate::sealed::RegSpec for Region1Base_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 1 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region1Base = crate::RegValueT<Region1Base_SPEC>;

        impl Region1Base {
            #[doc = "Determines the base address of a region 1 within a SMIF external memory address space\n\nThe region 1 is hit when REGION1_LIMIT.ENABLE bit is set to 1 and transfer address is inside the range defined by REGION1_BASE.ADDR and REGION1_LIMIT.ADDR:\n        REGION1_BASE.ADDR <= address\\[26:12\\] <= REGION1_LIMIT.ADDR\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region1Base_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region1Base_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region1Base {
            #[inline(always)]
            fn default() -> Region1Base {
                <crate::RegValueT<Region1Base_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region1Limit_SPEC;
        impl crate::sealed::RegSpec for Region1Limit_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 1 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region1Limit = crate::RegValueT<Region1Limit_SPEC>;

        impl Region1Limit {
            #[doc = "Region 1 Enable\n\nBy default, all regions are disabled (all transfers are interpreted as non-cacheable)"]
            #[inline(always)]
            pub fn enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Region1Limit_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Region1Limit_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field defines transaction attributes for the region 1 and indicates how the transaction should be handled within a Cache Block:\n    \\[5\\] R:  Read Allocate\n    \\[4\\] W: Write Allocate\n    \\[3\\] L:   Lookup \n    \\[2\\] M:  Modifiable\n    \\[1\\] B:   Bufferable\n\nThe following ATTR values are supported:\n      5\'b00000 - Non-Cacheable, Non-Bufferable (reset value)                 - nCnB\n      5\'b00001 - Non-Cacheable,        Bufferable                                    - nCB\n      5\'b01110 - Cacheable,         Write Through,            Write Allocate  - WTWA\n      5\'b10110 - Cacheable,         Write Through, Read             Allocate  - WTRA\n      5\'b11110 - Cacheable,         Write Through, Read & Write Allocate  - WTRWA\n      5\'b01111 - Cacheable,         Write Back   ,              Write Allocate  - WBWA\n      5\'b10111 - Cacheable,         Write Back   ,  Read             Allocate  - WBRA\n      5\'b11111 - Cacheable,         Write Back   ,  Read & Write Allocate  - WBRWA\n\nIf region is enabled and transaction address is hitting the predefined region address range, corresponding ATTR field is used to overwrite transaction HPROT bits"]
            #[inline(always)]
            pub fn attr(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1f,
                1,
                0,
                u8,
                u8,
                Region1Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Region1Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the end address of a region 1 within a SMIF external memory address space\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region1Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region1Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region1Limit {
            #[inline(always)]
            fn default() -> Region1Limit {
                <crate::RegValueT<Region1Limit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region2Base_SPEC;
        impl crate::sealed::RegSpec for Region2Base_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 2 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region2Base = crate::RegValueT<Region2Base_SPEC>;

        impl Region2Base {
            #[doc = "Determines the base address of a region 2 within a SMIF external memory address space\n\nThe region 2 is hit when REGION2_LIMIT.ENABLE bit is set to 1 and transfer address is inside the range defined by REGION2_BASE.ADDR and REGION2_LIMIT.ADDR:\n        REGION2_BASE.ADDR <= address\\[26:12\\] <= REGION2_LIMIT.ADDR\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region2Base_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region2Base_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region2Base {
            #[inline(always)]
            fn default() -> Region2Base {
                <crate::RegValueT<Region2Base_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region2Limit_SPEC;
        impl crate::sealed::RegSpec for Region2Limit_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 2 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region2Limit = crate::RegValueT<Region2Limit_SPEC>;

        impl Region2Limit {
            #[doc = "Region 2 Enable\n\nBy default, all regions are disabled (all transfers are interpreted as non-cacheable)"]
            #[inline(always)]
            pub fn enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Region2Limit_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Region2Limit_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field defines transaction attributes for the region 2 and indicates how the transaction should be handled within a Cache Block:\n    \\[5\\] R:  Read Allocate\n    \\[4\\] W: Write Allocate\n    \\[3\\] L:   Lookup \n    \\[2\\] M:  Modifiable\n    \\[1\\] B:   Bufferable\n\nThe following ATTR values are supported:\n      5\'b00000 - Non-Cacheable, Non-Bufferable (reset value)                 - nCnB\n      5\'b00001 - Non-Cacheable,        Bufferable                                    - nCB\n      5\'b01110 - Cacheable,         Write Through,            Write Allocate  - WTWA\n      5\'b10110 - Cacheable,         Write Through, Read             Allocate  - WTRA\n      5\'b11110 - Cacheable,         Write Through, Read & Write Allocate  - WTRWA\n      5\'b01111 - Cacheable,         Write Back   ,              Write Allocate  - WBWA\n      5\'b10111 - Cacheable,         Write Back   ,  Read             Allocate  - WBRA\n      5\'b11111 - Cacheable,         Write Back   ,  Read & Write Allocate  - WBRWA\n\nIf region is enabled and transaction address is hitting the predefined region address range, corresponding ATTR field is used to overwrite transaction HPROT bits"]
            #[inline(always)]
            pub fn attr(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1f,
                1,
                0,
                u8,
                u8,
                Region2Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Region2Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the end address of a region 2 within a SMIF external memory address space\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region2Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region2Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region2Limit {
            #[inline(always)]
            fn default() -> Region2Limit {
                <crate::RegValueT<Region2Limit_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region3Base_SPEC;
        impl crate::sealed::RegSpec for Region3Base_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 3 Attributes - register 0; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region3Base = crate::RegValueT<Region3Base_SPEC>;

        impl Region3Base {
            #[doc = "Determines the base address of a region 3 within a SMIF external memory address space\n\nThe region 3 is hit when REGION3_LIMIT.ENABLE bit is set to 1 and transfer address is inside the range defined by REGION3_BASE.ADDR and REGION3_LIMIT.ADDR:\n        REGION3_BASE.ADDR <= address\\[26:12\\] <= REGION3_LIMIT.ADDR\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region3Base_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region3Base_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region3Base {
            #[inline(always)]
            fn default() -> Region3Base {
                <crate::RegValueT<Region3Base_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Region3Limit_SPEC;
        impl crate::sealed::RegSpec for Region3Limit_SPEC {
            type DataType = u32;
        }

        #[doc = "Region 3 Attributes - register 1; \nRegion attributes shall be changed exclusively while the SMIF is disabled, and the XIP interfaces are idle"]
        pub type Region3Limit = crate::RegValueT<Region3Limit_SPEC>;

        impl Region3Limit {
            #[doc = "Region 3 Enable\n\nBy default, all regions are disabled (all transfers are interpreted as non-cacheable)"]
            #[inline(always)]
            pub fn enable(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Region3Limit_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Region3Limit_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This field defines transaction attributes for the region 3 and indicates how the transaction should be handled within a Cache Block:\n    \\[5\\] R:  Read Allocate\n    \\[4\\] W: Write Allocate\n    \\[3\\] L:   Lookup \n    \\[2\\] M:  Modifiable\n    \\[1\\] B:   Bufferable\n\nThe following ATTR values are supported:\n      5\'b00000 - Non-Cacheable, Non-Bufferable (reset value)                 - nCnB\n      5\'b00001 - Non-Cacheable,        Bufferable                                    - nCB\n      5\'b01110 - Cacheable,         Write Through,            Write Allocate  - WTWA\n      5\'b10110 - Cacheable,         Write Through, Read             Allocate  - WTRA\n      5\'b11110 - Cacheable,         Write Through, Read & Write Allocate  - WTRWA\n      5\'b01111 - Cacheable,         Write Back   ,              Write Allocate  - WBWA\n      5\'b10111 - Cacheable,         Write Back   ,  Read             Allocate  - WBRA\n      5\'b11111 - Cacheable,         Write Back   ,  Read & Write Allocate  - WBRWA\n\nIf region is enabled and transaction address is hitting the predefined region address range, corresponding ATTR field is used to overwrite transaction HPROT bits"]
            #[inline(always)]
            pub fn attr(
                self,
            ) -> crate::common::RegisterField<
                1,
                0x1f,
                1,
                0,
                u8,
                u8,
                Region3Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    1,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    Region3Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Determines the end address of a region 3 within a SMIF external memory address space\n\nRegions are not allowed to overlap; it is SW responsibility to set BASE and LIMIT address values for enabled regions in a way that there is no overlap. HW is not having any protection and will not generate any notification/interrupt in case of wrong configuration"]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7fff,
                1,
                0,
                u16,
                u16,
                Region3Limit_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7fff,
                    1,
                    0,
                    u16,
                    u16,
                    Region3Limit_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Region3Limit {
            #[inline(always)]
            fn default() -> Region3Limit {
                <crate::RegValueT<Region3Limit_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "SMIF Cacheblock MPC"]
    #[non_exhaustive]
    pub struct _CacheblkAhb;

    #[doc = "SMIF Cacheblock MPC"]
    pub type CacheblkAhb = &'static _CacheblkAhb;

    unsafe impl ::core::marker::Sync for _CacheblkAhb {}
    impl _CacheblkAhb {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "MPC Memory Protection Controller registers"]
        #[inline(always)]
        pub const fn mpc(self) -> crate::smif::cache_block::cacheblk_ahb::Mpc {
            unsafe {
                crate::smif::cache_block::cacheblk_ahb::_Mpc::_svd2pac_from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _CacheblkAhb {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod cacheblk_ahb {
        #[allow(unused_imports)]
        use crate::common::*;

        #[doc = "MPC Memory Protection Controller registers"]
        #[non_exhaustive]
        pub struct _Mpc;

        #[doc = "MPC Memory Protection Controller registers"]
        pub type Mpc = &'static _Mpc;

        unsafe impl ::core::marker::Sync for _Mpc {}
        impl _Mpc {
            #[inline(always)]
            pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
                &*(ptr as *const _)
            }

            #[inline(always)]
            pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
                self as *const Self as *mut u8
            }

            #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
            #[inline(always)]
            pub const fn cfg(
                &self,
            ) -> &'static crate::common::Reg<mpc::Cfg_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::Cfg_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(0usize),
                    )
                }
            }

            #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
            #[inline(always)]
            pub const fn ctrl(
                &self,
            ) -> &'static crate::common::Reg<mpc::Ctrl_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::Ctrl_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(256usize),
                    )
                }
            }

            #[doc = "Max value of block-based index register"]
            #[inline(always)]
            pub const fn blk_max(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkMax_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::BlkMax_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(260usize),
                    )
                }
            }

            #[doc = "Block size & initialization in progress"]
            #[inline(always)]
            pub const fn blk_cfg(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkCfg_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::BlkCfg_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(264usize),
                    )
                }
            }

            #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
            #[inline(always)]
            pub const fn blk_idx(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkIdx_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::BlkIdx_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(268usize),
                    )
                }
            }

            #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
            #[inline(always)]
            pub const fn blk_lut(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkLut_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::BlkLut_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(272usize),
                    )
                }
            }

            #[doc = "Control register with lock bit and auto-increment only"]
            #[inline(always)]
            pub const fn rot_ctrl(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotCtrl_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotCtrl_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(512usize),
                    )
                }
            }

            #[doc = "Max value of block-based index register for ROT"]
            #[inline(always)]
            pub const fn rot_blk_max(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkMax_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkMax_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(520usize),
                    )
                }
            }

            #[doc = "Same as BLK_CFG"]
            #[inline(always)]
            pub const fn rot_blk_cfg(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkCfg_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkCfg_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(524usize),
                    )
                }
            }

            #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
            #[inline(always)]
            pub const fn rot_blk_idx(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkIdx_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkIdx_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(528usize),
                    )
                }
            }

            #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
            #[inline(always)]
            pub const fn rot_blk_pc(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkPc_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkPc_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(532usize),
                    )
                }
            }

            #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
            #[inline(always)]
            pub const fn rot_blk_lut(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkLut_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkLut_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(536usize),
                    )
                }
            }
        }

        unsafe impl AsPtr for _Mpc {
            fn as_ptr(&self) -> *mut u8 {
                self._svd2pac_as_ptr()
            }

            #[inline(always)]
            unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
                Self::_svd2pac_from_ptr(ptr)
            }
        }

        pub mod mpc {
            #[allow(unused_imports)]
            use crate::common::*;
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct Cfg_SPEC;
            impl crate::sealed::RegSpec for Cfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
            pub type Cfg = crate::RegValueT<Cfg_SPEC>;

            impl Cfg {
                #[doc = "Response Configuration for Security and PC violations\n0: Read-Zero Write Ignore (RAZ/WI)\n1: Bus Error"]
                #[inline(always)]
                pub fn response(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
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
            pub struct Ctrl_SPEC;
            impl crate::sealed::RegSpec for Ctrl_SPEC {
                type DataType = u32;
            }

            #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
            pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

            impl Ctrl {
                #[doc = "Auto-increment BLK_IDX by 1 for this protection context as a side effect of each read/write access to BLK_LUT"]
                #[inline(always)]
                pub fn auto_inc(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Security lockdown for this protection context. Software can set this bit but not clear it once set.  When set, write operations to BLK_LUT are not possible  from this protection context. Setting LOCK also blocks writes to CTRL itself (for that PC copy). All writes are ignored."]
                #[inline(always)]
                pub fn lock(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for Ctrl {
                #[inline(always)]
                fn default() -> Ctrl {
                    <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(256)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkMax_SPEC;
            impl crate::sealed::RegSpec for BlkMax_SPEC {
                type DataType = u32;
            }

            #[doc = "Max value of block-based index register"]
            pub type BlkMax = crate::RegValueT<BlkMax_SPEC>;

            impl BlkMax {
                #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; See product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    BlkMax_SPEC,
                    crate::common::R,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        BlkMax_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for BlkMax {
                #[inline(always)]
                fn default() -> BlkMax {
                    <crate::RegValueT<BlkMax_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkCfg_SPEC;
            impl crate::sealed::RegSpec for BlkCfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Block size & initialization in progress"]
            pub type BlkCfg = crate::RegValueT<BlkCfg_SPEC>;

            impl BlkCfg {
                #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ... up to 15: 1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn block_size(
                    self,
                ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, BlkCfg_SPEC, crate::common::R>
                {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        BlkCfg_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }

                #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to BLK_LUT is blocked (BLK_IDX increment is also ignored). The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
                #[inline(always)]
                pub fn init_in_progress(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkCfg_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<31,1,0,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
                }
            }
            impl ::core::default::Default for BlkCfg {
                #[inline(always)]
                fn default() -> BlkCfg {
                    <crate::RegValueT<BlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkIdx_SPEC;
            impl crate::sealed::RegSpec for BlkIdx_SPEC {
                type DataType = u32;
            }

            #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
            pub type BlkIdx = crate::RegValueT<BlkIdx_SPEC>;

            impl BlkIdx {
                #[doc = "Index value for accessing block-based lookup table using BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    BlkIdx_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        BlkIdx_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for BlkIdx {
                #[inline(always)]
                fn default() -> BlkIdx {
                    <crate::RegValueT<BlkIdx_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkLut_SPEC;
            impl crate::sealed::RegSpec for BlkLut_SPEC {
                type DataType = u32;
            }

            #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
            pub type BlkLut = crate::RegValueT<BlkLut_SPEC>;

            impl BlkLut {
                #[doc = "NS bit for block 0 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 1 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 2 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 3 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 4 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 5 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 6 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 7 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 8 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns8(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 9 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns9(
                    self,
                ) -> crate::common::RegisterFieldBool<9, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<9,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 10 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns10(
                    self,
                ) -> crate::common::RegisterFieldBool<10, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<10,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 11 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns11(
                    self,
                ) -> crate::common::RegisterFieldBool<11, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<11,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 12 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns12(
                    self,
                ) -> crate::common::RegisterFieldBool<12, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<12,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 13 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns13(
                    self,
                ) -> crate::common::RegisterFieldBool<13, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<13,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 14 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns14(
                    self,
                ) -> crate::common::RegisterFieldBool<14, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<14,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 15 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns15(
                    self,
                ) -> crate::common::RegisterFieldBool<15, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<15,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 16 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns16(
                    self,
                ) -> crate::common::RegisterFieldBool<16, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<16,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 17 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns17(
                    self,
                ) -> crate::common::RegisterFieldBool<17, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<17,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 18 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns18(
                    self,
                ) -> crate::common::RegisterFieldBool<18, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<18,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 19 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns19(
                    self,
                ) -> crate::common::RegisterFieldBool<19, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<19,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 20 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns20(
                    self,
                ) -> crate::common::RegisterFieldBool<20, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<20,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 21 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns21(
                    self,
                ) -> crate::common::RegisterFieldBool<21, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<21,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 22 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns22(
                    self,
                ) -> crate::common::RegisterFieldBool<22, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<22,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 23 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns23(
                    self,
                ) -> crate::common::RegisterFieldBool<23, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<23,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 24 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns24(
                    self,
                ) -> crate::common::RegisterFieldBool<24, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<24,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 25 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns25(
                    self,
                ) -> crate::common::RegisterFieldBool<25, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<25,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 26 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns26(
                    self,
                ) -> crate::common::RegisterFieldBool<26, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<26,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 27 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns27(
                    self,
                ) -> crate::common::RegisterFieldBool<27, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<27,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 28 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns28(
                    self,
                ) -> crate::common::RegisterFieldBool<28, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<28,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 29 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns29(
                    self,
                ) -> crate::common::RegisterFieldBool<29, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<29,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 30 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns30(
                    self,
                ) -> crate::common::RegisterFieldBool<30, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<30,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 31 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns31(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for BlkLut {
                #[inline(always)]
                fn default() -> BlkLut {
                    <crate::RegValueT<BlkLut_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotCtrl_SPEC;
            impl crate::sealed::RegSpec for RotCtrl_SPEC {
                type DataType = u32;
            }

            #[doc = "Control register with lock bit and auto-increment only"]
            pub type RotCtrl = crate::RegValueT<RotCtrl_SPEC>;

            impl RotCtrl {
                #[doc = "Auto-increment BLK_IDX by 1 for each read/write of ROT_BLK_LUT"]
                #[inline(always)]
                pub fn auto_inc(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, RotCtrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Security lockdown for the root-of-trust configuration registers. Software can set this bit but not clear it once set.  When set, write operations to ROT_BLK_LUT are not possible. Write is ignored."]
                #[inline(always)]
                pub fn lock(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, RotCtrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for RotCtrl {
                #[inline(always)]
                fn default() -> RotCtrl {
                    <crate::RegValueT<RotCtrl_SPEC> as RegisterValue<_>>::new(256)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkMax_SPEC;
            impl crate::sealed::RegSpec for RotBlkMax_SPEC {
                type DataType = u32;
            }

            #[doc = "Max value of block-based index register for ROT"]
            pub type RotBlkMax = crate::RegValueT<RotBlkMax_SPEC>;

            impl RotBlkMax {
                #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RotBlkMax_SPEC,
                    crate::common::R,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        RotBlkMax_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkMax {
                #[inline(always)]
                fn default() -> RotBlkMax {
                    <crate::RegValueT<RotBlkMax_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkCfg_SPEC;
            impl crate::sealed::RegSpec for RotBlkCfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Same as BLK_CFG"]
            pub type RotBlkCfg = crate::RegValueT<RotBlkCfg_SPEC>;

            impl RotBlkCfg {
                #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ...up to 15:1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn block_size(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkCfg_SPEC,
                    crate::common::R,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkCfg_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }

                #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to ROT_BLK_LUT is RAZWI. The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
                #[inline(always)]
                pub fn init_in_progress(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, RotBlkCfg_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<31,1,0,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
                }
            }
            impl ::core::default::Default for RotBlkCfg {
                #[inline(always)]
                fn default() -> RotBlkCfg {
                    <crate::RegValueT<RotBlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkIdx_SPEC;
            impl crate::sealed::RegSpec for RotBlkIdx_SPEC {
                type DataType = u32;
            }

            #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
            pub type RotBlkIdx = crate::RegValueT<RotBlkIdx_SPEC>;

            impl RotBlkIdx {
                #[doc = "Index value for accessing block-based lookup table using ROT_BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RotBlkIdx_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        RotBlkIdx_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkIdx {
                #[inline(always)]
                fn default() -> RotBlkIdx {
                    <crate::RegValueT<RotBlkIdx_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkPc_SPEC;
            impl crate::sealed::RegSpec for RotBlkPc_SPEC {
                type DataType = u32;
            }

            #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
            pub type RotBlkPc = crate::RegValueT<RotBlkPc_SPEC>;

            impl RotBlkPc {
                #[doc = "Specify PC values for ROT_BLK_IDX and ROT_BLK_LUT"]
                #[inline(always)]
                pub fn pc(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkPc_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkPc_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkPc {
                #[inline(always)]
                fn default() -> RotBlkPc {
                    <crate::RegValueT<RotBlkPc_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkLut_SPEC;
            impl crate::sealed::RegSpec for RotBlkLut_SPEC {
                type DataType = u32;
            }

            #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
            pub type RotBlkLut = crate::RegValueT<RotBlkLut_SPEC>;

            impl RotBlkLut {
                #[doc = "W/R/NS bits for block 0 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 1 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr1(
                    self,
                ) -> crate::common::RegisterField<
                    4,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        4,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 2 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr2(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 3 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr3(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 4 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr4(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 5 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr5(
                    self,
                ) -> crate::common::RegisterField<
                    20,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        20,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 6 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr6(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 7 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr7(
                    self,
                ) -> crate::common::RegisterField<
                    28,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        28,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkLut {
                #[inline(always)]
                fn default() -> RotBlkLut {
                    <crate::RegValueT<RotBlkLut_SPEC> as RegisterValue<_>>::new(0)
                }
            }
        }
    }
}

#[doc = "Serial Memory Interface"]
#[non_exhaustive]
pub struct _Core;

#[doc = "Serial Memory Interface"]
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

    #[doc = "Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<core::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<core::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Control 2"]
    #[inline(always)]
    pub const fn ctl2(&self) -> &'static crate::common::Reg<core::Ctl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Ctl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "DLP Delay Tap Select Register 0"]
    #[inline(always)]
    pub const fn dlp_delay_tap_sel0(
        &self,
    ) -> &'static crate::common::Reg<core::DlpDelayTapSel0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DlpDelayTapSel0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "DLP Delay Tap Select Register 1"]
    #[inline(always)]
    pub const fn dlp_delay_tap_sel1(
        &self,
    ) -> &'static crate::common::Reg<core::DlpDelayTapSel1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DlpDelayTapSel1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "DLP Control Register"]
    #[inline(always)]
    pub const fn dlp_ctl(
        &self,
    ) -> &'static crate::common::Reg<core::DlpCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DlpCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "DLP Status Register 0"]
    #[inline(always)]
    pub const fn dlp_status0(
        &self,
    ) -> &'static crate::common::Reg<core::DlpStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DlpStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "DLP Status Register 1"]
    #[inline(always)]
    pub const fn dlp_status1(
        &self,
    ) -> &'static crate::common::Reg<core::DlpStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::DlpStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Transmitter command FIFO status"]
    #[inline(always)]
    pub const fn tx_cmd_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<core::TxCmdFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::TxCmdFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Transmitter command MMIO FIFO status"]
    #[inline(always)]
    pub const fn tx_cmd_mmio_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<core::TxCmdMmioFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::TxCmdMmioFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "Transmitter command MMIO FIFO write"]
    #[inline(always)]
    pub const fn tx_cmd_mmio_fifo_wr(
        &self,
    ) -> &'static crate::common::Reg<core::TxCmdMmioFifoWr_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::TxCmdMmioFifoWr_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Transmitter data MMIO FIFO control"]
    #[inline(always)]
    pub const fn tx_data_mmio_fifo_ctl(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataMmioFifoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::TxDataMmioFifoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Transmitter data FIFO status"]
    #[inline(always)]
    pub const fn tx_data_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::TxDataFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Transmitter data MMIO FIFO status"]
    #[inline(always)]
    pub const fn tx_data_mmio_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataMmioFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::TxDataMmioFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
            )
        }
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    #[inline(always)]
    pub const fn tx_data_mmio_fifo_wr1(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataMmioFifoWr1_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::TxDataMmioFifoWr1_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(144usize),
            )
        }
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    #[inline(always)]
    pub const fn tx_data_mmio_fifo_wr2(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataMmioFifoWr2_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::TxDataMmioFifoWr2_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(148usize),
            )
        }
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    #[inline(always)]
    pub const fn tx_data_mmio_fifo_wr4(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataMmioFifoWr4_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::TxDataMmioFifoWr4_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(152usize),
            )
        }
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    #[inline(always)]
    pub const fn tx_data_mmio_fifo_wr1odd(
        &self,
    ) -> &'static crate::common::Reg<core::TxDataMmioFifoWr1Odd_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<core::TxDataMmioFifoWr1Odd_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(156usize),
            )
        }
    }

    #[doc = "Receiver data MMIO FIFO control"]
    #[inline(always)]
    pub const fn rx_data_mmio_fifo_ctl(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataMmioFifoCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::RxDataMmioFifoCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(192usize),
            )
        }
    }

    #[doc = "Receiver data MMIO FIFO status"]
    #[inline(always)]
    pub const fn rx_data_mmio_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataMmioFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::RxDataMmioFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(196usize),
            )
        }
    }

    #[doc = "Receiver data FIFO status"]
    #[inline(always)]
    pub const fn rx_data_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::RxDataFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(200usize),
            )
        }
    }

    #[doc = "Receiver data MMIO FIFO read"]
    #[inline(always)]
    pub const fn rx_data_mmio_fifo_rd1(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataMmioFifoRd1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::RxDataMmioFifoRd1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(208usize),
            )
        }
    }

    #[doc = "Receiver data MMIO FIFO read"]
    #[inline(always)]
    pub const fn rx_data_mmio_fifo_rd2(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataMmioFifoRd2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::RxDataMmioFifoRd2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(212usize),
            )
        }
    }

    #[doc = "Receiver data MMIO FIFO read"]
    #[inline(always)]
    pub const fn rx_data_mmio_fifo_rd4(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataMmioFifoRd4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::RxDataMmioFifoRd4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(216usize),
            )
        }
    }

    #[doc = "Receiver data MMIO FIFO silent read"]
    #[inline(always)]
    pub const fn rx_data_mmio_fifo_rd1_silent(
        &self,
    ) -> &'static crate::common::Reg<core::RxDataMmioFifoRd1Silent_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::RxDataMmioFifoRd1Silent_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(224usize),
            )
        }
    }

    #[doc = "Slow cache control"]
    #[inline(always)]
    pub const fn slow_ca_ctl(
        &self,
    ) -> &'static crate::common::Reg<core::SlowCaCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SlowCaCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "Slow cache command"]
    #[inline(always)]
    pub const fn slow_ca_cmd(
        &self,
    ) -> &'static crate::common::Reg<core::SlowCaCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::SlowCaCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "Fast cache control"]
    #[inline(always)]
    pub const fn fast_ca_ctl(
        &self,
    ) -> &'static crate::common::Reg<core::FastCaCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::FastCaCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(384usize),
            )
        }
    }

    #[doc = "Fast cache command"]
    #[inline(always)]
    pub const fn fast_ca_cmd(
        &self,
    ) -> &'static crate::common::Reg<core::FastCaCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::FastCaCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(392usize),
            )
        }
    }

    #[doc = "CRC Command"]
    #[inline(always)]
    pub const fn crc_cmd(
        &self,
    ) -> &'static crate::common::Reg<core::CrcCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::CrcCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1536usize),
            )
        }
    }

    #[doc = "CRC input 0"]
    #[inline(always)]
    pub const fn crc_input0(
        &self,
    ) -> &'static crate::common::Reg<core::CrcInput0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::CrcInput0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1568usize),
            )
        }
    }

    #[doc = "CRC input 1"]
    #[inline(always)]
    pub const fn crc_input1(
        &self,
    ) -> &'static crate::common::Reg<core::CrcInput1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::CrcInput1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1572usize),
            )
        }
    }

    #[doc = "CRC output"]
    #[inline(always)]
    pub const fn crc_output(
        &self,
    ) -> &'static crate::common::Reg<core::CrcOutput_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::CrcOutput_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1600usize),
            )
        }
    }

    #[doc = "Interrupt register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<core::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1984usize),
            )
        }
    }

    #[doc = "Interrupt set register"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<core::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1988usize),
            )
        }
    }

    #[doc = "Interrupt mask register"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<core::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1992usize),
            )
        }
    }

    #[doc = "Interrupt masked register"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<core::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<core::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1996usize),
            )
        }
    }

    #[doc = "DLL IDAC ( when DLL runs in open loop, selects the delay of the delay line)"]
    #[inline(always)]
    pub const fn dll_idac(
        &self,
    ) -> &'static crate::common::Reg<core::DllIdac_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DllIdac_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2008usize),
            )
        }
    }

    #[doc = "DLL IVR (Contol Output Voltage of internal Voltage Regulator )"]
    #[inline(always)]
    pub const fn dll_ivr(
        &self,
    ) -> &'static crate::common::Reg<core::DllIvr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<core::DllIvr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2012usize),
            )
        }
    }

    #[doc = "Cryptography registers (one set for each key)"]
    #[inline(always)]
    pub fn smif_crypto(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::smif::core::_SmifCrypto, 4, 0x80> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x200usize))
        }
    }

    #[doc = "Device (only used for XIP acceses)"]
    #[inline(always)]
    pub fn device(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::smif::core::_Device, 4, 0x80> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }

    #[doc = "Serial Memory Interface"]
    #[inline(always)]
    pub const fn axi(self) -> crate::smif::core::Axi {
        unsafe {
            crate::smif::core::_Axi::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(12288usize))
        }
    }

    #[doc = "IO Matrix (IOM)"]
    #[inline(always)]
    pub const fn smif_hsiom(self) -> crate::smif::core::SmifHsiom {
        unsafe {
            crate::smif::core::_SmifHsiom::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(16384usize))
        }
    }

    #[doc = "IO port control/configuration"]
    #[inline(always)]
    pub const fn smif_gpio(self) -> crate::smif::core::SmifGpio {
        unsafe {
            crate::smif::core::_SmifGpio::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(65536usize))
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
    pub struct Ctl_SPEC;
    impl crate::sealed::RegSpec for Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Control"]
    pub type Ctl = crate::RegValueT<Ctl_SPEC>;

    impl Ctl {
        #[doc = "Mode of operation.\n\nNote: this field should only be changed when the IP is disabled or when STATUS.BUSY is \'0\' and SW should not be executing from the XIP interface or MMIO interface."]
        #[inline(always)]
        pub fn xip_mode(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1,
            1,
            0,
            ctl::XipMode,
            ctl::XipMode,
            Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1,
                1,
                0,
                ctl::XipMode,
                ctl::XipMode,
                Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Specifies the minimum duration of SPI deselection (\'spi_select_out\\[\\]\' is high/\'1\') in between SPI transfers:\n\'0\': 1 memory interface clock cycle.\n\'1\': 2 memory interface clock cycles.\n\'2\': 3 memory interface clock cycles.\n\'3\': 4 memory interface clock cycles.\n\'4\': 5 memory interface clock cycles.\n\'5\': 6 memory interface clock cycles.\n\'6\': 7 memory interface clock cycles.\n\'7\': 8 memory interface clock cycles.\n\nDuring SPI deselection, \'spi_select_out\\[\\]\' are \'1\'/inactive, \'spi_data_out\\[\\]\' are \'1\' and \'spi_clk_out\' is \'0\'/inactive."]
        #[inline(always)]
        pub fn deselect_delay(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the duration between \'spi_select_out\\[\\]\' activating (going low) to the first \'spi_clk_out\' rising edge before considering any MDL delay due to CTL2.MDL_TAP_SEL.  Subtract that delay from the below values, plus allow some margin for combinatorial variances between spi_select_out\\[\\] and spi_clk_out.  i.e., if after subtracting the MDL delay the timing would barely meet the memory datasheet requirement then it is recommended to go to the next higher setting.  These values apply for DDR mode, or SDR mode with CTL2.TX_SDR_EXTRA_SETUP=0.  For SDR mode with CTL2.TX_SDR_EXTRA_SETUP=1 add 1 PLL clock cycle to these values.  DDR or SDR mode is determined by the mode of the first phase of the transaction.\n\n\'0\': 2 PLL clock cycles\n\'1\': 2 PLL clock cycles + 1 memory interface clock cycles\n\'2\': 2 PLL clock cycles + 2 memory interface clock cycles\n\'3\': 2 PLL clock cycles + 3 memory interface clock cycles"]
        #[inline(always)]
        pub fn select_setup_delay(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies the duration between the last \'spi_clk_out\' falling edge and \'spi_select_out\\[\\]\' deactivating (going high) before considering any MDL delay due to CTL2.MDL_TAP_SEL.  Add that delay to the below values, plus allow some margin for combinatorial variances between spi_select_out\\[\\] and spi_clk_out.  i.e., if after adding the MDL delay the timing would barely meet the memory datasheet requirement then it is recommended to go to the next higher setting.  These values apply for DDR mode, or SDR mode with CTL2.TX_SDR_EXTRA_SETUP=0.  For SDR mode with CTL2.TX_SDR_EXTRA_SETUP=1 subtract 1 PLL clock cycle from these values.  DDR or SDR mode is determined by the mode of the last phase of the transaction.\n\n\'0\': 1 memory interface clock cycle + CTL2.CLKOUT_DIV adjustment\n\'1\': 2 memory interface clock cycles + CTL2.CLKOUT_DIV adjustment\n\'2\': 3 memory interface clock cycles + CTL2.CLKOUT_DIV adjustment\n\'3\': 4 memory interface clock cycles + CTL2.CLKOUT_DIV adjustment\n\nFor the following settings of CTL2.CLKOUT_DIV apply these adjustments to the above:\n0 (DIV2): subtract 1 PLL clock cycle\n1 (DIV4): no adjustment needed\n2 (DIV8): add 2 PLL clock cycles\n3 (DIV16): add 6 PLL clock cycles"]
        #[inline(always)]
        pub fn select_hold_delay(
            self,
        ) -> crate::common::RegisterField<22, 0x3, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<22,0x3,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Specifies what happens for MMIO interface read accesses to an empty RX data FIFO or to a full TX format/data FIFO.\n\nThis field is not used for test controller accesses."]
        #[inline(always)]
        pub fn block(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x1,
            1,
            0,
            ctl::Block,
            ctl::Block,
            Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x1,
                1,
                0,
                ctl::Block,
                ctl::Block,
                Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Specifies the clock source for \'clk_if\'.  Must be 0 (clk_pll_normal) before entering DeepSleep; can be returned to 1 (clk_pll_direct) afterwards.\n\'0\': clk_pll_normal is used to create clk_if\n\'1\': clk_pll_direct is used to create clk_if"]
        #[inline(always)]
        pub fn clock_if_sel(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "SMIF core enable:\n\'0\': Disabled. All non-retention registers are reset to their default value when this SMIF core is disabled. When this SMIF core is disabled, the XIP accesses produce AHB-Lite bus errors and AXI error responses.\n\'1\': Enabled.\n\nNotes: \n- Before disabling or resetting this SMIF core, SW should ensure that this SMIF core is NOT busy (STATUS.BUSY is \'0\'), otherwise illegal interface transfers may occur.\n- After CTL.ENABLED is set to 1 it takes up to 20 clk_if cycles until the memory interface registers are realeased from reset.\n- The DLL is powered up when CTL.ENABLED is set to 1  (if CTL2.BYPASS_MODE is 0 in mxs22 design).  In closed loop mode, it takes maximum 8us for the DLL to stabilize and lock to the freerunning PLL clock at which point STATUS.DLL_LOCKED and INTR.DLL_LOCK will be set. In open loop mode, the lock signal is asserted 261 clk_pll cycles after the DLL is enabled in s22 design.\nIn mxs40 design, Wait another 4us beyond that before executing any transactions on the memory interface; the MDL and SDLs require that extra time after the lock indication to reach their final stable delay values."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterField<
            31,
            0x1,
            1,
            0,
            ctl::Enabled,
            ctl::Enabled,
            Ctl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                31,
                0x1,
                1,
                0,
                ctl::Enabled,
                ctl::Enabled,
                Ctl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Ctl {
        #[inline(always)]
        fn default() -> Ctl {
            <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(5242880)
        }
    }
    pub mod ctl {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct XipMode_SPEC;
        pub type XipMode = crate::EnumBitfieldStruct<u8, XipMode_SPEC>;
        impl XipMode {
            #[doc = "\'0\': MMIO mode. Individual MMIO accesses to TX and RX FIFOs are used to generate a sequence of SPI transfers. This mode of operation allows for large flexibility in terms of the SPI transfers that can be generated."]
            pub const MMIO_MODE: Self = Self::new(0);

            #[doc = "\'\'1\': Arbitration mode. Arbitrates XIP vs. MMIO SPI/xSPI accesses such that any ongoing, pending, or \'merged\' transactions on XIP always take priority over any MMIO accesses to the device.  However, if an MMIO access is in process it cannot be interrupted until it completes (as defined by sending the \'last command\' via TX_CMD_MMIO_FIFO_WR).  If MMIO accesses are not happening at all, though, then the XIP accesses endure no extra arbitration latency."]
            pub const ARB_MODE: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Block_SPEC;
        pub type Block = crate::EnumBitfieldStruct<u8, Block_SPEC>;
        impl Block {
            #[doc = "0\': Generate an AHB-Lite bus error. This option is useful when SW decides to use polling on STATUS.TR_BUSY to determine if a interface transfer is no longer busy (transfer is completed). This option adds SW complexity, but limits the number of AHB-Lite wait states (and limits ISR latency)."]
            pub const BUS_ERROR: Self = Self::new(0);

            #[doc = "1\': Introduce wait states. This setting potentially locks up the AHB-Lite infrastructure and may increase the CPU interrupt latency.This option is useful when SW performs TX/RX data FIFO accesses immediately after a command is setup using the TX format FIFO. This option has low SW complexity, but may result in a significant number of AHB-Lite wait states (and may increase ISR latency).  This can be particularly true if ARB_MODE=1 and an MMIO access must wait a potentially long time behind a XIP access."]
            pub const WAIT_STATES: Self = Self::new(1);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct Enabled_SPEC;
        pub type Enabled = crate::EnumBitfieldStruct<u8, Enabled_SPEC>;
        impl Enabled {
            #[doc = "N/A"]
            pub const DISABLED: Self = Self::new(0);

            #[doc = "N/A"]
            pub const ENABLED: Self = Self::new(1);
        }
    }
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "Status"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "DLL lock status  signal\n0: DLL not locked\n1b: DLL locked (also set to 1b after entering open-loop mode)\nOnce the reference clock to the DLL is stable and the DLL is powered (CTL.ENABLED=1), the DLL should lock within 8us.  The lock time will also be incurred when transitioning from DeepSleep to Active.  Wait another 4us beyond the lock indication before executing any transactions on the memory interface; the MDL and SDLs require that extra time after the lock indication to reach their final stable delay values.\n\nIf the DLL suddenly becomes unlocked then the TX interface will be held in reset to prevent any further transactions to the memory.  The block should be disabled (CTL.ENABLED=0) to reset all other non-retention registers.  Any data in the internal FIFOs will be lost.  The DLL suddenly unlocking is considered an unusual event that would only occur if the reference clock to the DLL had a sudden change in frequency, which should only happen at the direction of SW.  When transitioning to DeepSleep the DLL will naturally unlock.  However, upon returning to Active all non-retention registers are reset and thus disabling the block to enact that reset is not necessary."]
        #[inline(always)]
        pub fn dll_locked(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "AHB Cache, AXI interface, cryptography, XIP, device interface, MPC (if present) initialization, or any other key logic busy in the IP:\n\'0\': not busy\n\'1\': busy\nWhen BUSY is \'0\', the IP can be safely disabled without:\n- the potential loss of transient write data.\n- the potential risk of aborting an inflight SPI device interface transfer.\n- disrupting MPC (if present) initialization\nWhen BUSY is \'0\', the mode of operation (ARB_MODE or MMIO_MODE) can be safely changed."]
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
    pub struct Ctl2_SPEC;
    impl crate::sealed::RegSpec for Ctl2_SPEC {
        type DataType = u32;
    }

    #[doc = "Control 2"]
    pub type Ctl2 = crate::RegValueT<Ctl2_SPEC>;

    impl Ctl2 {
        #[doc = "Set according to the PLL clock frequency that feeds the DLL: speed mode control\nspeed mode control\n00b: 150-192MHz (default)\n01b: 193-245MHz\n10b: 246-313MHz\n11b: 314 - 400MHz"]
        #[inline(always)]
        pub fn dll_speed_mode(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "operate the DLL in open loop mode (frequency < 150MHz)\n0b: DLL tries to lock (150MHz - 400MHz) (default)\n1b: DLL runs in open loop. DLL does not try to lock when open loop mode is selected independent of the frequency of the input clock."]
        #[inline(always)]
        pub fn dll_openloop_enable(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Ctl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Ctl2_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Bypass DLL in lower frequencies\n0b: DLL is enabled if CTL.EN = 1 and not bypassed\n1b: DLL is disabled independent of CTL.EN and bypassed"]
        #[inline(always)]
        pub fn dll_bypass_mode(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Ctl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Ctl2_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The clock out to the memory is a divided version of the MDL clock out:\n0: divide by 2\n1: divide by 4\n2: divide by 8\n3: divide by 16"]
        #[inline(always)]
        pub fn clkout_div(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bypass MDL only. Transmit clock is generated from clk_pll and transmit data is clocked with inverted clk_pll. DLL is enabled because SDL phases are needed for receive data.\n0b: MDL is not bypassed\n1b: MDL is bypassed"]
        #[inline(always)]
        pub fn dll_mdl_bypass_mode(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Ctl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6, 1, 0, Ctl2_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "When set to 1, is used to block the TX logic reset that is generated when the DLL unlocks.\n0b: Reset the TX logic when DLL unlocks\n1b: Ignore the DLL unlock, do not reset the TX logic"]
        #[inline(always)]
        pub fn dll_ignore_lock(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Ctl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7, 1, 0, Ctl2_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Determines the relative amount of delay through the MDL for the reference clock in terms of the number of tap delays.  There are 16 MDL taps that evenly divide the reference clock period into 16 delay steps.\nSetting 0 constitutes 1 tap delay, setting 1 constitutes 2 tap delays, etc., setting 15 constitutes 16 tap delays (which is effectively a full MDL reference clock period).  Tap delay 15 is only verified in openloop mode as it can\'t send data reliably in functional simulations."]
        #[inline(always)]
        pub fn mdl_tap_sel(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Gating period of the digital logic\n000b: 2 clock cycles -- use only in burn-in\n001b: 4 clock cycles -- don\'t use\n010b: 8 clock cycles -- don\'t use\n011b: 16 clock cycles\n100b: 24 clock cycles\n101b: 32 clock cycles (default)\n110b: 40 clock cycles\n111b: 48 clock cycles"]
        #[inline(always)]
        pub fn dll_gating_period(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "value for the unlock counter\n000b: 8\n001b: 16 (default)\n010b: 24\n011b: 32\n100b: 64\n101b: 128\n110b: 256\n111b: 1023"]
        #[inline(always)]
        pub fn dll_unlock_value(
            self,
        ) -> crate::common::RegisterField<15, 0x7, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x7,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "number of LSBs which are skipped for loop regulation\n00b: 0 (default)\n01b: 1\n10b: 2\n11b: 3"]
        #[inline(always)]
        pub fn dll_skip_lsb(
            self,
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Determines the receive capture mode:\n0: Normal SPI without DLP\n1: Normal SPI with DLP\n2: Hyperbus / xSPI / Octal SPI w/DQS                                                  \n\nWhen using RX_CAPTURE_MODE=2:\n1) DEVICE.RX_CAPTURE_CONFIG.DDR_PIPELINE_POS_DAT must be set to 1\n2) DEVICE.RX_CAPTURE_CONFIG.DDR_SWAP_BYTES MMIO programming is ignored, bytes are always swapped as if set to 1."]
        #[inline(always)]
        pub fn rx_capture_mode(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Determines how long the design should wait after sending the last clock out to the memory interface before \'chase\' clocks should be created internally to push remainder data in the interface pipeline into the RX FIFO.  Lesser numbers allow for shorter deselect cycles between packets, but if the time is too short then the chase clocks will interfere with the normal capture clock from the last clock cycle from the memory interface (whether it is feedback or RWDS).  So a proper balance must be struck.  The default value is expected to work for all situations.  Other values are there as a backup plan in case something more aggressive can be achieved or whether something even more conservative should be used."]
        #[inline(always)]
        pub fn rx_chase_margin(
            self,
        ) -> crate::common::RegisterField<22, 0x3, 1, 0, u8, u8, Ctl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<22,0x3,1,0,u8,u8,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "This field is only applicable in SDR transmit mode.\n0: transmit data is launched nominally 1 PLL clock period ahead of the rising edge of the clock out to the memory\n1: transmit data is launched nominally 2 PLL clock periods ahead of the rising edge of the clock out to the memory"]
        #[inline(always)]
        pub fn tx_sdr_extra_setup(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,Ctl2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Ctl2 {
        #[inline(always)]
        fn default() -> Ctl2 {
            <crate::RegValueT<Ctl2_SPEC> as RegisterValue<_>>::new(8441856)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DlpDelayTapSel0_SPEC;
    impl crate::sealed::RegSpec for DlpDelayTapSel0_SPEC {
        type DataType = u32;
    }

    #[doc = "DLP Delay Tap Select Register 0"]
    pub type DlpDelayTapSel0 = crate::RegValueT<DlpDelayTapSel0_SPEC>;

    impl DlpDelayTapSel0 {
        #[doc = "DLP tap selection for the IP\'s spi_data\\[0\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nIn SDR mode:  The upper 4 bits of this field are zero, while the lower 4 bits represent the winning tap selection for all received bits on this data line.\nIn DDR mode:  The upper 4 bits of this field represent the winning tap selection for the bits received in the MSB data of the DDR pair, while the lower 4 bits represent the winning tap selection for the bits received in the LSB data of the DDR pair on this data line.\nA \'winning tap selection\' in either case is mapped as {tap15 of neg SDL, tap13 of neg SDL,..., tap1 of neg SDL, tap15 of pos SDL, tap13 of pos SDL,..., tap1 of pos SDL} for values 15 to 0, respectively."]
        #[inline(always)]
        pub fn data_bit0_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel0_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel0_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Delay line tap selection for the IP\'s spi_data\\[1\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit1_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel0_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel0_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Delay line tap selection for the IP\'s spi_data\\[2\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit2_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel0_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel0_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Delay line tap selection for the IP\'s spi_data\\[3\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit3_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel0_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel0_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DlpDelayTapSel0 {
        #[inline(always)]
        fn default() -> DlpDelayTapSel0 {
            <crate::RegValueT<DlpDelayTapSel0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DlpDelayTapSel1_SPEC;
    impl crate::sealed::RegSpec for DlpDelayTapSel1_SPEC {
        type DataType = u32;
    }

    #[doc = "DLP Delay Tap Select Register 1"]
    pub type DlpDelayTapSel1 = crate::RegValueT<DlpDelayTapSel1_SPEC>;

    impl DlpDelayTapSel1 {
        #[doc = "Delay line tap selection for the IP\'s spi_data\\[4\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit4_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Delay line tap selection for the IP\'s spi_data\\[5\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit5_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Delay line tap selection for the IP\'s spi_data\\[6\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit6_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Delay line tap selection for the IP\'s spi_data\\[7\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
        #[inline(always)]
        pub fn data_bit7_tap_sel(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            DlpDelayTapSel1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                DlpDelayTapSel1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DlpDelayTapSel1 {
        #[inline(always)]
        fn default() -> DlpDelayTapSel1 {
            <crate::RegValueT<DlpDelayTapSel1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DlpCtl_SPEC;
    impl crate::sealed::RegSpec for DlpCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "DLP Control Register"]
    pub type DlpCtl = crate::RegValueT<DlpCtl_SPEC>;

    impl DlpCtl {
        #[doc = "Data Learning Pattern"]
        #[inline(always)]
        pub fn dlp(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, DlpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,DlpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Size of data learning pattern as such:\n\'0\': 1 bit\n...\n\'15\': 16 bit.\n\nIf CTL2.RX_CAPTURE_MODE=1 then the DLP_SIZE+1 LSBs of the expected data learning pattern (DLP\\[DLP_SIZE:0\\]) are compared with the data learning pattern generated by the memory device and captured during the last latency / dummy cycles of a memory read transfer.\n\nNote: For DDR read data transfers the size of the DLP must be an even number, i.e. DLP_SIZE must be an odd number."]
        #[inline(always)]
        pub fn dlp_size(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, DlpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,DlpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Determines when the DLP_WARNING interrupt cause field is set:\n- DLP_WARNING is set when the number of delay line taps resulting to a correctly captured DLP is less than DLP_WARNING_LEVEL for at least one input data line\n\nNote: To provide a margin in both directions relatively to the selected middle tap at least 3 delay line taps have to result into a correctly captured DLP, i.e. the DLP_WARNING_LEVEL has to be set to greater or equal 3."]
        #[inline(always)]
        pub fn dlp_warning_level(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, DlpCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,DlpCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DlpCtl {
        #[inline(always)]
        fn default() -> DlpCtl {
            <crate::RegValueT<DlpCtl_SPEC> as RegisterValue<_>>::new(50790400)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DlpStatus0_SPEC;
    impl crate::sealed::RegSpec for DlpStatus0_SPEC {
        type DataType = u32;
    }

    #[doc = "DLP Status Register 0"]
    pub type DlpStatus0 = crate::RegValueT<DlpStatus0_SPEC>;

    impl DlpStatus0 {
        #[doc = "In SDR mode:  Number of delay line taps for the IP\'s spi_data\\[0\\] (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL) with correctly captured DLP in last read transaction.  Legal values: 0 to 16.\nIn DDR mode:  Similar to SDR except the MSB and LSB data of the DDR pair are evaluated separately and this field reflects the least number of successful taps between those two evaluations."]
        #[inline(always)]
        pub fn data_bit0(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, DlpStatus0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,DlpStatus0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[1\\]"]
        #[inline(always)]
        pub fn data_bit1(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, DlpStatus0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,DlpStatus0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[2\\]"]
        #[inline(always)]
        pub fn data_bit2(
            self,
        ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, DlpStatus0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x1f,1,0,u8,u8,DlpStatus0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[3\\]"]
        #[inline(always)]
        pub fn data_bit3(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, DlpStatus0_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,DlpStatus0_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DlpStatus0 {
        #[inline(always)]
        fn default() -> DlpStatus0 {
            <crate::RegValueT<DlpStatus0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DlpStatus1_SPEC;
    impl crate::sealed::RegSpec for DlpStatus1_SPEC {
        type DataType = u32;
    }

    #[doc = "DLP Status Register 1"]
    pub type DlpStatus1 = crate::RegValueT<DlpStatus1_SPEC>;

    impl DlpStatus1 {
        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[4\\]"]
        #[inline(always)]
        pub fn data_bit4(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, DlpStatus1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,DlpStatus1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[5\\]"]
        #[inline(always)]
        pub fn data_bit5(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, DlpStatus1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,DlpStatus1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[6\\]"]
        #[inline(always)]
        pub fn data_bit6(
            self,
        ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, DlpStatus1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x1f,1,0,u8,u8,DlpStatus1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Same as the DATA_BIT0 description except for spi_data\\[7\\]"]
        #[inline(always)]
        pub fn data_bit7(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, DlpStatus1_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,DlpStatus1_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DlpStatus1 {
        #[inline(always)]
        fn default() -> DlpStatus1 {
            <crate::RegValueT<DlpStatus1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxCmdFifoStatus_SPEC;
    impl crate::sealed::RegSpec for TxCmdFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter command FIFO status"]
    pub type TxCmdFifoStatus = crate::RegValueT<TxCmdFifoStatus_SPEC>;

    impl TxCmdFifoStatus {
        #[doc = "Number of entries that are used in the TX command FIFO. Legal range: \\[0, 8\\]."]
        #[inline(always)]
        pub fn used4(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            TxCmdFifoStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                TxCmdFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxCmdFifoStatus {
        #[inline(always)]
        fn default() -> TxCmdFifoStatus {
            <crate::RegValueT<TxCmdFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxCmdMmioFifoStatus_SPEC;
    impl crate::sealed::RegSpec for TxCmdMmioFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter command MMIO FIFO status"]
    pub type TxCmdMmioFifoStatus = crate::RegValueT<TxCmdMmioFifoStatus_SPEC>;

    impl TxCmdMmioFifoStatus {
        #[doc = "Number of entries that are used in the TX command MMIO FIFO. Legal range: \\[0, 8\\]."]
        #[inline(always)]
        pub fn used4(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            TxCmdMmioFifoStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                TxCmdMmioFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxCmdMmioFifoStatus {
        #[inline(always)]
        fn default() -> TxCmdMmioFifoStatus {
            <crate::RegValueT<TxCmdMmioFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxCmdMmioFifoWr_SPEC;
    impl crate::sealed::RegSpec for TxCmdMmioFifoWr_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter command MMIO FIFO write"]
    pub type TxCmdMmioFifoWr = crate::RegValueT<TxCmdMmioFifoWr_SPEC>;

    impl TxCmdMmioFifoWr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn data27(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7ffffff,
            1,
            0,
            u32,
            u32,
            TxCmdMmioFifoWr_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0x7ffffff,
                1,
                0,
                u32,
                u32,
                TxCmdMmioFifoWr_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxCmdMmioFifoWr {
        #[inline(always)]
        fn default() -> TxCmdMmioFifoWr {
            <crate::RegValueT<TxCmdMmioFifoWr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataMmioFifoCtl_SPEC;
    impl crate::sealed::RegSpec for TxDataMmioFifoCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data MMIO FIFO control"]
    pub type TxDataMmioFifoCtl = crate::RegValueT<TxDataMmioFifoCtl_SPEC>;

    impl TxDataMmioFifoCtl {
        #[doc = "Determines when the TX data MMIO FIFO \'tr_tx_req\' trigger is activated:\n- Trigger is active when TX_DATA_MMIO FIFO_STATUS.USED < TRIGGER_LEVEL."]
        #[inline(always)]
        pub fn tx_trigger_level(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataMmioFifoCtl {
        #[inline(always)]
        fn default() -> TxDataMmioFifoCtl {
            <crate::RegValueT<TxDataMmioFifoCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataFifoStatus_SPEC;
    impl crate::sealed::RegSpec for TxDataFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data FIFO status"]
    pub type TxDataFifoStatus = crate::RegValueT<TxDataFifoStatus_SPEC>;

    impl TxDataFifoStatus {
        #[doc = "Number of entries that are used in the TX data FIFO. Legal range: \\[0, 8\\]."]
        #[inline(always)]
        pub fn used4(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            TxDataFifoStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                TxDataFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataFifoStatus {
        #[inline(always)]
        fn default() -> TxDataFifoStatus {
            <crate::RegValueT<TxDataFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataMmioFifoStatus_SPEC;
    impl crate::sealed::RegSpec for TxDataMmioFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data MMIO FIFO status"]
    pub type TxDataMmioFifoStatus = crate::RegValueT<TxDataMmioFifoStatus_SPEC>;

    impl TxDataMmioFifoStatus {
        #[doc = "Number of entries that are used in the TX data MMIO FIFO. Legal range: \\[0, 8\\]."]
        #[inline(always)]
        pub fn used4(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataMmioFifoStatus {
        #[inline(always)]
        fn default() -> TxDataMmioFifoStatus {
            <crate::RegValueT<TxDataMmioFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataMmioFifoWr1_SPEC;
    impl crate::sealed::RegSpec for TxDataMmioFifoWr1_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    pub type TxDataMmioFifoWr1 = crate::RegValueT<TxDataMmioFifoWr1_SPEC>;

    impl TxDataMmioFifoWr1 {
        #[doc = "TX data (written to TX data MMIO FIFO)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr1_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr1_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataMmioFifoWr1 {
        #[inline(always)]
        fn default() -> TxDataMmioFifoWr1 {
            <crate::RegValueT<TxDataMmioFifoWr1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataMmioFifoWr2_SPEC;
    impl crate::sealed::RegSpec for TxDataMmioFifoWr2_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    pub type TxDataMmioFifoWr2 = crate::RegValueT<TxDataMmioFifoWr2_SPEC>;

    impl TxDataMmioFifoWr2 {
        #[doc = "TX data (written to TX data MMIO FIFO, first byte)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr2_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr2_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }

        #[doc = "TX data (written to TX data MMIO FIFO, second byte)."]
        #[inline(always)]
        pub fn data1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr2_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr2_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataMmioFifoWr2 {
        #[inline(always)]
        fn default() -> TxDataMmioFifoWr2 {
            <crate::RegValueT<TxDataMmioFifoWr2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataMmioFifoWr4_SPEC;
    impl crate::sealed::RegSpec for TxDataMmioFifoWr4_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    pub type TxDataMmioFifoWr4 = crate::RegValueT<TxDataMmioFifoWr4_SPEC>;

    impl TxDataMmioFifoWr4 {
        #[doc = "TX data (written to TX data MMIO FIFO, first byte)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr4_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr4_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }

        #[doc = "TX data (written to TX data MMIO FIFO, second byte)."]
        #[inline(always)]
        pub fn data1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr4_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr4_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }

        #[doc = "TX data (written to TX data MMIO FIFO, third byte)."]
        #[inline(always)]
        pub fn data2(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr4_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr4_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }

        #[doc = "TX data (written to TX data MMIO FIFO, fourth byte)."]
        #[inline(always)]
        pub fn data3(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr4_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr4_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataMmioFifoWr4 {
        #[inline(always)]
        fn default() -> TxDataMmioFifoWr4 {
            <crate::RegValueT<TxDataMmioFifoWr4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TxDataMmioFifoWr1Odd_SPEC;
    impl crate::sealed::RegSpec for TxDataMmioFifoWr1Odd_SPEC {
        type DataType = u32;
    }

    #[doc = "Transmitter data MMIO FIFO write"]
    pub type TxDataMmioFifoWr1Odd = crate::RegValueT<TxDataMmioFifoWr1Odd_SPEC>;

    impl TxDataMmioFifoWr1Odd {
        #[doc = "TX data (written to TX data MMIO FIFO)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            TxDataMmioFifoWr1Odd_SPEC,
            crate::common::W,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                TxDataMmioFifoWr1Odd_SPEC,
                crate::common::W,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TxDataMmioFifoWr1Odd {
        #[inline(always)]
        fn default() -> TxDataMmioFifoWr1Odd {
            <crate::RegValueT<TxDataMmioFifoWr1Odd_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataMmioFifoCtl_SPEC;
    impl crate::sealed::RegSpec for RxDataMmioFifoCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data MMIO FIFO control"]
    pub type RxDataMmioFifoCtl = crate::RegValueT<RxDataMmioFifoCtl_SPEC>;

    impl RxDataMmioFifoCtl {
        #[doc = "Determines when RX data FIFO \'tr_rx_req\' trigger is activated:\n- Trigger is active when RX_DATA_MMIO_FIFO_STATUS.USED > TRIGGER_LEVEL."]
        #[inline(always)]
        pub fn rx_trigger_level(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x7,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x7,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxDataMmioFifoCtl {
        #[inline(always)]
        fn default() -> RxDataMmioFifoCtl {
            <crate::RegValueT<RxDataMmioFifoCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataMmioFifoStatus_SPEC;
    impl crate::sealed::RegSpec for RxDataMmioFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data MMIO FIFO status"]
    pub type RxDataMmioFifoStatus = crate::RegValueT<RxDataMmioFifoStatus_SPEC>;

    impl RxDataMmioFifoStatus {
        #[doc = "Number of entries that are used in the RX data MMIO FIFO. Legal range: \\[0, 8\\]."]
        #[inline(always)]
        pub fn used4(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxDataMmioFifoStatus {
        #[inline(always)]
        fn default() -> RxDataMmioFifoStatus {
            <crate::RegValueT<RxDataMmioFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataFifoStatus_SPEC;
    impl crate::sealed::RegSpec for RxDataFifoStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data FIFO status"]
    pub type RxDataFifoStatus = crate::RegValueT<RxDataFifoStatus_SPEC>;

    impl RxDataFifoStatus {
        #[doc = "Number of entries that are used in the RX data FIFO. Legal range: \\[0, 8\\]."]
        #[inline(always)]
        pub fn used4(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            RxDataFifoStatus_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                RxDataFifoStatus_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Data available in RX Shift Register, i.e. completely read from RX data FIFO."]
        #[inline(always)]
        pub fn rx_sr_used(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RxDataFifoStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<8,1,0,RxDataFifoStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RxDataFifoStatus {
        #[inline(always)]
        fn default() -> RxDataFifoStatus {
            <crate::RegValueT<RxDataFifoStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataMmioFifoRd1_SPEC;
    impl crate::sealed::RegSpec for RxDataMmioFifoRd1_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data MMIO FIFO read"]
    pub type RxDataMmioFifoRd1 = crate::RegValueT<RxDataMmioFifoRd1_SPEC>;

    impl RxDataMmioFifoRd1 {
        #[doc = "RX data (read from RX data FIFO)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd1_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd1_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxDataMmioFifoRd1 {
        #[inline(always)]
        fn default() -> RxDataMmioFifoRd1 {
            <crate::RegValueT<RxDataMmioFifoRd1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataMmioFifoRd2_SPEC;
    impl crate::sealed::RegSpec for RxDataMmioFifoRd2_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data MMIO FIFO read"]
    pub type RxDataMmioFifoRd2 = crate::RegValueT<RxDataMmioFifoRd2_SPEC>;

    impl RxDataMmioFifoRd2 {
        #[doc = "RX data (read from RX data FIFO, first byte)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "RX data (read from RX data FIFO, second byte)."]
        #[inline(always)]
        pub fn data1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd2_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd2_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxDataMmioFifoRd2 {
        #[inline(always)]
        fn default() -> RxDataMmioFifoRd2 {
            <crate::RegValueT<RxDataMmioFifoRd2_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataMmioFifoRd4_SPEC;
    impl crate::sealed::RegSpec for RxDataMmioFifoRd4_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data MMIO FIFO read"]
    pub type RxDataMmioFifoRd4 = crate::RegValueT<RxDataMmioFifoRd4_SPEC>;

    impl RxDataMmioFifoRd4 {
        #[doc = "RX data (read from RX data FIFO, first byte)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "RX data (read from RX data FIFO, second byte)."]
        #[inline(always)]
        pub fn data1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "RX data (read from RX data FIFO, third byte)."]
        #[inline(always)]
        pub fn data2(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "RX data (read from RX data FIFO, fourth byte)."]
        #[inline(always)]
        pub fn data3(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd4_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd4_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxDataMmioFifoRd4 {
        #[inline(always)]
        fn default() -> RxDataMmioFifoRd4 {
            <crate::RegValueT<RxDataMmioFifoRd4_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RxDataMmioFifoRd1Silent_SPEC;
    impl crate::sealed::RegSpec for RxDataMmioFifoRd1Silent_SPEC {
        type DataType = u32;
    }

    #[doc = "Receiver data MMIO FIFO silent read"]
    pub type RxDataMmioFifoRd1Silent = crate::RegValueT<RxDataMmioFifoRd1Silent_SPEC>;

    impl RxDataMmioFifoRd1Silent {
        #[doc = "RX data (read from RX data FIFO)."]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            RxDataMmioFifoRd1Silent_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RxDataMmioFifoRd1Silent_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RxDataMmioFifoRd1Silent {
        #[inline(always)]
        fn default() -> RxDataMmioFifoRd1Silent {
            <crate::RegValueT<RxDataMmioFifoRd1Silent_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlowCaCtl_SPEC;
    impl crate::sealed::RegSpec for SlowCaCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Slow cache control"]
    pub type SlowCaCtl = crate::RegValueT<SlowCaCtl_SPEC>;

    impl SlowCaCtl {
        #[doc = "this is for debug purpose only, and should be hidden to customers in technical document"]
        #[inline(always)]
        pub fn way(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, SlowCaCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,SlowCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "this is for debug purpose only, and should be hidden to customers in technical document"]
        #[inline(always)]
        pub fn set_addr(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, SlowCaCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,SlowCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn pref_en(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, SlowCaCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,SlowCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, SlowCaCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,SlowCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlowCaCtl {
        #[inline(always)]
        fn default() -> SlowCaCtl {
            <crate::RegValueT<SlowCaCtl_SPEC> as RegisterValue<_>>::new(3221225472)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlowCaCmd_SPEC;
    impl crate::sealed::RegSpec for SlowCaCmd_SPEC {
        type DataType = u32;
    }

    #[doc = "Slow cache command"]
    pub type SlowCaCmd = crate::RegValueT<SlowCaCmd_SPEC>;

    impl SlowCaCmd {
        #[doc = "Cache and prefetch buffer invalidation. \nSW writes a \'1\' to clear the cache and prefetch buffer. The cache\'s LRU structure is also reset to its default state.\nNote, \nA write access will invalidate the prefetch buffer automatically in hardware.\nA write access should invalidate both fast and slow caches, by firmware.\nNote, firmware should invalidate the cache and prefetch buffer only when STATUS.BUSY is \'0\'."]
        #[inline(always)]
        pub fn inv(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlowCaCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlowCaCmd_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlowCaCmd {
        #[inline(always)]
        fn default() -> SlowCaCmd {
            <crate::RegValueT<SlowCaCmd_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FastCaCtl_SPEC;
    impl crate::sealed::RegSpec for FastCaCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Fast cache control"]
    pub type FastCaCtl = crate::RegValueT<FastCaCtl_SPEC>;

    impl FastCaCtl {
        #[doc = "this is for debug purpose only, and should be hidden to customers in technical document"]
        #[inline(always)]
        pub fn way(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, FastCaCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,FastCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "this is for debug purpose only, and should be hidden to customers in technical document"]
        #[inline(always)]
        pub fn set_addr(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, FastCaCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,FastCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn pref_en(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, FastCaCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,FastCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, FastCaCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,FastCaCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FastCaCtl {
        #[inline(always)]
        fn default() -> FastCaCtl {
            <crate::RegValueT<FastCaCtl_SPEC> as RegisterValue<_>>::new(3221225472)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FastCaCmd_SPEC;
    impl crate::sealed::RegSpec for FastCaCmd_SPEC {
        type DataType = u32;
    }

    #[doc = "Fast cache command"]
    pub type FastCaCmd = crate::RegValueT<FastCaCmd_SPEC>;

    impl FastCaCmd {
        #[doc = "See SLOW_CA_CMD.INV."]
        #[inline(always)]
        pub fn inv(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, FastCaCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,FastCaCmd_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FastCaCmd {
        #[inline(always)]
        fn default() -> FastCaCmd {
            <crate::RegValueT<FastCaCmd_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CrcCmd_SPEC;
    impl crate::sealed::RegSpec for CrcCmd_SPEC {
        type DataType = u32;
    }

    #[doc = "CRC Command"]
    pub type CrcCmd = crate::RegValueT<CrcCmd_SPEC>;

    impl CrcCmd {
        #[doc = "SW sets this field to \'1\' to start a CRC calculation over the 64 CRC input bits provided in CRC_INPUT0 and CRC_INPUT1, using 0xFF as CRC feedback. HW sets this field to \'0\' to indicate that the operation has completed. Once completed, the result of the operation can be read from CRC_OUTPUT.\n\nA CRC calculation over 64 bits is done by writing the 64 input bits to CRC_INPUT0/1, performing a START command and reading the CRC result from CRC_OUTPUT.\n\nThis register is only applicable for MMIO accesses."]
        #[inline(always)]
        pub fn start(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CrcCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,CrcCmd_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SW sets this field to \'1\' to continue a CRC calculation over the 64 CRC input bits provided in CRC_INPUT0 and CRC_INPUT1, using the current CRC output in CRC_OUTPUT as CRC feedback. HW sets this field to \'0\' to indicate that the operation has completed. Once completed, the result of the operation can be read from CRC_OUTPUT.\n\nThis command is used to perform a CRC calculation over more than 64 intput bits. For example a CRC calculation over 128 bits is done by writing the first 64 input bits to CRC_INPUT0/1, performing a START command, writing the second 64 input bits to CRC_INPUT0/1, performing a CONTINUE command and reading the CRC result from CRC_OUTPUT. For a CRC calculation of even more input bits the CONTINUE command has to be used multiple times.\n\nThis register is only applicable for MMIO accesses."]
        #[inline(always)]
        pub fn r#continue(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, CrcCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,CrcCmd_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CrcCmd {
        #[inline(always)]
        fn default() -> CrcCmd {
            <crate::RegValueT<CrcCmd_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CrcInput0_SPEC;
    impl crate::sealed::RegSpec for CrcInput0_SPEC {
        type DataType = u32;
    }

    #[doc = "CRC input 0"]
    pub type CrcInput0 = crate::RegValueT<CrcInput0_SPEC>;

    impl CrcInput0 {
        #[doc = "Lower 32 input bits to the CRC engine."]
        #[inline(always)]
        pub fn input(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CrcInput0_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CrcInput0_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CrcInput0 {
        #[inline(always)]
        fn default() -> CrcInput0 {
            <crate::RegValueT<CrcInput0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CrcInput1_SPEC;
    impl crate::sealed::RegSpec for CrcInput1_SPEC {
        type DataType = u32;
    }

    #[doc = "CRC input 1"]
    pub type CrcInput1 = crate::RegValueT<CrcInput1_SPEC>;

    impl CrcInput1 {
        #[doc = "Higher 32 input bits to the CRC engine."]
        #[inline(always)]
        pub fn input(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CrcInput1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CrcInput1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for CrcInput1 {
        #[inline(always)]
        fn default() -> CrcInput1 {
            <crate::RegValueT<CrcInput1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CrcOutput_SPEC;
    impl crate::sealed::RegSpec for CrcOutput_SPEC {
        type DataType = u32;
    }

    #[doc = "CRC output"]
    pub type CrcOutput = crate::RegValueT<CrcOutput_SPEC>;

    impl CrcOutput {
        #[doc = "CRC engine output."]
        #[inline(always)]
        pub fn crc_output(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CrcOutput_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,CrcOutput_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CrcOutput {
        #[inline(always)]
        fn default() -> CrcOutput {
            <crate::RegValueT<CrcOutput_SPEC> as RegisterValue<_>>::new(255)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Intr_SPEC;
    impl crate::sealed::RegSpec for Intr_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt register"]
    pub type Intr = crate::RegValueT<Intr_SPEC>;

    impl Intr {
        #[doc = "Activated when a TX data MMIO FIFO trigger \'tr_tx_req\' is activated."]
        #[inline(always)]
        pub fn tr_tx_req(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated when a RX data MMIO FIFO trigger \'tr_rx_req\' is activated."]
        #[inline(always)]
        pub fn tr_rx_req(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated on a XIP access, when:\n- a write transfer is requested\nand \n- Dual-Quad SPI mode (selected device\'s ADDR_CTL.DIV2 is \'1\') is selected or\n- Octal SPI DDR mode (selected device\'s DATA_CTL.DDR_MODE = \'1\' and DATA_CTL.WIDTH = \'3\') or Hyperbus mode (selected device\'s ADDR_CTL.SIZE3 = \'7\') is selected without memory write byte masking (selected device\'s WR_DUMMY_CTL.RWDS_EN = \'0\')\nand \n- the AHB-Lite / AXI bus transfer address is not a multiple of \'2\' or \n- the requested AHB-Lite / AXI bus transfer size is NOT a multiple of \'2\'.\n\nAdditionally, it is activated on a XIP access when the selected memory device does not support write byte masking (WR_DUMMY_CTL.RWDS_EN=0) and an AXI transfer occurs with not all of the AXI write strobes (\'wstrb\') enabled according to the transfer size (\'assize\'). \n\nNote: In dual-quad SPI mode (ADDR_CTL.DIV is \'1\'), each memory device contributes a 4-bit nibble for read data or write data. Write accesses are only possible if the request address is a multiple of 2 and the number of requested Bytes is a multiple of 2. Octal SPI DDR mode or Hyperbus mode are 16-bit word based protocols, writing single bytes is only possible when write byte masking is supported (via RWDS). Read accesses are always possible by extending the transfer size and / or aligning the address as needed and discarding the non-relevant byte(s)."]
        #[inline(always)]
        pub fn xip_alignment_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated on an AHB-Lite write transfer to the TX command MMIO FIFO (TX_CMD_MMIO_FIFO_WR) with not enough free entries available."]
        #[inline(always)]
        pub fn tx_cmd_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated on an AHB-Lite write transfer to the TX data MMIO FIFO (TX_DATA_MMIO_FIFO_WR1, TX_DATA_MMIO_FIFO_WR2, TX_DATA_MMIO_FIFO_WR4, TX_DATA_MMIO_FIFO_WR1ODD) with not enough free entries available."]
        #[inline(always)]
        pub fn tx_data_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated on an AHB-Lite read transfer from the RX data MMIO FIFO (RX_DATA_MMIO_FIFO_RD1, RX_DATA_MMIO_FIFO_RD2, RX_DATA_MMIO_FIFO_RD4) with not enough entries available. Only activated for NON test bus controller transfers."]
        #[inline(always)]
        pub fn rx_data_mmio_fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Data Learning Failed (no DLP match found on at least one of the input data lines when CTL2.RX_CAPTURE_MODE=1)."]
        #[inline(always)]
        pub fn dlp_fail(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Data Learning Warning (for at least one input data line less then DLP.DLP_WARNING_LEVEL delay line taps resulted in a correct DLP capturing when CTL2.RX_CAPTURE_MODE=1).  This interrupt will be suppressed, though, if DLP_FAIL also occurs during the same DLP evaluation cycle."]
        #[inline(always)]
        pub fn dlp_warning(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DLL lock (edge detected)"]
        #[inline(always)]
        pub fn dll_lock(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "DLL unlock (edge detected)"]
        #[inline(always)]
        pub fn dll_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "CRC Error. A read transfer data CRC check failed."]
        #[inline(always)]
        pub fn crc_error(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Functional Safety Status Error. A read transfer Functional Safety Status check failed (see definition in DEVICE_ver2.RD_CRC_CTL.STATUS_CHECK_MASK and DEVICE_ver2.RD_CRC_CTL.STATUS_CHECK_MASK_POL)."]
        #[inline(always)]
        pub fn fs_status_error(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Interrupt set register"]
    pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

    impl IntrSet {
        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tr_tx_req(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tr_rx_req(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn xip_alignment_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tx_cmd_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tx_data_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn rx_data_mmio_fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dlp_fail(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dlp_warning(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dll_lock(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dll_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn crc_error(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn fs_status_error(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Interrupt mask register"]
    pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

    impl IntrMask {
        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tr_tx_req(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tr_rx_req(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn xip_alignment_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tx_cmd_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn tx_data_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn rx_data_mmio_fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dlp_fail(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dlp_warning(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dll_lock(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn dll_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn crc_error(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask bit for corresponding bit in interrupt request register."]
        #[inline(always)]
        pub fn fs_status_error(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Interrupt masked register"]
    pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

    impl IntrMasked {
        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn tr_tx_req(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn tr_rx_req(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn xip_alignment_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn tx_cmd_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn tx_data_fifo_overflow(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn rx_data_mmio_fifo_underflow(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dlp_fail(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dlp_warning(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<12,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dll_lock(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<13,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn dll_unlock(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<14,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn crc_error(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding request and mask bits."]
        #[inline(always)]
        pub fn fs_status_error(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
    pub struct DllIdac_SPEC;
    impl crate::sealed::RegSpec for DllIdac_SPEC {
        type DataType = u32;
    }

    #[doc = "DLL IDAC ( when DLL runs in open loop, selects the delay of the delay line)"]
    pub type DllIdac = crate::RegValueT<DllIdac_SPEC>;

    impl DllIdac {
        #[doc = "IDAC binary control\n(effective only if dll_openloop_en_i=1)\t\n000h: max delay\n...\nA7Fh: min delay"]
        #[inline(always)]
        pub fn sel(
            self,
        ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, DllIdac_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xfff,1,0,u16,u16,DllIdac_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DllIdac {
        #[inline(always)]
        fn default() -> DllIdac {
            <crate::RegValueT<DllIdac_SPEC> as RegisterValue<_>>::new(2687)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DllIvr_SPEC;
    impl crate::sealed::RegSpec for DllIvr_SPEC {
        type DataType = u32;
    }

    #[doc = "DLL IVR (Contol Output Voltage of internal Voltage Regulator )"]
    pub type DllIvr = crate::RegValueT<DllIvr_SPEC>;

    impl DllIvr {
        #[doc = "IVR output voltage selection\n000b: 0.767V\n001b: 0.795V\n010b: 0.825V\n011b: 0.857V (default)\n100b: 0.892V\n101b: 0.929V\n110b: 0.971V (burn-in)\n111b: 1.216V (don\'t use)"]
        #[inline(always)]
        pub fn select(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, DllIvr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,DllIvr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DllIvr {
        #[inline(always)]
        fn default() -> DllIvr {
            <crate::RegValueT<DllIvr_SPEC> as RegisterValue<_>>::new(3)
        }
    }

    #[doc = "Cryptography registers (one set for each key)"]
    #[non_exhaustive]
    pub struct _SmifCrypto;

    #[doc = "Cryptography registers (one set for each key)"]
    pub type SmifCrypto = &'static _SmifCrypto;

    unsafe impl ::core::marker::Sync for _SmifCrypto {}
    impl _SmifCrypto {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Cryptography command"]
        #[inline(always)]
        pub const fn crypto_cmd(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoCmd_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoCmd_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Cryptography base address"]
        #[inline(always)]
        pub const fn crypto_addr(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoAddr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoAddr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(4usize),
                )
            }
        }

        #[doc = "Cryptography mask"]
        #[inline(always)]
        pub const fn crypto_mask(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "Cryptography subregion disable"]
        #[inline(always)]
        pub const fn crypto_subregion(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoSubregion_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoSubregion_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "Cryptography input 0"]
        #[inline(always)]
        pub const fn crypto_input0(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoInput0_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoInput0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "Cryptography input 1"]
        #[inline(always)]
        pub const fn crypto_input1(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoInput1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoInput1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "Cryptography input 2"]
        #[inline(always)]
        pub const fn crypto_input2(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoInput2_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoInput2_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Cryptography input 3"]
        #[inline(always)]
        pub const fn crypto_input3(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoInput3_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoInput3_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(44usize),
                )
            }
        }

        #[doc = "Cryptography key 0"]
        #[inline(always)]
        pub const fn crypto_key0(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoKey0_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoKey0_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
            }
        }

        #[doc = "Cryptography key 1"]
        #[inline(always)]
        pub const fn crypto_key1(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoKey1_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoKey1_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(68usize),
                )
            }
        }

        #[doc = "Cryptography key 2"]
        #[inline(always)]
        pub const fn crypto_key2(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoKey2_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoKey2_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(72usize),
                )
            }
        }

        #[doc = "Cryptography key 3"]
        #[inline(always)]
        pub const fn crypto_key3(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoKey3_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoKey3_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(76usize),
                )
            }
        }

        #[doc = "Cryptography output 0"]
        #[inline(always)]
        pub const fn crypto_output0(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoOutput0_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoOutput0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(96usize),
                )
            }
        }

        #[doc = "Cryptography output 1"]
        #[inline(always)]
        pub const fn crypto_output1(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoOutput1_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoOutput1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(100usize),
                )
            }
        }

        #[doc = "Cryptography output 2"]
        #[inline(always)]
        pub const fn crypto_output2(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoOutput2_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoOutput2_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(104usize),
                )
            }
        }

        #[doc = "Cryptography output 3"]
        #[inline(always)]
        pub const fn crypto_output3(
            &self,
        ) -> &'static crate::common::Reg<smif_crypto::CryptoOutput3_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<smif_crypto::CryptoOutput3_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(108usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _SmifCrypto {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod smif_crypto {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoCmd_SPEC;
        impl crate::sealed::RegSpec for CryptoCmd_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography command"]
        pub type CryptoCmd = crate::RegValueT<CryptoCmd_SPEC>;

        impl CryptoCmd {
            #[doc = "SW sets this field to \'1\' to start an AES-128 forward block cipher operation (on CRYPTO_INPUT0-3). HW sets this field to \'0\' to indicate that the operation has completed. Once completed, the result of the operation can be read from CRYPTO_OUTPUT0, ..., CRYPTO_OUTPUT3.\n\nThe operation takes roughly 13 clk_mem clock cycles.\n\nThis register is only applicable for MMIO accesses and only in MMIO_MODE.  XIP accesses are encrypted on-the-fly in ARB_MODE and thus do not use this register.  Because XIP has exclusive access to the crypto engine in ARB_MODE, MMIO encryption is not available in that mode.  As such if encryption is needed for MMIO accesses in ARB_MODE that encryption must be done by other means (i.e., chip level crypto)."]
            #[inline(always)]
            pub fn start(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, CryptoCmd_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,CryptoCmd_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for CryptoCmd {
            #[inline(always)]
            fn default() -> CryptoCmd {
                <crate::RegValueT<CryptoCmd_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoAddr_SPEC;
        impl crate::sealed::RegSpec for CryptoAddr_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography base address"]
        pub type CryptoAddr = crate::RegValueT<CryptoAddr_SPEC>;

        impl CryptoAddr {
            #[doc = "Only applies to XIP accesses.\n\nSpecifies the base address of the memory region that will have cryptography applied on XIP accesses with a unique key. If this region overlaps with another key\'s region, the lower numbered key is used (i.e., crypto key 0 has the highest priority).  If the region is 2^m Bytes, ADDR MUST be a multiple of 2^m.\n\nThe most significant bit fields are constants and set based on the SMIF_XIP_ADDR parameter. The most significant bits are identified on the SMIF_XIP_MASK parameter. E.g., if SMIF_XIP_MASK is 0xff00:0000 (16 MB XIP memory region), ADDR\\[31:24\\] = SMIF_XIP_ADDR\\[31:24\\].\n\nNote that in order for cryptogrpahy to be applied the DEVICE.CTL.CRYPTO_EN must be set to 1 as well for any devices that share this region."]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xffffff,
                1,
                0,
                u32,
                u32,
                CryptoAddr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoAddr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoAddr {
            #[inline(always)]
            fn default() -> CryptoAddr {
                <crate::RegValueT<CryptoAddr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoMask_SPEC;
        impl crate::sealed::RegSpec for CryptoMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography mask"]
        pub type CryptoMask = crate::RegValueT<CryptoMask_SPEC>;

        impl CryptoMask {
            #[doc = "Only applies to XIP accesses.\n\nSpecifies the size of the memory region whose base address is determined by CRYPTO_ADDR. All \'1\' bits are used to compare the incoming transfer request address A\\[31:0\\] with the address as specified in CRYPTO_ADDR.ADDR: Address A is in the cryptography region when (A\\[31:8\\] & MASK\\[31:8\\]) == CRYPTO_ADDR.ADDR\\[31:8\\].\n\nThe most significant bit fields are constants and set to\'1\'. The most significant bits are identified on the SMIF_XIP_MASK parameter. E.g., if SMIF_XIP_MASK  is 0xff00:0000 (16 MB XIP memory region), MASK\\[31:24\\] = 0xff."]
            #[inline(always)]
            pub fn mask(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xffffff,
                1,
                0,
                u32,
                u32,
                CryptoMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoMask {
            #[inline(always)]
            fn default() -> CryptoMask {
                <crate::RegValueT<CryptoMask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoSubregion_SPEC;
        impl crate::sealed::RegSpec for CryptoSubregion_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography subregion disable"]
        pub type CryptoSubregion = crate::RegValueT<CryptoSubregion_SPEC>;

        impl CryptoSubregion {
            #[doc = "Only applies to XIP accesses.\n\nThe cryptography region for this key as determined by CRYPTO_ADDR and CRYPTO_MASK is further divided into 8 equal subregions.  e.g., if a 1 MB region is specified then the 8 subregions will be 128 KB.  If SUBREGION_DISABLE=0 then cryptography will be performed on that subregion (assuming any associated DEVICE.CTL.CRYPTO_EN=1).  Otherwise if SUBREGION_DISABLE=1 then cryptography is not applied.  Note that setting all SUBREGION_DISABLE bits to 1 will effectively disable this key.\n\nThe encryption decision and the associated key are locked in at the beginning of a memory access and will apply until the end of such atomic accesses. Therefore, it is the user\'s responsibility to ensure memory accesses do not span across (sub)regions that have different keys and/or cypto enabled/disabled differently across such (sub)regions."]
            #[inline(always)]
            pub fn subregion_disable(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                CryptoSubregion_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    CryptoSubregion_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoSubregion {
            #[inline(always)]
            fn default() -> CryptoSubregion {
                <crate::RegValueT<CryptoSubregion_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoInput0_SPEC;
        impl crate::sealed::RegSpec for CryptoInput0_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography input 0"]
        pub type CryptoInput0 = crate::RegValueT<CryptoInput0_SPEC>;

        impl CryptoInput0 {
            #[doc = "Plaintext PT\\[3:0\\] = CRYPTO_INPUT0.INPUT_LSB."]
            #[inline(always)]
            pub fn input_lsb(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                CryptoInput0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CryptoInput0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Plaintext PT\\[31:4\\] = CRYPTO_INPUT0.INPUT_MSB."]
            #[inline(always)]
            pub fn input_msb(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xfffffff,
                1,
                0,
                u32,
                u32,
                CryptoInput0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xfffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoInput0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoInput0 {
            #[inline(always)]
            fn default() -> CryptoInput0 {
                <crate::RegValueT<CryptoInput0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoInput1_SPEC;
        impl crate::sealed::RegSpec for CryptoInput1_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography input 1"]
        pub type CryptoInput1 = crate::RegValueT<CryptoInput1_SPEC>;

        impl CryptoInput1 {
            #[doc = "Plaintext PT\\[63:32\\] = CRYPTO_INPUT1.INPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn input(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoInput1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoInput1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoInput1 {
            #[inline(always)]
            fn default() -> CryptoInput1 {
                <crate::RegValueT<CryptoInput1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoInput2_SPEC;
        impl crate::sealed::RegSpec for CryptoInput2_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography input 2"]
        pub type CryptoInput2 = crate::RegValueT<CryptoInput2_SPEC>;

        impl CryptoInput2 {
            #[doc = "Plaintext PT\\[95:64\\] = CRYPTO_INPUT2.INPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn input(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoInput2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoInput2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoInput2 {
            #[inline(always)]
            fn default() -> CryptoInput2 {
                <crate::RegValueT<CryptoInput2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoInput3_SPEC;
        impl crate::sealed::RegSpec for CryptoInput3_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography input 3"]
        pub type CryptoInput3 = crate::RegValueT<CryptoInput3_SPEC>;

        impl CryptoInput3 {
            #[doc = "Plaintext PT\\[127:96\\] = CRYPTO_INPUT3.INPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn input(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoInput3_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoInput3_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoInput3 {
            #[inline(always)]
            fn default() -> CryptoInput3 {
                <crate::RegValueT<CryptoInput3_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoKey0_SPEC;
        impl crate::sealed::RegSpec for CryptoKey0_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography key 0"]
        pub type CryptoKey0 = crate::RegValueT<CryptoKey0_SPEC>;

        impl CryptoKey0 {
            #[doc = "Four Bytes of the key KEY\\[31:0\\] = CRYPTO_KEY0.KEY\\[31:0\\]."]
            #[inline(always)]
            pub fn key(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoKey0_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoKey0_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoKey0 {
            #[inline(always)]
            fn default() -> CryptoKey0 {
                <crate::RegValueT<CryptoKey0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoKey1_SPEC;
        impl crate::sealed::RegSpec for CryptoKey1_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography key 1"]
        pub type CryptoKey1 = crate::RegValueT<CryptoKey1_SPEC>;

        impl CryptoKey1 {
            #[doc = "Four Bytes of the key KEY\\[63:32\\] = CRYPTO_KEY1.KEY\\[31:0\\]."]
            #[inline(always)]
            pub fn key(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoKey1_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoKey1_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoKey1 {
            #[inline(always)]
            fn default() -> CryptoKey1 {
                <crate::RegValueT<CryptoKey1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoKey2_SPEC;
        impl crate::sealed::RegSpec for CryptoKey2_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography key 2"]
        pub type CryptoKey2 = crate::RegValueT<CryptoKey2_SPEC>;

        impl CryptoKey2 {
            #[doc = "Four Bytes of the key KEY\\[95:64\\] = CRYPTO_KEY2.KEY\\[31:0\\]."]
            #[inline(always)]
            pub fn key(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoKey2_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoKey2_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoKey2 {
            #[inline(always)]
            fn default() -> CryptoKey2 {
                <crate::RegValueT<CryptoKey2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoKey3_SPEC;
        impl crate::sealed::RegSpec for CryptoKey3_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography key 3"]
        pub type CryptoKey3 = crate::RegValueT<CryptoKey3_SPEC>;

        impl CryptoKey3 {
            #[doc = "Four Bytes of the key KEY\\[127:96\\] = CRYPTO_KEY3.KEY\\[31:0\\]."]
            #[inline(always)]
            pub fn key(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoKey3_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoKey3_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoKey3 {
            #[inline(always)]
            fn default() -> CryptoKey3 {
                <crate::RegValueT<CryptoKey3_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoOutput0_SPEC;
        impl crate::sealed::RegSpec for CryptoOutput0_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography output 0"]
        pub type CryptoOutput0 = crate::RegValueT<CryptoOutput0_SPEC>;

        impl CryptoOutput0 {
            #[doc = "Four Bytes of the ciphertext CT\\[31:0\\] = CRYPTO_OUTPUT0.OUTPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn output(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoOutput0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoOutput0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoOutput0 {
            #[inline(always)]
            fn default() -> CryptoOutput0 {
                <crate::RegValueT<CryptoOutput0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoOutput1_SPEC;
        impl crate::sealed::RegSpec for CryptoOutput1_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography output 1"]
        pub type CryptoOutput1 = crate::RegValueT<CryptoOutput1_SPEC>;

        impl CryptoOutput1 {
            #[doc = "Four Bytes of the ciphertext CT\\[63:32\\] = CRYPTO_OUTPUT1.OUTPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn output(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoOutput1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoOutput1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoOutput1 {
            #[inline(always)]
            fn default() -> CryptoOutput1 {
                <crate::RegValueT<CryptoOutput1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoOutput2_SPEC;
        impl crate::sealed::RegSpec for CryptoOutput2_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography output 2"]
        pub type CryptoOutput2 = crate::RegValueT<CryptoOutput2_SPEC>;

        impl CryptoOutput2 {
            #[doc = "Four Bytes of the ciphertext CT\\[95:64\\] = CRYPTO_OUTPUT2.OUTPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn output(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoOutput2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoOutput2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoOutput2 {
            #[inline(always)]
            fn default() -> CryptoOutput2 {
                <crate::RegValueT<CryptoOutput2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct CryptoOutput3_SPEC;
        impl crate::sealed::RegSpec for CryptoOutput3_SPEC {
            type DataType = u32;
        }

        #[doc = "Cryptography output 3"]
        pub type CryptoOutput3 = crate::RegValueT<CryptoOutput3_SPEC>;

        impl CryptoOutput3 {
            #[doc = "Four Bytes of the ciphertext CT\\[127:96\\] = CRYPTO_OUTPUT3.OUTPUT\\[31:0\\]."]
            #[inline(always)]
            pub fn output(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                CryptoOutput3_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    CryptoOutput3_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for CryptoOutput3 {
            #[inline(always)]
            fn default() -> CryptoOutput3 {
                <crate::RegValueT<CryptoOutput3_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "Device (only used for XIP acceses)"]
    #[non_exhaustive]
    pub struct _Device;

    #[doc = "Device (only used for XIP acceses)"]
    pub type Device = &'static _Device;

    unsafe impl ::core::marker::Sync for _Device {}
    impl _Device {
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
        pub const fn ctl(
            &self,
        ) -> &'static crate::common::Reg<device::Ctl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::Ctl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "Device region base address"]
        #[inline(always)]
        pub const fn addr(
            &self,
        ) -> &'static crate::common::Reg<device::Addr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::Addr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8usize),
                )
            }
        }

        #[doc = "Device region mask"]
        #[inline(always)]
        pub const fn mask(
            &self,
        ) -> &'static crate::common::Reg<device::Mask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::Mask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(12usize),
                )
            }
        }

        #[doc = "Address control"]
        #[inline(always)]
        pub const fn addr_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::AddrCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::AddrCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "RX capture configuration"]
        #[inline(always)]
        pub const fn rx_capture_config(
            &self,
        ) -> &'static crate::common::Reg<device::RxCaptureConfig_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RxCaptureConfig_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(40usize),
                )
            }
        }

        #[doc = "Read status"]
        #[inline(always)]
        pub const fn rd_status(
            &self,
        ) -> &'static crate::common::Reg<device::RdStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<device::RdStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(48usize),
                )
            }
        }

        #[doc = "Read command control"]
        #[inline(always)]
        pub const fn rd_cmd_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdCmdCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdCmdCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(64usize),
                )
            }
        }

        #[doc = "Read address control"]
        #[inline(always)]
        pub const fn rd_addr_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdAddrCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdAddrCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(68usize),
                )
            }
        }

        #[doc = "Read mode control"]
        #[inline(always)]
        pub const fn rd_mode_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdModeCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdModeCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(72usize),
                )
            }
        }

        #[doc = "Read dummy control"]
        #[inline(always)]
        pub const fn rd_dummy_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdDummyCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdDummyCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(76usize),
                )
            }
        }

        #[doc = "Read data control"]
        #[inline(always)]
        pub const fn rd_data_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdDataCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdDataCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(80usize),
                )
            }
        }

        #[doc = "Read Bus CRC control"]
        #[inline(always)]
        pub const fn rd_crc_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdCrcCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdCrcCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(84usize),
                )
            }
        }

        #[doc = "Read boundary control"]
        #[inline(always)]
        pub const fn rd_bound_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::RdBoundCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::RdBoundCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(88usize),
                )
            }
        }

        #[doc = "Write command control"]
        #[inline(always)]
        pub const fn wr_cmd_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::WrCmdCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::WrCmdCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(96usize),
                )
            }
        }

        #[doc = "Write address control"]
        #[inline(always)]
        pub const fn wr_addr_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::WrAddrCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::WrAddrCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(100usize),
                )
            }
        }

        #[doc = "Write mode control"]
        #[inline(always)]
        pub const fn wr_mode_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::WrModeCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::WrModeCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(104usize),
                )
            }
        }

        #[doc = "Write dummy control"]
        #[inline(always)]
        pub const fn wr_dummy_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::WrDummyCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::WrDummyCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(108usize),
                )
            }
        }

        #[doc = "Write data control"]
        #[inline(always)]
        pub const fn wr_data_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::WrDataCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::WrDataCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(112usize),
                )
            }
        }

        #[doc = "Write Bus CRC control"]
        #[inline(always)]
        pub const fn wr_crc_ctl(
            &self,
        ) -> &'static crate::common::Reg<device::WrCrcCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::WrCrcCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(116usize),
                )
            }
        }

        #[doc = "HB FW Calibration Delay Tap Select 0"]
        #[inline(always)]
        pub const fn hb_fw_del_tap_sel_0(
            &self,
        ) -> &'static crate::common::Reg<device::HbFwDelTapSel0_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::HbFwDelTapSel0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(120usize),
                )
            }
        }

        #[doc = "HB FW Calibration Delay Tap Select 1"]
        #[inline(always)]
        pub const fn hb_fw_del_tap_sel_1(
            &self,
        ) -> &'static crate::common::Reg<device::HbFwDelTapSel1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<device::HbFwDelTapSel1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(124usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _Device {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod device {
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
            #[doc = "Write enable:\n\'0\': write transfers are not allowed to this device. An attempt to write to this device results in an AHB-Lite bus error.\n\'1\': write transfers are allowed to this device."]
            #[inline(always)]
            pub fn wr_en(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Cryptography on read/write accesses:\n\'0\': disabled.\n\'1\': enabled.\nThis register should not be changed dynamically. Conditions \n1. The same CRYPTO_EN setting should be used when a memory is read back after a write.\n2. CRYPTO_EN should not be changed while IP is busy."]
            #[inline(always)]
            pub fn crypto_en(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies the connection of the IP\'s data lines (spi_data\\[0\\], ..., spi_data\\[7\\]) to the device\'s data lines (SI/IO0, SO/IO1, IO2, IO3, IO4, IO5, IO6, IO7):\n\'0\': spi_data\\[0\\] = IO0, spi_data\\[1\\] = IO1, ..., spi_data\\[7\\] = IO7. This value is allowed for single, dual, quad, dual quad and octal SPI modes. This value must be used for the first device in dual quad SPI mode. This value must be used for octal SPI mode.\n\'1\': spi_data\\[2\\] = IO0, spi_data\\[3\\] = IO1. This value is only allowed for single and dual SPI modes.\n\'2\': spi_data\\[4\\] = IO0, spi_data\\[5\\] = IO1, ..., spi_data\\[7\\] = IO3. This value is only allowed for single, dual, quad and dual quad  SPI modes. In dual quad SPI mode, this value must be used for the second device. \n\'3\': spi_data\\[6\\] = IO0, spi_data\\[7\\] = IO1. This value is only allowed for single and dual SPI modes."]
            #[inline(always)]
            pub fn data_sel(
                self,
            ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<8,0x3,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Continuous transfer merge timeout in clk_mem cycles. This limits the standby time of the memory interface, i.e. the time the memory device is selected but no data is transferred.\nThe counting of the merge timeout period is done in the XIP block using clk_mem cycles. It starts when the last TX or RX byte is transferred to or from the data FIFOs.\nAfter this period the memory device is deselected. A later transfer, even from a continuous address, starts with the overhead phases (command, address, mode, dummy cycles)."]
            #[inline(always)]
            pub fn merge_timeout(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x7,
                1,
                0,
                ctl::MergeTimeout,
                ctl::MergeTimeout,
                Ctl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x7,
                    1,
                    0,
                    ctl::MergeTimeout,
                    ctl::MergeTimeout,
                    Ctl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Continous transfer merge enable:\n\'0\': Disabled. No merging of transfers is done. Longest possible memory transfer is 16 Byte.\n\'1\': Enabled. Merging of continous transfers is done. This skips the overhead (command, address, mode, dummy cycles) for a continuous (linear sequential) transfer."]
            #[inline(always)]
            pub fn merge_en(
                self,
            ) -> crate::common::RegisterFieldBool<15, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<15,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Total transfer timeout in clk_mem cycles.\nThe counting of the total timout period is done in the XIP block using clk_mem cycles. It starts when the first command of a new (not merged) transaction is transferred to the TX command FIFO causing the interface logic to select the memory.\nAfter this period the memory device is deselected.\n\nThis feature is needed for RAM devices requiring refresh cycles. The value needs to be derived from the RAMs maximum transaction length time (tCMS) minus the time of transferring 2x16byte data block (data granularity of the XIP ports is 16byte, 1 16byte block transfer outstanding, another available for merging). If the result in negative, MERGE_EN must be set to \'0\'.\n\nExample: RAM device tCMS = 4us, interface clock frequency = 100MHz: total transfer timeout is 4us - 2x16x10ns = 3680ns. \nWith clk_mem frequency of 200MHz the TOTAL_TIMEOUT value is 3680/5 = 736.\n\nNote: In the unlikely case that the total transfer timeout is used (usually for RAM devices) while the page boundary crossing latency generation is enabled via RD_BOUND_CTL.PRESENT (usually for FLASH devices) the additional time needs to taken into account."]
            #[inline(always)]
            pub fn total_timeout(
                self,
            ) -> crate::common::RegisterField<16, 0x3fff, 1, 0, u16, u16, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    16,
                    0x3fff,
                    1,
                    0,
                    u16,
                    u16,
                    Ctl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Total transfer timeout enable.\n\'0\': Disabled. There is no limit for the total transfer time. The continuous transfer merge timeout for limiting the idle time of the memory interface still applies.\n\'1\': Enabled. The maximum total transfer time is limited by field TOTAL_TIMEOUT."]
            #[inline(always)]
            pub fn total_timeout_en(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Device enable:\n\'0\': Disabled.\n\'1\': Enabled."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,Ctl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for Ctl {
            #[inline(always)]
            fn default() -> Ctl {
                <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct MergeTimeout_SPEC;
            pub type MergeTimeout = crate::EnumBitfieldStruct<u8, MergeTimeout_SPEC>;
            impl MergeTimeout {
                #[doc = "Timeout after 1 clk_mem cycle. \nThat means transfers will only be merged if the continuous transfer request is already available when the previous transfer is finished."]
                pub const _1_CYCLE: Self = Self::new(0);

                #[doc = "Timeout after 2^4 = 16 clk_mem cycles. \nAt a clk_mem frequency of 200MHz this means 80ns."]
                pub const _16_CYCLES: Self = Self::new(1);

                #[doc = "Timeout after 2^8 = 256 clk_mem cycles. \nAt a clk_mem frequency of 200MHz this means ~1.3us."]
                pub const _256_CYCLES: Self = Self::new(2);

                #[doc = "Timeout after 2^12 = 4096 clk_mem cycles. \nAt a clk_mem frequency of 200MHz this means ~20us."]
                pub const _4096_CYCLES: Self = Self::new(3);

                #[doc = "Timeout after 2^16 = 65536 clk_mem cycles. \nAt a clk_mem frequency of 200MHz this means ~330us."]
                pub const _65536_CYCLES: Self = Self::new(4);

                #[doc = "N/A"]
                pub const RSVD_5: Self = Self::new(5);

                #[doc = "N/A"]
                pub const RSVD_6: Self = Self::new(6);

                #[doc = "N/A"]
                pub const RSVD_7: Self = Self::new(7);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Addr_SPEC;
        impl crate::sealed::RegSpec for Addr_SPEC {
            type DataType = u32;
        }

        #[doc = "Device region base address"]
        pub type Addr = crate::RegValueT<Addr_SPEC>;

        impl Addr {
            #[doc = "Specifies the base address of the device region. If the device region is 2^m Bytes, ADDR MUST be a multiple of 2^m.\n\nIn dual quad SPI data transfer, the two devices should have the same ADDR and MASK register settings. The device control information (ADDR_CTL, RD_CMD_CTL, etc.) are provided by the MMIO control registers of the device with the lowest index.\n\nThe most significant bit fields are constants and set based on the SMIF_XIP_ADDR parameter. The most significant bits are identified on the SMIF_XIP_MASK parameter. E.g., if SMIF_XIP_MASK is 0xff00:0000 (16 MB XIP memory region), ADDR\\[31:24\\] = SMIF_XIP_ADDR\\[31:24\\]."]
            #[inline(always)]
            pub fn addr(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xffffff,
                1,
                0,
                u32,
                u32,
                Addr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Addr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Addr {
            #[inline(always)]
            fn default() -> Addr {
                <crate::RegValueT<Addr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct Mask_SPEC;
        impl crate::sealed::RegSpec for Mask_SPEC {
            type DataType = u32;
        }

        #[doc = "Device region mask"]
        pub type Mask = crate::RegValueT<Mask_SPEC>;

        impl Mask {
            #[doc = "Specifies the size of the device region. All \'1\' bits are used to compare the incoming transfer request address A\\[31:0\\] with the address as specified in ADDR.ADDR: Address A is in the device when (A\\[31:8\\] & MASK\\[31:8\\]) == ADDR.ADDR\\[31:8\\].\n\nThe most significant bit fields are constants and set to\'1\'. The most significant bits are identified on the SMIF_XIP_MASK parameter. E.g., if SMIF_XIP_MASK  is 0xff00:0000 (16 MB XIP memory region), MASK\\[31:24\\] = 0xff.\n\nNote: a transfer request that is not in any device region results in an AHB-Lite bus error."]
            #[inline(always)]
            pub fn mask(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xffffff,
                1,
                0,
                u32,
                u32,
                Mask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xffffff,
                    1,
                    0,
                    u32,
                    u32,
                    Mask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for Mask {
            #[inline(always)]
            fn default() -> Mask {
                <crate::RegValueT<Mask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct AddrCtl_SPEC;
        impl crate::sealed::RegSpec for AddrCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Address control"]
        pub type AddrCtl = crate::RegValueT<AddrCtl_SPEC>;

        impl AddrCtl {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn size3(
                self,
            ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, AddrCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0x7,1,0,u8,u8,AddrCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies if the AHB-Lite bus transfer address is divided by 2 or not:\n\'0\': No divide by 2.\n\'1\': Divide by 2.  \n\nThis functionality is used for read and write operation in XIP, dual quad SPI mode; i.e. this DIV2 must be set to \'1\' in dual quad SPI mode. \nIf DIV2 is set to \'1\', the memory does not support write masking (WR_DUMMY_CTL.RWDS_EN = \'0\'), and in this configuration a write transfer is requested and the write transfer request address is NOT a multiple of 2 or the requested number of Bytes to be written is not a multiple of 2, the XIP_ALIGNMENT_ERROR interrupt cause is activated."]
            #[inline(always)]
            pub fn div2(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, AddrCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,AddrCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for AddrCtl {
            #[inline(always)]
            fn default() -> AddrCtl {
                <crate::RegValueT<AddrCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxCaptureConfig_SPEC;
        impl crate::sealed::RegSpec for RxCaptureConfig_SPEC {
            type DataType = u32;
        }

        #[doc = "RX capture configuration"]
        pub type RxCaptureConfig = crate::RegValueT<RxCaptureConfig_SPEC>;

        impl RxCaptureConfig {
            #[doc = "Determines the amount of delay through the \'neg\' SDL for the receive clock coming from the pins in terms of the number of tap delays.  There are 16 SDL taps and the delay resolution of each tap is controlled by and thus closely mimics the delay resolution of the MDL.  i.e., each tap has a resolution roughly equal to 1/16th of the DLL reference clock period.  \n\nSetting 0 constitutes 1 tap delay, setting 1 constitutes 2 tap delays, etc., setting 15 constitutes 16 tap delays (effectively a full DLL reference clock period)."]
            #[inline(always)]
            pub fn neg_sdl_tap_sel(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                RxCaptureConfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    RxCaptureConfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Same as NEG_SDL_TAP_SEL except for the \'pos\' SDL."]
            #[inline(always)]
            pub fn pos_sdl_tap_sel(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                RxCaptureConfig_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    RxCaptureConfig_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "0: Disabled\n1: Enabled\nHyperbus / xSPI / Octal SPI w/DQS and Software De-skewing Mode based on register HB FW Calibration tap sel0/1"]
            #[inline(always)]
            pub fn fw_calibration_mode(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, RxCaptureConfig_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,RxCaptureConfig_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "0: Does not pipeline SDR receive data captured relative to the negedge of the receive clock\n1: Does pipeline"]
            #[inline(always)]
            pub fn sdr_pipeline_neg_dat(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, RxCaptureConfig_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,RxCaptureConfig_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "0: Does not swap SDR receive data captured relative to the negedge of the receive clock with the data captured relative to the posedge of the receive clock\n1: Does swap"]
            #[inline(always)]
            pub fn sdr_swap_bytes(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, RxCaptureConfig_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,RxCaptureConfig_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "0: Does not pipeline DDR receive data captured relative to the posedge of the receive clock\n1: Does pipeline\n\nDDR_PIPELINE_POS_DAT must be set to \'1\' if CORE.CTL2.RX_CAPTURE_MODE=2"]
            #[inline(always)]
            pub fn ddr_pipeline_pos_dat(
                self,
            ) -> crate::common::RegisterFieldBool<24, 1, 0, RxCaptureConfig_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<24,1,0,RxCaptureConfig_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "0: Does not swap DDR receive data captured relative to the negedge of the receive clock with the data captured relative to the posedge of the receive clock\n1: Does swap\n\nThe setting DDR_SWAP_BYTES is ignored and operates as if set to 1 (even if set to 0) when CORE.CTL2.RX_CAPTURE_MODE=2"]
            #[inline(always)]
            pub fn ddr_swap_bytes(
                self,
            ) -> crate::common::RegisterFieldBool<25, 1, 0, RxCaptureConfig_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<25,1,0,RxCaptureConfig_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RxCaptureConfig {
            #[inline(always)]
            fn default() -> RxCaptureConfig {
                <crate::RegValueT<RxCaptureConfig_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdStatus_SPEC;
        impl crate::sealed::RegSpec for RdStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Read status"]
        pub type RdStatus = crate::RegValueT<RdStatus_SPEC>;

        impl RdStatus {
            #[doc = "Provides the Functional Safety Status Register of the memory received with the last read transfer."]
            #[inline(always)]
            pub fn fs_status(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RdStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,RdStatus_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RdStatus {
            #[inline(always)]
            fn default() -> RdStatus {
                <crate::RegValueT<RdStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdCmdCtl_SPEC;
        impl crate::sealed::RegSpec for RdCmdCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read command control"]
        pub type RdCmdCtl = crate::RegValueT<RdCmdCtl_SPEC>;

        impl RdCmdCtl {
            #[doc = "Command byte code."]
            #[inline(always)]
            pub fn code(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RdCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Command high byte code.\nThis field specifies the most significant command byte, sent before the least significant command byte (CODE). It is only used when PRESENT2 = \'2\'."]
            #[inline(always)]
            pub fn codeh(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, RdCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Width of data transfer:\n\'0\': 1 bit/cycle (single data transfer).\n\'1\': 2 bits/cycle (dual data transfer).\n\'2\': 4 bits/cycle (quad data transfer).\n\'3\': 8 bits/cycle (octal data transfer)."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, RdCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate:\n\'0\': SDR mode\n\'1\': DDR mode"]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, RdCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,RdCmdCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of command field:\n\'0\': not present\n\'1\': present (1 Byte)\n\'2\': present (2 Byte for OPI)\n\nNote: For octal data transfer with DDR mode (WIDTH=\'3\' and DDR_MODE=\'1\') either the HB protocol needs to be selected (by ADDR_CTL.SIZE3=\'7\') or this field needs to be set to PRESENT2=\'2\'."]
            #[inline(always)]
            pub fn present2(
                self,
            ) -> crate::common::RegisterField<30, 0x3, 1, 0, u8, u8, RdCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RdCmdCtl {
            #[inline(always)]
            fn default() -> RdCmdCtl {
                <crate::RegValueT<RdCmdCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdAddrCtl_SPEC;
        impl crate::sealed::RegSpec for RdAddrCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read address control"]
        pub type RdAddrCtl = crate::RegValueT<RdAddrCtl_SPEC>;

        impl RdAddrCtl {
            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                RdAddrCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdAddrCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, RdAddrCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,RdAddrCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RdAddrCtl {
            #[inline(always)]
            fn default() -> RdAddrCtl {
                <crate::RegValueT<RdAddrCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdModeCtl_SPEC;
        impl crate::sealed::RegSpec for RdModeCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read mode control"]
        pub type RdModeCtl = crate::RegValueT<RdModeCtl_SPEC>;

        impl RdModeCtl {
            #[doc = "Mode byte code.\nNote: If a mode field is present (PRESENT=\'1\') for octal data transfer with DDR mode (WIDTH=\'3\' and DDR_MODE=\'1\') the CODE is sent twice."]
            #[inline(always)]
            pub fn code(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RdModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode high byte code.\nThis field specifies the most significant mode byte, sent before the least significant mode byte (CODE). It is only used when PRESENT2 = \'2\'."]
            #[inline(always)]
            pub fn codeh(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                RdModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                RdModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, RdModeCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,RdModeCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of mode field:\n\'0\': not present\n\'1\': present (1 Byte)\n\'2\': present (2 Byte for OPI)\n\nNote: For octal data transfer with DDR mode (WIDTH=\'3\' and DDR_MODE=\'1\') this field needs to be set to PRESENT2=\'2\' to generate a mode field (or to PRESENT2=\'0\')."]
            #[inline(always)]
            pub fn present2(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                RdModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RdModeCtl {
            #[inline(always)]
            fn default() -> RdModeCtl {
                <crate::RegValueT<RdModeCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdDummyCtl_SPEC;
        impl crate::sealed::RegSpec for RdDummyCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read dummy control"]
        pub type RdDummyCtl = crate::RegValueT<RdDummyCtl_SPEC>;

        impl RdDummyCtl {
            #[doc = "Number of dummy cycles (minus 1):\n\'0\': 1 cycles\n...\n\'31\': 32 cycles.\n\nNote: this field specifies dummy cycles, not dummy Bytes!"]
            #[inline(always)]
            pub fn size5(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1f,
                1,
                0,
                u8,
                u8,
                RdDummyCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    RdDummyCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Presence of dummy cycles:\n\'0\': not present\n\'1\': present\n\'2\': present - Dummy cycles are doubled when RWDS refresh indicator is high during CA cycle. (HyperRAM variable latency mode)\n\nNotes: \n- If transmitting command, address and mode fields in SDR mode (driving data between falling edges of spihb_clk_out) and the memory is driving read data in DDR mode (based on memory type and transmitted command), then there must be at least 1 latency / dummy cycle specified (RD_DUMMY_CTL.PRESENT2 > 0\') to prevent controller and memory driving data signals at the same time. \nThe same is true for the theoretical (practically irrelevant case) of transmitting at least one of the command, address and mode fields in DDR mode but receiving data from the memory in SDR mode.\n\n- When using the RWDS / DQS based capturing scheme (CTL2.RX_CAPTURE_MODE), then there is a minimum number of latency / dummy cycles required (RD_DUMMY_CTL.PRESENT2 > 0). For the Hyperbus protocol (DDR_CTL.SIZE3=7) at least 1 latency / dummy cycle has to be specified, for SPI with DQS capturing at least 2 latency / dummy cycles need to be selected (RD_DUMMY_CTL.SIZE5 > 0, exception see following note).\n\n- In case of falling edge RWDS / DQS capturing (CTL2.RX_CAPTURE_MODE) and SDR mode, SW should reduce the number of dummy cycles by 1 compared to the latency cycles required by the memory device.\n\n-DDR read commands need at least one dummy cycle\n\n-For Hyperbus, set RD DUMMY_CTL.SIZE5=initial latency cycles-2"]
            #[inline(always)]
            pub fn present2(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                RdDummyCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdDummyCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RdDummyCtl {
            #[inline(always)]
            fn default() -> RdDummyCtl {
                <crate::RegValueT<RdDummyCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdDataCtl_SPEC;
        impl crate::sealed::RegSpec for RdDataCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read data control"]
        pub type RdDataCtl = crate::RegValueT<RdDataCtl_SPEC>;

        impl RdDataCtl {
            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                RdDataCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdDataCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, RdDataCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,RdDataCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RdDataCtl {
            #[inline(always)]
            fn default() -> RdDataCtl {
                <crate::RegValueT<RdDataCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdCrcCtl_SPEC;
        impl crate::sealed::RegSpec for RdCrcCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read Bus CRC control"]
        pub type RdCrcCtl = crate::RegValueT<RdCrcCtl_SPEC>;

        impl RdCrcCtl {
            #[doc = "Specifies which of the Functional Safety Status field bits are checked. There is 1 mask bit for each Functional Safety Status bit. \n\'0\': The associated Functional Safety Status bit is not checked.\n\'1\': The associated Functional Safety Status bit is checked. If the received Funciontal Safety Status bit = Functional Safety Status Error Polarity (STATUS_ERROR_POLARITY), then a Functional Safety Status error interrupt and a XIP bus error response is generated."]
            #[inline(always)]
            pub fn status_check_mask(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdCrcCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies the polarity of the Functional Safety Status field bits. There is 1 polarity bit for each Functional Safety Status bit. \n\'0\': The associated Functional Safety Status bit is active-low.\n\'1\': The associated Functional Safety Status bit is active-high."]
            #[inline(always)]
            pub fn status_error_pol(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdCrcCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Number of input data bytes for CRC generation (minus 1), i.e. number of data bytes over which the data CRC field is generated (minus 1):\n\'0\': 1 byte\n...\n\'255\': 256 bytes.\n\nNote: For octal data transfer with DDR mode (RD_DATA_CTL.WIDTH=\'3\' and RD_DATA_CTL.DDR_MODE=\'1\') the number of bytes for CRC generation must be even (i.e. DATA_CRC_INPUT_SIZE must be odd)."]
            #[inline(always)]
            pub fn data_crc_input_size(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RdCrcCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RdCrcCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Width of command / address CRC field."]
            #[inline(always)]
            pub fn cmd_addr_crc_width(
                self,
            ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    24,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdCrcCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate of command / address CRC field."]
            #[inline(always)]
            pub fn cmd_addr_crc_ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,RdCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies which fields are included in the command / address CRC generation.\n\'0\': The command / address CRC field is generated over the address and (if present) mode fields only.\n\'1\': The command / address CRC field is generated over the command, address and (if present) mode fields."]
            #[inline(always)]
            pub fn cmd_addr_crc_input(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,RdCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn data_crc_check(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,RdCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of command / address CRC field:\n\'0\': not present\n\'1\': present\n\nNote: For octal data transfer with DDR mode (RD_CRC_CTL.WIDTH=\'3\' and RD_CRC_CTL.DDR_MODE=\'1\') the command / address CRC byte is sent twice, otherwise the command / address CRC byte is only sent once."]
            #[inline(always)]
            pub fn cmd_addr_crc_present(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,RdCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of data CRC field:\n\'0\': not present\n\'1\': present\n\nNote: Width and data transfer mode (SDR or DDR) of read data CRC fields are the same as for the associated read data fields, i.e. are specified by RD_DATA_CTL.WIDTH and RD_DATA_CTL.DDR_MODE."]
            #[inline(always)]
            pub fn data_crc_present(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RdCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RdCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RdCrcCtl {
            #[inline(always)]
            fn default() -> RdCrcCtl {
                <crate::RegValueT<RdCrcCtl_SPEC> as RegisterValue<_>>::new(65280)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RdBoundCtl_SPEC;
        impl crate::sealed::RegSpec for RdBoundCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Read boundary control"]
        pub type RdBoundCtl = crate::RegValueT<RdBoundCtl_SPEC>;

        impl RdBoundCtl {
            #[doc = "Number of base latency cycles (minus 1) used for calculating the number of fist page boundary crossing latency cycles:\n\'0\': base_latency = 1 cycles\n...\n\'31\': base_latency = 32 cycles.\n\nThe actual latency cycles when crossing the first page boundary depend on the start address of the transaction and is calculated as follows:\nif ((page_size - base_latency) < Start_Addr & (sub_page_size - 1))\n  { ((Start_Addr & (sub_page_size - 1)) - page_size + base_latency) }\nelse \n  { 0 }"]
            #[inline(always)]
            pub fn size5(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1f,
                1,
                0,
                u8,
                u8,
                RdBoundCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    RdBoundCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies the size of a memory sub page \'sub_page_size\'.\n\'0\': sub_page_size = 8   words = 16 bytes (default).\n\'1\': sub_page_size = 16 words = 32 bytes.\n\'2\': sub_page_size = 32 words = 64 bytes.\n\'3\': sub_page_size = 64 words = 128 bytes."]
            #[inline(always)]
            pub fn sub_page_size(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                RdBoundCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdBoundCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Specifies the number of sub pages per page.\n\'0\': 1 sub pages per page, i.e. page_size = sub_page_size\n\'1\': 2 sub pages per page, i.e. page_size = 2 x sub_page_size\n\'2\': 4 sub pages per page, i.e. page_size = 4 x sub_page_size\n\'3\': 8 sub pages per page, i.e. page_size = 8 x sub_page_size"]
            #[inline(always)]
            pub fn sub_page_nr(
                self,
            ) -> crate::common::RegisterField<
                20,
                0x3,
                1,
                0,
                u8,
                u8,
                RdBoundCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    RdBoundCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Enable subsequent page boundary latency cycles.\n\'0\': Disabled. \nThe page crossing latency cycles are only generated when crossing the first page boundary (i.e. the first time when the SUB_PAGE_NRth sub page boundary is crossed, e.g. with 2 sub pages per page when the 2nd sub page boundary is crossed).\n\'1\': Enabled. \nThe page crossing latency cycles are generated when crossing the first and subsequent page boundaries (i.e. every time when a SUB_PAGE_NRth sub page boundary is crossed, e.g. with 2 sub pages per page when the 2nd, 4th, 6th, ... sub page boundary is crossed).\n\nNote: This only applies when the number of base latency cycles (SIZE5+1) is greater than the size of a page (base_latency > page_size).  Must be set to 0 otherwise."]
            #[inline(always)]
            pub fn subseq_bound_en(
                self,
            ) -> crate::common::RegisterFieldBool<28, 1, 0, RdBoundCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<28,1,0,RdBoundCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of first page boundary latency cycles:\n\'0\': not present\n\'1\': present"]
            #[inline(always)]
            pub fn present(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RdBoundCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RdBoundCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RdBoundCtl {
            #[inline(always)]
            fn default() -> RdBoundCtl {
                <crate::RegValueT<RdBoundCtl_SPEC> as RegisterValue<_>>::new(1048576)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct WrCmdCtl_SPEC;
        impl crate::sealed::RegSpec for WrCmdCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Write command control"]
        pub type WrCmdCtl = crate::RegValueT<WrCmdCtl_SPEC>;

        impl WrCmdCtl {
            #[doc = "Command byte code."]
            #[inline(always)]
            pub fn code(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, WrCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    WrCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Command high byte code.\nThis field specifies the most significant command byte, sent before the least significant command byte (CODE). It is only used when PRESENT2 = \'2\'."]
            #[inline(always)]
            pub fn codeh(
                self,
            ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, WrCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    WrCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, WrCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, WrCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,WrCmdCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of command field:\n\'0\': not present\n\'1\': present (1 Byte)\n\'2\': present (2 Byte for OPI)\n\nNote: For octal data transfer with DDR mode (WIDTH=\'3\' and DDR_MODE=\'1\') either the HB protocol needs to be selected (by ADDR_CTL.SIZE3=\'7\') or this field needs to be set to PRESENT2=\'2\'."]
            #[inline(always)]
            pub fn present2(
                self,
            ) -> crate::common::RegisterField<30, 0x3, 1, 0, u8, u8, WrCmdCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrCmdCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for WrCmdCtl {
            #[inline(always)]
            fn default() -> WrCmdCtl {
                <crate::RegValueT<WrCmdCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct WrAddrCtl_SPEC;
        impl crate::sealed::RegSpec for WrAddrCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Write address control"]
        pub type WrAddrCtl = crate::RegValueT<WrAddrCtl_SPEC>;

        impl WrAddrCtl {
            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                WrAddrCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrAddrCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, WrAddrCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,WrAddrCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for WrAddrCtl {
            #[inline(always)]
            fn default() -> WrAddrCtl {
                <crate::RegValueT<WrAddrCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct WrModeCtl_SPEC;
        impl crate::sealed::RegSpec for WrModeCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Write mode control"]
        pub type WrModeCtl = crate::RegValueT<WrModeCtl_SPEC>;

        impl WrModeCtl {
            #[doc = "Mode byte code."]
            #[inline(always)]
            pub fn code(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                WrModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    WrModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode high byte code.\nThis field specifies the most significant mode byte, sent before the least significant mode byte (CODE). It is only used when PRESENT2 = \'2\'."]
            #[inline(always)]
            pub fn codeh(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                WrModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    WrModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                WrModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, WrModeCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,WrModeCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of mode field:\n\'0\': not present\n\'1\': present (1 Byte)\n\'2\': present (2 Byte for OPI)\n\nNote: For octal data transfer with DDR mode (WIDTH=\'3\' and DDR_MODE=\'1\') this field needs to be set to PRESENT2=\'2\' to generate a mode field (or to PRESENT2=\'0\')."]
            #[inline(always)]
            pub fn present2(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                WrModeCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrModeCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for WrModeCtl {
            #[inline(always)]
            fn default() -> WrModeCtl {
                <crate::RegValueT<WrModeCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct WrDummyCtl_SPEC;
        impl crate::sealed::RegSpec for WrDummyCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Write dummy control"]
        pub type WrDummyCtl = crate::RegValueT<WrDummyCtl_SPEC>;

        impl WrDummyCtl {
            #[doc = "Number of dummy cycles (minus 1):\n\'0\': 1 cycles\n...\n\'31\': 32 cycles."]
            #[inline(always)]
            pub fn size5(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x1f,
                1,
                0,
                u8,
                u8,
                WrDummyCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    WrDummyCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Read-Write-Data-Strobe Enable. Specifies whether the RWDS output signal should be driven starting in the last dummy cycle until DESELECT. This is needed for write transactions with byte masking via RWDS (e.g. Hyperbus).\n\'0\': do not drive RWDS output\n\'1\': drive RWDS output starting in last dummy cycle until DESELECT\n\nNote: this field is located in the WR_DUMMY_CTL register (and not in the WR_DATA_CTL register) since the RWDS signal needs to be driven already in the last dummy cycle."]
            #[inline(always)]
            pub fn rwds_en(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, WrDummyCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,WrDummyCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of dummy cycles:\n\'0\': not present\n\'1\': present\n\'2\': present - Dummy cycles are doubled when RWDS refresh indicator is high during CA cycle. (HyperRAM variable latency mode)"]
            #[inline(always)]
            pub fn present2(
                self,
            ) -> crate::common::RegisterField<
                30,
                0x3,
                1,
                0,
                u8,
                u8,
                WrDummyCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrDummyCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for WrDummyCtl {
            #[inline(always)]
            fn default() -> WrDummyCtl {
                <crate::RegValueT<WrDummyCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct WrDataCtl_SPEC;
        impl crate::sealed::RegSpec for WrDataCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Write data control"]
        pub type WrDataCtl = crate::RegValueT<WrDataCtl_SPEC>;

        impl WrDataCtl {
            #[doc = "Width of transfer."]
            #[inline(always)]
            pub fn width(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x3,
                1,
                0,
                u8,
                u8,
                WrDataCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrDataCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate."]
            #[inline(always)]
            pub fn ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, WrDataCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,WrDataCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for WrDataCtl {
            #[inline(always)]
            fn default() -> WrDataCtl {
                <crate::RegValueT<WrDataCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct WrCrcCtl_SPEC;
        impl crate::sealed::RegSpec for WrCrcCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Write Bus CRC control"]
        pub type WrCrcCtl = crate::RegValueT<WrCrcCtl_SPEC>;

        impl WrCrcCtl {
            #[doc = "Number of input data bytes for CRC generation (minus 1), i.e. number of data bytes over which the data CRC field is generated (minus 1):\n\'0\': 1 byte\n...\n\'255\': 256 bytes.\n\nNote: For octal data transfer with DDR mode (WR_DATA_CTL.WIDTH=\'3\' and WR_DATA_CTL.DDR_MODE=\'1\') the number of bytes for CRC generation must be even (i.e. DATA_CRC_INPUT_SIZE must be odd)."]
            #[inline(always)]
            pub fn data_crc_input_size(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                WrCrcCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    WrCrcCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Width of command / address CRC field."]
            #[inline(always)]
            pub fn cmd_addr_crc_width(
                self,
            ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, WrCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    24,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    WrCrcCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mode of transfer rate of command / address CRC field."]
            #[inline(always)]
            pub fn cmd_addr_crc_ddr_mode(
                self,
            ) -> crate::common::RegisterFieldBool<26, 1, 0, WrCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<26,1,0,WrCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Specifies which fields are included in the command / address CRC generation.\n\'0\': The command / address CRC field is generated over the address and (if present) mode fields only.\n\'1\': The command / address CRC field is generated over the command, address and (if present) mode fields."]
            #[inline(always)]
            pub fn cmd_addr_crc_input(
                self,
            ) -> crate::common::RegisterFieldBool<27, 1, 0, WrCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<27,1,0,WrCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of command / address CRC field:\n\'0\': not present\n\'1\': present\n\nNote: For octal data transfer with DDR mode (RD_CRC_CTL.WIDTH=\'3\' and RD_CRC_CTL.DDR_MODE=\'1\') the command / address CRC byte is sent twice, otherwise the command / address CRC byte is only sent once."]
            #[inline(always)]
            pub fn cmd_addr_crc_present(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, WrCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,WrCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Presence of data CRC field:\n\'0\': not present\n\'1\': present\n\nNote: Width and data transfer mode (SDR or DDR) of read data CRC fields are the same as for the associated read data fields, i.e. are specified by RD_DATA_CTL.WIDTH and RD_DATA_CTL.DDR_MODE.\n\nNote: For octal data transfer with DDR mode (RD_DATA_CTL.WIDTH=\'3\' and RD_DATA_CTL.DDR_MODE=\'1\') the data CRC byte is sent twice, otherwise the data CRC byte is only sent once."]
            #[inline(always)]
            pub fn data_crc_present(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, WrCrcCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,WrCrcCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for WrCrcCtl {
            #[inline(always)]
            fn default() -> WrCrcCtl {
                <crate::RegValueT<WrCrcCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct HbFwDelTapSel0_SPEC;
        impl crate::sealed::RegSpec for HbFwDelTapSel0_SPEC {
            type DataType = u32;
        }

        #[doc = "HB FW Calibration Delay Tap Select 0"]
        pub type HbFwDelTapSel0 = crate::RegValueT<HbFwDelTapSel0_SPEC>;

        impl HbFwDelTapSel0 {
            #[doc = "HB FW Calibration tap select for spi_data\\[0\\], POS clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL)."]
            #[inline(always)]
            pub fn data_bit0_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[0\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit0_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[1\\], POS Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit1_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HBs FW Calibration: Delay line tap select for spi_data\\[1\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit1_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[2\\], POS Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit2_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[2\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit2_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[3\\], POS Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit3_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[3\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit3_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for HbFwDelTapSel0 {
            #[inline(always)]
            fn default() -> HbFwDelTapSel0 {
                <crate::RegValueT<HbFwDelTapSel0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct HbFwDelTapSel1_SPEC;
        impl crate::sealed::RegSpec for HbFwDelTapSel1_SPEC {
            type DataType = u32;
        }

        #[doc = "HB FW Calibration Delay Tap Select 1"]
        pub type HbFwDelTapSel1 = crate::RegValueT<HbFwDelTapSel1_SPEC>;

        impl HbFwDelTapSel1 {
            #[doc = "HB FW Calibration tap select for spi_data\\[4\\], POS clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL)."]
            #[inline(always)]
            pub fn data_bit4_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[4\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit4_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                4,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[5\\], POS Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit5_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                8,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HBs FW Calibration: Delay line tap select for spi_data\\[5\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit5_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                12,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[6\\], POS Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit6_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[6\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit6_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                20,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[7\\], POS Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit7_tap_sel_pos(
                self,
            ) -> crate::common::RegisterField<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "HB FW Calibration: Delay line tap select for spi_data\\[7\\], NEG Clock Phase (note the mapping of spi_data to IO in DEVICE.CTL.DATA_SEL).\nSee DATA_BIT0_TAP_SEL."]
            #[inline(always)]
            pub fn data_bit7_tap_sel_neg(
                self,
            ) -> crate::common::RegisterField<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                HbFwDelTapSel1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    HbFwDelTapSel1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for HbFwDelTapSel1 {
            #[inline(always)]
            fn default() -> HbFwDelTapSel1 {
                <crate::RegValueT<HbFwDelTapSel1_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "Serial Memory Interface"]
    #[non_exhaustive]
    pub struct _Axi;

    #[doc = "Serial Memory Interface"]
    pub type Axi = &'static _Axi;

    unsafe impl ::core::marker::Sync for _Axi {}
    impl _Axi {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "MPC Memory Protection Controller registers"]
        #[inline(always)]
        pub const fn mpc(self) -> crate::smif::core::axi::Mpc {
            unsafe {
                crate::smif::core::axi::_Mpc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize))
            }
        }
    }

    unsafe impl AsPtr for _Axi {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod axi {
        #[allow(unused_imports)]
        use crate::common::*;

        #[doc = "MPC Memory Protection Controller registers"]
        #[non_exhaustive]
        pub struct _Mpc;

        #[doc = "MPC Memory Protection Controller registers"]
        pub type Mpc = &'static _Mpc;

        unsafe impl ::core::marker::Sync for _Mpc {}
        impl _Mpc {
            #[inline(always)]
            pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
                &*(ptr as *const _)
            }

            #[inline(always)]
            pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
                self as *const Self as *mut u8
            }

            #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
            #[inline(always)]
            pub const fn cfg(
                &self,
            ) -> &'static crate::common::Reg<mpc::Cfg_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::Cfg_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(0usize),
                    )
                }
            }

            #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
            #[inline(always)]
            pub const fn ctrl(
                &self,
            ) -> &'static crate::common::Reg<mpc::Ctrl_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::Ctrl_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(256usize),
                    )
                }
            }

            #[doc = "Max value of block-based index register"]
            #[inline(always)]
            pub const fn blk_max(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkMax_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::BlkMax_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(260usize),
                    )
                }
            }

            #[doc = "Block size & initialization in progress"]
            #[inline(always)]
            pub const fn blk_cfg(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkCfg_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::BlkCfg_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(264usize),
                    )
                }
            }

            #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
            #[inline(always)]
            pub const fn blk_idx(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkIdx_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::BlkIdx_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(268usize),
                    )
                }
            }

            #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
            #[inline(always)]
            pub const fn blk_lut(
                &self,
            ) -> &'static crate::common::Reg<mpc::BlkLut_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::BlkLut_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(272usize),
                    )
                }
            }

            #[doc = "Control register with lock bit and auto-increment only"]
            #[inline(always)]
            pub const fn rot_ctrl(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotCtrl_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotCtrl_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(512usize),
                    )
                }
            }

            #[doc = "Max value of block-based index register for ROT"]
            #[inline(always)]
            pub const fn rot_blk_max(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkMax_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkMax_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(520usize),
                    )
                }
            }

            #[doc = "Same as BLK_CFG"]
            #[inline(always)]
            pub const fn rot_blk_cfg(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkCfg_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkCfg_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(524usize),
                    )
                }
            }

            #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
            #[inline(always)]
            pub const fn rot_blk_idx(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkIdx_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkIdx_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(528usize),
                    )
                }
            }

            #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
            #[inline(always)]
            pub const fn rot_blk_pc(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkPc_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkPc_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(532usize),
                    )
                }
            }

            #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
            #[inline(always)]
            pub const fn rot_blk_lut(
                &self,
            ) -> &'static crate::common::Reg<mpc::RotBlkLut_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<mpc::RotBlkLut_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(536usize),
                    )
                }
            }
        }

        unsafe impl AsPtr for _Mpc {
            fn as_ptr(&self) -> *mut u8 {
                self._svd2pac_as_ptr()
            }

            #[inline(always)]
            unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
                Self::_svd2pac_from_ptr(ptr)
            }
        }

        pub mod mpc {
            #[allow(unused_imports)]
            use crate::common::*;
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct Cfg_SPEC;
            impl crate::sealed::RegSpec for Cfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Config register with error response, RegionID PPC_MPC_MAIN is the security owner PC. The error response configuration is located in CFG.RESPONSE, only one such configuration exists applying to all protection contexts in the system."]
            pub type Cfg = crate::RegValueT<Cfg_SPEC>;

            impl Cfg {
                #[doc = "Response Configuration for Security and PC violations\n0: Read-Zero Write Ignore (RAZ/WI)\n1: Bus Error"]
                #[inline(always)]
                pub fn response(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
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
            pub struct Ctrl_SPEC;
            impl crate::sealed::RegSpec for Ctrl_SPEC {
                type DataType = u32;
            }

            #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
            pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

            impl Ctrl {
                #[doc = "Auto-increment BLK_IDX by 1 for this protection context as a side effect of each read/write access to BLK_LUT"]
                #[inline(always)]
                pub fn auto_inc(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Security lockdown for this protection context. Software can set this bit but not clear it once set.  When set, write operations to BLK_LUT are not possible  from this protection context. Setting LOCK also blocks writes to CTRL itself (for that PC copy). All writes are ignored."]
                #[inline(always)]
                pub fn lock(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for Ctrl {
                #[inline(always)]
                fn default() -> Ctrl {
                    <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(256)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkMax_SPEC;
            impl crate::sealed::RegSpec for BlkMax_SPEC {
                type DataType = u32;
            }

            #[doc = "Max value of block-based index register"]
            pub type BlkMax = crate::RegValueT<BlkMax_SPEC>;

            impl BlkMax {
                #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; See product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    BlkMax_SPEC,
                    crate::common::R,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        BlkMax_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for BlkMax {
                #[inline(always)]
                fn default() -> BlkMax {
                    <crate::RegValueT<BlkMax_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkCfg_SPEC;
            impl crate::sealed::RegSpec for BlkCfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Block size & initialization in progress"]
            pub type BlkCfg = crate::RegValueT<BlkCfg_SPEC>;

            impl BlkCfg {
                #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ... up to 15: 1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn block_size(
                    self,
                ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, BlkCfg_SPEC, crate::common::R>
                {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        BlkCfg_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }

                #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to BLK_LUT is blocked (BLK_IDX increment is also ignored). The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
                #[inline(always)]
                pub fn init_in_progress(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkCfg_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<31,1,0,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
                }
            }
            impl ::core::default::Default for BlkCfg {
                #[inline(always)]
                fn default() -> BlkCfg {
                    <crate::RegValueT<BlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkIdx_SPEC;
            impl crate::sealed::RegSpec for BlkIdx_SPEC {
                type DataType = u32;
            }

            #[doc = "Index of 32-block group accessed through BLK_LUT (Separate IDX for each PC depending on access_pc)"]
            pub type BlkIdx = crate::RegValueT<BlkIdx_SPEC>;

            impl BlkIdx {
                #[doc = "Index value for accessing block-based lookup table using BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    BlkIdx_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        BlkIdx_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for BlkIdx {
                #[inline(always)]
                fn default() -> BlkIdx {
                    <crate::RegValueT<BlkIdx_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct BlkLut_SPEC;
            impl crate::sealed::RegSpec for BlkLut_SPEC {
                type DataType = u32;
            }

            #[doc = "NS status for 32 blocks at BLK_IDX with PC=<access_pc>"]
            pub type BlkLut = crate::RegValueT<BlkLut_SPEC>;

            impl BlkLut {
                #[doc = "NS bit for block 0 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 1 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 2 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 3 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 4 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 5 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 6 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 7 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 8 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns8(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 9 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns9(
                    self,
                ) -> crate::common::RegisterFieldBool<9, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<9,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 10 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns10(
                    self,
                ) -> crate::common::RegisterFieldBool<10, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<10,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 11 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns11(
                    self,
                ) -> crate::common::RegisterFieldBool<11, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<11,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 12 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns12(
                    self,
                ) -> crate::common::RegisterFieldBool<12, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<12,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 13 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns13(
                    self,
                ) -> crate::common::RegisterFieldBool<13, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<13,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 14 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns14(
                    self,
                ) -> crate::common::RegisterFieldBool<14, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<14,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 15 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns15(
                    self,
                ) -> crate::common::RegisterFieldBool<15, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<15,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 16 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns16(
                    self,
                ) -> crate::common::RegisterFieldBool<16, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<16,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 17 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns17(
                    self,
                ) -> crate::common::RegisterFieldBool<17, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<17,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 18 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns18(
                    self,
                ) -> crate::common::RegisterFieldBool<18, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<18,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 19 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns19(
                    self,
                ) -> crate::common::RegisterFieldBool<19, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<19,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 20 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns20(
                    self,
                ) -> crate::common::RegisterFieldBool<20, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<20,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 21 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns21(
                    self,
                ) -> crate::common::RegisterFieldBool<21, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<21,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 22 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns22(
                    self,
                ) -> crate::common::RegisterFieldBool<22, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<22,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 23 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns23(
                    self,
                ) -> crate::common::RegisterFieldBool<23, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<23,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 24 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns24(
                    self,
                ) -> crate::common::RegisterFieldBool<24, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<24,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 25 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns25(
                    self,
                ) -> crate::common::RegisterFieldBool<25, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<25,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 26 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns26(
                    self,
                ) -> crate::common::RegisterFieldBool<26, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<26,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 27 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns27(
                    self,
                ) -> crate::common::RegisterFieldBool<27, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<27,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 28 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns28(
                    self,
                ) -> crate::common::RegisterFieldBool<28, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<28,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 29 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns29(
                    self,
                ) -> crate::common::RegisterFieldBool<29, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<29,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 30 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns30(
                    self,
                ) -> crate::common::RegisterFieldBool<30, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<30,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "NS bit for block 31 based on BLK_IDX"]
                #[inline(always)]
                pub fn attr_ns31(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkLut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for BlkLut {
                #[inline(always)]
                fn default() -> BlkLut {
                    <crate::RegValueT<BlkLut_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotCtrl_SPEC;
            impl crate::sealed::RegSpec for RotCtrl_SPEC {
                type DataType = u32;
            }

            #[doc = "Control register with lock bit and auto-increment only"]
            pub type RotCtrl = crate::RegValueT<RotCtrl_SPEC>;

            impl RotCtrl {
                #[doc = "Auto-increment BLK_IDX by 1 for each read/write of ROT_BLK_LUT"]
                #[inline(always)]
                pub fn auto_inc(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, RotCtrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Security lockdown for the root-of-trust configuration registers. Software can set this bit but not clear it once set.  When set, write operations to ROT_BLK_LUT are not possible. Write is ignored."]
                #[inline(always)]
                pub fn lock(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, RotCtrl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for RotCtrl {
                #[inline(always)]
                fn default() -> RotCtrl {
                    <crate::RegValueT<RotCtrl_SPEC> as RegisterValue<_>>::new(256)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkMax_SPEC;
            impl crate::sealed::RegSpec for RotBlkMax_SPEC {
                type DataType = u32;
            }

            #[doc = "Max value of block-based index register for ROT"]
            pub type RotBlkMax = crate::RegValueT<RotBlkMax_SPEC>;

            impl RotBlkMax {
                #[doc = "Maximum value of block-based index register.  The number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RotBlkMax_SPEC,
                    crate::common::R,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        RotBlkMax_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkMax {
                #[inline(always)]
                fn default() -> RotBlkMax {
                    <crate::RegValueT<RotBlkMax_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkCfg_SPEC;
            impl crate::sealed::RegSpec for RotBlkCfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Same as BLK_CFG"]
            pub type RotBlkCfg = crate::RegValueT<RotBlkCfg_SPEC>;

            impl RotBlkCfg {
                #[doc = "Block size of individually protected blocks (0: 32B, 1: 64B, ...up to 15:1MB)\nBlock size= (1<<(BLOCK_SIZE+5))\nThe number and size blocks in an MPC is design time configurable and for embedded memories defaults to covering the entire memory using 4kB blocks; see product datasheet for details on protection of external memories."]
                #[inline(always)]
                pub fn block_size(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkCfg_SPEC,
                    crate::common::R,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkCfg_SPEC,
                        crate::common::R,
                    >::from_register(self, 0)
                }

                #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to ROT_BLK_LUT is RAZWI. The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
                #[inline(always)]
                pub fn init_in_progress(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, RotBlkCfg_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<31,1,0,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
                }
            }
            impl ::core::default::Default for RotBlkCfg {
                #[inline(always)]
                fn default() -> RotBlkCfg {
                    <crate::RegValueT<RotBlkCfg_SPEC> as RegisterValue<_>>::new(2147483648)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkIdx_SPEC;
            impl crate::sealed::RegSpec for RotBlkIdx_SPEC {
                type DataType = u32;
            }

            #[doc = "Index of 8-block group accessed through ROT_BLK_LUT_*"]
            pub type RotBlkIdx = crate::RegValueT<RotBlkIdx_SPEC>;

            impl RotBlkIdx {
                #[doc = "Index value for accessing block-based lookup table using ROT_BLK_LUT. Programming out of LUT range is an user error and it loops back to \'0\' once overflow occurs."]
                #[inline(always)]
                pub fn value(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RotBlkIdx_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xffffffff,
                        1,
                        0,
                        u32,
                        u32,
                        RotBlkIdx_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkIdx {
                #[inline(always)]
                fn default() -> RotBlkIdx {
                    <crate::RegValueT<RotBlkIdx_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkPc_SPEC;
            impl crate::sealed::RegSpec for RotBlkPc_SPEC {
                type DataType = u32;
            }

            #[doc = "Protection context of 8-block group accesses through ROT_BLK_LUT"]
            pub type RotBlkPc = crate::RegValueT<RotBlkPc_SPEC>;

            impl RotBlkPc {
                #[doc = "Specify PC values for ROT_BLK_IDX and ROT_BLK_LUT"]
                #[inline(always)]
                pub fn pc(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkPc_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkPc_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkPc {
                #[inline(always)]
                fn default() -> RotBlkPc {
                    <crate::RegValueT<RotBlkPc_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct RotBlkLut_SPEC;
            impl crate::sealed::RegSpec for RotBlkLut_SPEC {
                type DataType = u32;
            }

            #[doc = "(R,W,NS) bits for 8 blocks at ROT_BLK_IDX for PC=ROT_BKL_PC"]
            pub type RotBlkLut = crate::RegValueT<RotBlkLut_SPEC>;

            impl RotBlkLut {
                #[doc = "W/R/NS bits for block 0 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 1 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr1(
                    self,
                ) -> crate::common::RegisterField<
                    4,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        4,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 2 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr2(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 3 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr3(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 4 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr4(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 5 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr5(
                    self,
                ) -> crate::common::RegisterField<
                    20,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        20,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 6 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr6(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "W/R/NS bits for block 7 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
                #[inline(always)]
                pub fn attr7(
                    self,
                ) -> crate::common::RegisterField<
                    28,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    RotBlkLut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        28,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        RotBlkLut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for RotBlkLut {
                #[inline(always)]
                fn default() -> RotBlkLut {
                    <crate::RegValueT<RotBlkLut_SPEC> as RegisterValue<_>>::new(0)
                }
            }
        }
    }

    #[doc = "IO Matrix (IOM)"]
    #[non_exhaustive]
    pub struct _SmifHsiom;

    #[doc = "IO Matrix (IOM)"]
    pub type SmifHsiom = &'static _SmifHsiom;

    unsafe impl ::core::marker::Sync for _SmifHsiom {}
    impl _SmifHsiom {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "AMUX splitter cell control"]
        #[inline(always)]
        pub const fn amux_split_ctl(
            &self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::common::Reg<smif_hsiom::AmuxSplitCtl_SPEC, crate::common::RW>,
            64,
            0x4,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(
                    self._svd2pac_as_ptr().add(0x2000usize),
                )
            }
        }

        #[doc = "Power/Ground Monitor cell control 0"]
        #[inline(always)]
        pub const fn monitor_ctl_0(
            &self,
        ) -> &'static crate::common::Reg<smif_hsiom::MonitorCtl0_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_hsiom::MonitorCtl0_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8704usize),
                )
            }
        }

        #[doc = "Power/Ground Monitor cell control 1"]
        #[inline(always)]
        pub const fn monitor_ctl_1(
            &self,
        ) -> &'static crate::common::Reg<smif_hsiom::MonitorCtl1_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_hsiom::MonitorCtl1_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8708usize),
                )
            }
        }

        #[doc = "Power/Ground Monitor cell control 2"]
        #[inline(always)]
        pub const fn monitor_ctl_2(
            &self,
        ) -> &'static crate::common::Reg<smif_hsiom::MonitorCtl2_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_hsiom::MonitorCtl2_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8712usize),
                )
            }
        }

        #[doc = "Power/Ground Monitor cell control 3"]
        #[inline(always)]
        pub const fn monitor_ctl_3(
            &self,
        ) -> &'static crate::common::Reg<smif_hsiom::MonitorCtl3_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_hsiom::MonitorCtl3_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(8716usize),
                )
            }
        }

        #[doc = "HSIOM port registers"]
        #[inline(always)]
        pub fn smif_prt(
            self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::smif::core::smif_hsiom::_SmifPrt,
            3,
            0x10,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
            }
        }

        #[doc = "HSIOM secure attribute port registers"]
        #[inline(always)]
        pub fn smif_secure_prt(
            self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::smif::core::smif_hsiom::_SmifSecurePrt,
            3,
            0x10,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(
                    self._svd2pac_as_ptr().add(0x1000usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _SmifHsiom {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod smif_hsiom {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct AmuxSplitCtl_SPEC;
        impl crate::sealed::RegSpec for AmuxSplitCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "AMUX splitter cell control"]
        pub type AmuxSplitCtl = crate::RegValueT<AmuxSplitCtl_SPEC>;

        impl AmuxSplitCtl {
            #[doc = "T-switch control for Left AMUXBUSA switch:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn switch_aa_sl(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, AmuxSplitCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,AmuxSplitCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "T-switch control for Right AMUXBUSA switch:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn switch_aa_sr(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, AmuxSplitCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,AmuxSplitCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "T-switch control for AMUXBUSA vssa/ground switch:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn switch_aa_s0(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, AmuxSplitCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,AmuxSplitCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "T-switch control for Left AMUXBUSB switch."]
            #[inline(always)]
            pub fn switch_bb_sl(
                self,
            ) -> crate::common::RegisterFieldBool<4, 1, 0, AmuxSplitCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<4,1,0,AmuxSplitCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "T-switch control for Right AMUXBUSB switch."]
            #[inline(always)]
            pub fn switch_bb_sr(
                self,
            ) -> crate::common::RegisterFieldBool<5, 1, 0, AmuxSplitCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<5,1,0,AmuxSplitCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "T-switch control for AMUXBUSB vssa/ground switch."]
            #[inline(always)]
            pub fn switch_bb_s0(
                self,
            ) -> crate::common::RegisterFieldBool<6, 1, 0, AmuxSplitCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<6,1,0,AmuxSplitCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for AmuxSplitCtl {
            #[inline(always)]
            fn default() -> AmuxSplitCtl {
                <crate::RegValueT<AmuxSplitCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonitorCtl0_SPEC;
        impl crate::sealed::RegSpec for MonitorCtl0_SPEC {
            type DataType = u32;
        }

        #[doc = "Power/Ground Monitor cell control 0"]
        pub type MonitorCtl0 = crate::RegValueT<MonitorCtl0_SPEC>;

        impl MonitorCtl0 {
            #[doc = "control for switch, which connects the power/ground supply to AMUXBUS_A/B respectively when switch is closed:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn monitor_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MonitorCtl0_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    MonitorCtl0_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MonitorCtl0 {
            #[inline(always)]
            fn default() -> MonitorCtl0 {
                <crate::RegValueT<MonitorCtl0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonitorCtl1_SPEC;
        impl crate::sealed::RegSpec for MonitorCtl1_SPEC {
            type DataType = u32;
        }

        #[doc = "Power/Ground Monitor cell control 1"]
        pub type MonitorCtl1 = crate::RegValueT<MonitorCtl1_SPEC>;

        impl MonitorCtl1 {
            #[doc = "control for switch, which connects the power/ground supply to AMUXBUS_A/B respectively when switch is closed:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn monitor_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MonitorCtl1_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    MonitorCtl1_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MonitorCtl1 {
            #[inline(always)]
            fn default() -> MonitorCtl1 {
                <crate::RegValueT<MonitorCtl1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonitorCtl2_SPEC;
        impl crate::sealed::RegSpec for MonitorCtl2_SPEC {
            type DataType = u32;
        }

        #[doc = "Power/Ground Monitor cell control 2"]
        pub type MonitorCtl2 = crate::RegValueT<MonitorCtl2_SPEC>;

        impl MonitorCtl2 {
            #[doc = "control for switch, which connects the power/ground supply to AMUXBUS_A/B respectively when switch is closed:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn monitor_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MonitorCtl2_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    MonitorCtl2_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MonitorCtl2 {
            #[inline(always)]
            fn default() -> MonitorCtl2 {
                <crate::RegValueT<MonitorCtl2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct MonitorCtl3_SPEC;
        impl crate::sealed::RegSpec for MonitorCtl3_SPEC {
            type DataType = u32;
        }

        #[doc = "Power/Ground Monitor cell control 3"]
        pub type MonitorCtl3 = crate::RegValueT<MonitorCtl3_SPEC>;

        impl MonitorCtl3 {
            #[doc = "control for switch, which connects the power/ground supply to AMUXBUS_A/B respectively when switch is closed:\n\'0\': switch open.\n\'1\': switch closed."]
            #[inline(always)]
            pub fn monitor_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                MonitorCtl3_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    MonitorCtl3_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for MonitorCtl3 {
            #[inline(always)]
            fn default() -> MonitorCtl3 {
                <crate::RegValueT<MonitorCtl3_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc = "HSIOM port registers"]
        #[non_exhaustive]
        pub struct _SmifPrt;

        #[doc = "HSIOM port registers"]
        pub type SmifPrt = &'static _SmifPrt;

        unsafe impl ::core::marker::Sync for _SmifPrt {}
        impl _SmifPrt {
            #[inline(always)]
            pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
                &*(ptr as *const _)
            }

            #[inline(always)]
            pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
                self as *const Self as *mut u8
            }

            #[doc = "Port selection 0"]
            #[inline(always)]
            pub const fn port_sel0(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::PortSel0_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::PortSel0_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(0usize),
                    )
                }
            }

            #[doc = "Port selection 1"]
            #[inline(always)]
            pub const fn port_sel1(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::PortSel1_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::PortSel1_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(4usize),
                    )
                }
            }
        }

        unsafe impl AsPtr for _SmifPrt {
            fn as_ptr(&self) -> *mut u8 {
                self._svd2pac_as_ptr()
            }

            #[inline(always)]
            unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
                Self::_svd2pac_from_ptr(ptr)
            }
        }

        pub mod smif_prt {
            #[allow(unused_imports)]
            use crate::common::*;
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct PortSel0_SPEC;
            impl crate::sealed::RegSpec for PortSel0_SPEC {
                type DataType = u32;
            }

            #[doc = "Port selection 0"]
            pub type PortSel0 = crate::RegValueT<PortSel0_SPEC>;

            impl PortSel0 {
                #[doc = "Selects connection for IO pin 0 route."]
                #[inline(always)]
                pub fn io0_sel(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x1f,
                    1,
                    0,
                    port_sel0::Io0Sel,
                    port_sel0::Io0Sel,
                    PortSel0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x1f,
                        1,
                        0,
                        port_sel0::Io0Sel,
                        port_sel0::Io0Sel,
                        PortSel0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects connection for IO pin 1 route."]
                #[inline(always)]
                pub fn io1_sel(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects connection for IO pin 2 route."]
                #[inline(always)]
                pub fn io2_sel(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects connection for IO pin 3 route."]
                #[inline(always)]
                pub fn io3_sel(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for PortSel0 {
                #[inline(always)]
                fn default() -> PortSel0 {
                    <crate::RegValueT<PortSel0_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod port_sel0 {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct Io0Sel_SPEC;
                pub type Io0Sel = crate::EnumBitfieldStruct<u8, Io0Sel_SPEC>;
                impl Io0Sel {
                    #[doc = "GPIO controls \'out\'"]
                    pub const GPIO: Self = Self::new(0);

                    #[doc = "GPIO controls \'out\', DSI controls \'output enable\'"]
                    pub const GPIO_DSI: Self = Self::new(1);

                    #[doc = "DSI controls \'out\' and \'output enable\'"]
                    pub const DSI_DSI: Self = Self::new(2);

                    #[doc = "DSI controls \'out\', GPIO controls \'output enable\'"]
                    pub const DSI_GPIO: Self = Self::new(3);

                    #[doc = "Analog mux bus A"]
                    pub const AMUXA: Self = Self::new(4);

                    #[doc = "Analog mux bus B"]
                    pub const AMUXB: Self = Self::new(5);

                    #[doc = "Analog mux bus A, DSI control"]
                    pub const AMUXA_DSI: Self = Self::new(6);

                    #[doc = "Analog mux bus B, DSI control"]
                    pub const AMUXB_DSI: Self = Self::new(7);

                    #[doc = "Active functionality 0"]
                    pub const ACT_0: Self = Self::new(8);

                    #[doc = "Active functionality 1"]
                    pub const ACT_1: Self = Self::new(9);

                    #[doc = "Active functionality 2"]
                    pub const ACT_2: Self = Self::new(10);

                    #[doc = "Active functionality 3"]
                    pub const ACT_3: Self = Self::new(11);

                    #[doc = "DeepSleep functionality 0"]
                    pub const DS_0: Self = Self::new(12);

                    #[doc = "DeepSleep functionality 1"]
                    pub const DS_1: Self = Self::new(13);

                    #[doc = "DeepSleep functionality 2"]
                    pub const DS_2: Self = Self::new(14);

                    #[doc = "DeepSleep functionality 3"]
                    pub const DS_3: Self = Self::new(15);

                    #[doc = "Active functionality 4"]
                    pub const ACT_4: Self = Self::new(16);

                    #[doc = "Active functionality 5"]
                    pub const ACT_5: Self = Self::new(17);

                    #[doc = "Active functionality 6"]
                    pub const ACT_6: Self = Self::new(18);

                    #[doc = "Active functionality 7"]
                    pub const ACT_7: Self = Self::new(19);

                    #[doc = "Active functionality 8"]
                    pub const ACT_8: Self = Self::new(20);

                    #[doc = "Active functionality 9"]
                    pub const ACT_9: Self = Self::new(21);

                    #[doc = "Active functionality 10"]
                    pub const ACT_10: Self = Self::new(22);

                    #[doc = "Active functionality 11"]
                    pub const ACT_11: Self = Self::new(23);

                    #[doc = "Active functionality 12"]
                    pub const ACT_12: Self = Self::new(24);

                    #[doc = "Active functionality 13"]
                    pub const ACT_13: Self = Self::new(25);

                    #[doc = "Active functionality 14. Use this setting for AUX functionality (PRT0_PORT_SEL0 for DATA LSBs)."]
                    pub const ACT_14: Self = Self::new(26);

                    #[doc = "Active functionality 15. Use this setting for SMIF functionality (PRT0_PORT_SEL0 for DATA LSBs, PRT1_PORT_SEL0 for CLK, PRT2_PORT_SEL0 for RWDS)."]
                    pub const ACT_15: Self = Self::new(27);

                    #[doc = "DeepSleep functionality 4"]
                    pub const DS_4: Self = Self::new(28);

                    #[doc = "DeepSleep functionality 5"]
                    pub const DS_5: Self = Self::new(29);

                    #[doc = "DeepSleep functionality 6"]
                    pub const DS_6: Self = Self::new(30);

                    #[doc = "DeepSleep functionality 7"]
                    pub const DS_7: Self = Self::new(31);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct PortSel1_SPEC;
            impl crate::sealed::RegSpec for PortSel1_SPEC {
                type DataType = u32;
            }

            #[doc = "Port selection 1"]
            pub type PortSel1 = crate::RegValueT<PortSel1_SPEC>;

            impl PortSel1 {
                #[doc = "Selects connection for IO pin 4 route.\nSee PORT_SEL0 for connection details. PRT0_PORT_SEL1 is used for DATA MSBs."]
                #[inline(always)]
                pub fn io4_sel(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects connection for IO pin 5 route."]
                #[inline(always)]
                pub fn io5_sel(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects connection for IO pin 6 route."]
                #[inline(always)]
                pub fn io6_sel(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects connection for IO pin 7 route."]
                #[inline(always)]
                pub fn io7_sel(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    PortSel1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        PortSel1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for PortSel1 {
                #[inline(always)]
                fn default() -> PortSel1 {
                    <crate::RegValueT<PortSel1_SPEC> as RegisterValue<_>>::new(0)
                }
            }
        }

        #[doc = "HSIOM secure attribute port registers"]
        #[non_exhaustive]
        pub struct _SmifSecurePrt;

        #[doc = "HSIOM secure attribute port registers"]
        pub type SmifSecurePrt = &'static _SmifSecurePrt;

        unsafe impl ::core::marker::Sync for _SmifSecurePrt {}
        impl _SmifSecurePrt {
            #[inline(always)]
            pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
                &*(ptr as *const _)
            }

            #[inline(always)]
            pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
                self as *const Self as *mut u8
            }

            #[doc = "Non-Secure Mask"]
            #[inline(always)]
            pub const fn nonsecure_mask(
                &self,
            ) -> &'static crate::common::Reg<smif_secure_prt::NonsecureMask_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_secure_prt::NonsecureMask_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(0usize))
                }
            }
        }

        unsafe impl AsPtr for _SmifSecurePrt {
            fn as_ptr(&self) -> *mut u8 {
                self._svd2pac_as_ptr()
            }

            #[inline(always)]
            unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
                Self::_svd2pac_from_ptr(ptr)
            }
        }

        pub mod smif_secure_prt {
            #[allow(unused_imports)]
            use crate::common::*;
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct NonsecureMask_SPEC;
            impl crate::sealed::RegSpec for NonsecureMask_SPEC {
                type DataType = u32;
            }

            #[doc = "Non-Secure Mask"]
            pub type NonsecureMask = crate::RegValueT<NonsecureMask_SPEC>;

            impl NonsecureMask {
                #[doc = "Non-secure attribute for IO0. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO1. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO2. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO3. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO4. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO5. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO6. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Non-secure attribute for IO7. \n0 - Allows Secure access only.\n1 - Allows Non-secure access only."]
                #[inline(always)]
                pub fn nonsecure7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, NonsecureMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,NonsecureMask_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for NonsecureMask {
                #[inline(always)]
                fn default() -> NonsecureMask {
                    <crate::RegValueT<NonsecureMask_SPEC> as RegisterValue<_>>::new(255)
                }
            }
        }
    }

    #[doc = "IO port control/configuration"]
    #[non_exhaustive]
    pub struct _SmifGpio;

    #[doc = "IO port control/configuration"]
    pub type SmifGpio = &'static _SmifGpio;

    unsafe impl ::core::marker::Sync for _SmifGpio {}
    impl _SmifGpio {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Secure Interrupt port cause register 0"]
        #[inline(always)]
        pub const fn sec_intr_cause0(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::SecIntrCause0_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::SecIntrCause0_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(28672usize),
                )
            }
        }

        #[doc = "Secure Interrupt port cause register 1"]
        #[inline(always)]
        pub const fn sec_intr_cause1(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::SecIntrCause1_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::SecIntrCause1_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(28676usize),
                )
            }
        }

        #[doc = "Secure Interrupt port cause register 2"]
        #[inline(always)]
        pub const fn sec_intr_cause2(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::SecIntrCause2_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::SecIntrCause2_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(28680usize),
                )
            }
        }

        #[doc = "Secure Interrupt port cause register 3"]
        #[inline(always)]
        pub const fn sec_intr_cause3(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::SecIntrCause3_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::SecIntrCause3_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(28684usize),
                )
            }
        }

        #[doc = "Interrupt port cause register 0"]
        #[inline(always)]
        pub const fn intr_cause0(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::IntrCause0_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::IntrCause0_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32768usize),
                )
            }
        }

        #[doc = "Interrupt port cause register 1"]
        #[inline(always)]
        pub const fn intr_cause1(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::IntrCause1_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::IntrCause1_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32772usize),
                )
            }
        }

        #[doc = "Interrupt port cause register 2"]
        #[inline(always)]
        pub const fn intr_cause2(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::IntrCause2_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::IntrCause2_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32776usize),
                )
            }
        }

        #[doc = "Interrupt port cause register 3"]
        #[inline(always)]
        pub const fn intr_cause3(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::IntrCause3_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::IntrCause3_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32780usize),
                )
            }
        }

        #[doc = "Extern power supply detection register"]
        #[inline(always)]
        pub const fn vdd_active(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddActive_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddActive_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32784usize),
                )
            }
        }

        #[doc = "Supply detection interrupt register"]
        #[inline(always)]
        pub const fn vdd_intr(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddIntr_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddIntr_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32788usize),
                )
            }
        }

        #[doc = "Supply detection interrupt mask register"]
        #[inline(always)]
        pub const fn vdd_intr_mask(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddIntrMask_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddIntrMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32792usize),
                )
            }
        }

        #[doc = "Supply detection interrupt masked register"]
        #[inline(always)]
        pub const fn vdd_intr_masked(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddIntrMasked_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddIntrMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32796usize),
                )
            }
        }

        #[doc = "Supply detection interrupt set register"]
        #[inline(always)]
        pub const fn vdd_intr_set(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddIntrSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddIntrSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32800usize),
                )
            }
        }

        #[doc = "Power switch status"]
        #[inline(always)]
        pub const fn vdd_pwrsw_status(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddPwrswStatus_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddPwrswStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(32804usize),
                )
            }
        }

        #[doc = "Power Switch control"]
        #[inline(always)]
        pub const fn vdd_pwrsw_ctl(
            &self,
        ) -> &'static crate::common::Reg<smif_gpio::VddPwrswCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<smif_gpio::VddPwrswCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(33024usize),
                )
            }
        }

        #[doc = "GPIO port registers"]
        #[inline(always)]
        pub fn smif_prt(
            self,
        ) -> &'static crate::common::ClusterRegisterArray<
            crate::smif::core::smif_gpio::_SmifPrt,
            3,
            0x80,
        > {
            unsafe {
                crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
            }
        }
    }

    unsafe impl AsPtr for _SmifGpio {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod smif_gpio {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SecIntrCause0_SPEC;
        impl crate::sealed::RegSpec for SecIntrCause0_SPEC {
            type DataType = u32;
        }

        #[doc = "Secure Interrupt port cause register 0"]
        pub type SecIntrCause0 = crate::RegValueT<SecIntrCause0_SPEC>;

        impl SecIntrCause0 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PRT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SecIntrCause0_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    SecIntrCause0_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SecIntrCause0 {
            #[inline(always)]
            fn default() -> SecIntrCause0 {
                <crate::RegValueT<SecIntrCause0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SecIntrCause1_SPEC;
        impl crate::sealed::RegSpec for SecIntrCause1_SPEC {
            type DataType = u32;
        }

        #[doc = "Secure Interrupt port cause register 1"]
        pub type SecIntrCause1 = crate::RegValueT<SecIntrCause1_SPEC>;

        impl SecIntrCause1 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PORT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SecIntrCause1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    SecIntrCause1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SecIntrCause1 {
            #[inline(always)]
            fn default() -> SecIntrCause1 {
                <crate::RegValueT<SecIntrCause1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SecIntrCause2_SPEC;
        impl crate::sealed::RegSpec for SecIntrCause2_SPEC {
            type DataType = u32;
        }

        #[doc = "Secure Interrupt port cause register 2"]
        pub type SecIntrCause2 = crate::RegValueT<SecIntrCause2_SPEC>;

        impl SecIntrCause2 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PORT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SecIntrCause2_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    SecIntrCause2_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SecIntrCause2 {
            #[inline(always)]
            fn default() -> SecIntrCause2 {
                <crate::RegValueT<SecIntrCause2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct SecIntrCause3_SPEC;
        impl crate::sealed::RegSpec for SecIntrCause3_SPEC {
            type DataType = u32;
        }

        #[doc = "Secure Interrupt port cause register 3"]
        pub type SecIntrCause3 = crate::RegValueT<SecIntrCause3_SPEC>;

        impl SecIntrCause3 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PORT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SecIntrCause3_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    SecIntrCause3_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for SecIntrCause3 {
            #[inline(always)]
            fn default() -> SecIntrCause3 {
                <crate::RegValueT<SecIntrCause3_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrCause0_SPEC;
        impl crate::sealed::RegSpec for IntrCause0_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt port cause register 0"]
        pub type IntrCause0 = crate::RegValueT<IntrCause0_SPEC>;

        impl IntrCause0 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PRT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                IntrCause0_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    IntrCause0_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntrCause0 {
            #[inline(always)]
            fn default() -> IntrCause0 {
                <crate::RegValueT<IntrCause0_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrCause1_SPEC;
        impl crate::sealed::RegSpec for IntrCause1_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt port cause register 1"]
        pub type IntrCause1 = crate::RegValueT<IntrCause1_SPEC>;

        impl IntrCause1 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PORT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                IntrCause1_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    IntrCause1_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntrCause1 {
            #[inline(always)]
            fn default() -> IntrCause1 {
                <crate::RegValueT<IntrCause1_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrCause2_SPEC;
        impl crate::sealed::RegSpec for IntrCause2_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt port cause register 2"]
        pub type IntrCause2 = crate::RegValueT<IntrCause2_SPEC>;

        impl IntrCause2 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PORT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                IntrCause2_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    IntrCause2_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntrCause2 {
            #[inline(always)]
            fn default() -> IntrCause2 {
                <crate::RegValueT<IntrCause2_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrCause3_SPEC;
        impl crate::sealed::RegSpec for IntrCause3_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt port cause register 3"]
        pub type IntrCause3 = crate::RegValueT<IntrCause3_SPEC>;

        impl IntrCause3 {
            #[doc = "Each IO port has an associated bit field in this register. The bit field reflects the IO port\'s interrupt line (bit field i reflects \'gpio_interrupts\\[i\\]\' for IO port i). The register is used when the system uses a combined interrupt line \'gpio_interrupt\'. The software ISR reads the register to determine which IO port(s) is responsible for the combined interrupt line. Once, the IO port(s) is determined, the IO port\'s GPIO_PORT_INTR register is read to determine the IO pin(s) in the IO port that caused the interrupt.\n\'0\': Port has no pending interrupt\n\'1\': Port has pending interrupt"]
            #[inline(always)]
            pub fn port_int(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                IntrCause3_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    IntrCause3_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for IntrCause3 {
            #[inline(always)]
            fn default() -> IntrCause3 {
                <crate::RegValueT<IntrCause3_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddActive_SPEC;
        impl crate::sealed::RegSpec for VddActive_SPEC {
            type DataType = u32;
        }

        #[doc = "Extern power supply detection register"]
        pub type VddActive = crate::RegValueT<VddActive_SPEC>;

        impl VddActive {
            #[doc = "Indicates presence or absence of VDDIO supplies (i.e. other than VDDD, VDDA) on the device (supplies are numbered 0..n-1).  Note that VDDIO supplies have basic (crude) supply detectors only.  If separate, robust, brown-out detection is desired on IO supplies, on-chip or off-chip analog resources need to provide it.  For these bits to work reliable, the supply must be within valid spec range (per datasheet) or held at ground.  Any in-between voltage has an undefined result.\n\'0\': Supply is not present\n\'1\': Supply is present\n\nWhen multiple VDDIO supplies are present, they will be assigned in alphanumeric ascending order to these bits during implementation.\nFor example \'vddusb, vddio_0, vddio_a, vbackup, vddio_r, vddio_1\' are present then they will be assigned to these bits as below:\n0: vbackup, \n1: vddio_0, \n2: vddio_1,\n3: vddio_a,\n4: vddio_r,\n5: vddusb\'"]
            #[inline(always)]
            pub fn vddio_active(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                VddActive_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    VddActive_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
            #[inline(always)]
            pub fn vdda_active(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, VddActive_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<30,1,0,VddActive_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "This bit indicates presence of the VDDD supply.  This bit will always read-back 1.  The VDDD supply has robust brown-out protection monitoring and it is not possible to read back this register without a valid supply. (This bit is used in certain test-modes to observe the brown-out detector status.)"]
            #[inline(always)]
            pub fn vddd_active(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, VddActive_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,VddActive_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddActive {
            #[inline(always)]
            fn default() -> VddActive {
                <crate::RegValueT<VddActive_SPEC> as RegisterValue<_>>::new(2147483648)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddIntr_SPEC;
        impl crate::sealed::RegSpec for VddIntr_SPEC {
            type DataType = u32;
        }

        #[doc = "Supply detection interrupt register"]
        pub type VddIntr = crate::RegValueT<VddIntr_SPEC>;

        impl VddIntr {
            #[doc = "Supply state change detected.\n\'0\': No change to supply detected\n\'1\': Change to supply detected"]
            #[inline(always)]
            pub fn vddio_active(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                VddIntr_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    VddIntr_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
            #[inline(always)]
            pub fn vdda_active(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,VddIntr_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "The VDDD supply is always present during operation so a supply transition can not occur. This bit will always read back \'1\'."]
            #[inline(always)]
            pub fn vddd_active(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntr_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,VddIntr_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddIntr {
            #[inline(always)]
            fn default() -> VddIntr {
                <crate::RegValueT<VddIntr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddIntrMask_SPEC;
        impl crate::sealed::RegSpec for VddIntrMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Supply detection interrupt mask register"]
        pub type VddIntrMask = crate::RegValueT<VddIntrMask_SPEC>;

        impl VddIntrMask {
            #[doc = "Masks supply interrupt on VDDIO.\n\'0\': VDDIO interrupt forwarding disabled\n\'1\': VDDIO interrupt forwarding enabled"]
            #[inline(always)]
            pub fn vddio_active(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                VddIntrMask_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    VddIntrMask_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
            #[inline(always)]
            pub fn vdda_active(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,VddIntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the digital supply VDDD."]
            #[inline(always)]
            pub fn vddd_active(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntrMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,VddIntrMask_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddIntrMask {
            #[inline(always)]
            fn default() -> VddIntrMask {
                <crate::RegValueT<VddIntrMask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddIntrMasked_SPEC;
        impl crate::sealed::RegSpec for VddIntrMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "Supply detection interrupt masked register"]
        pub type VddIntrMasked = crate::RegValueT<VddIntrMasked_SPEC>;

        impl VddIntrMasked {
            #[doc = "Supply transition detected AND masked\n\'0\': Interrupt was not forwarded to CPU\n\'1\': Interrupt occurred and was forwarded to CPU"]
            #[inline(always)]
            pub fn vddio_active(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                VddIntrMasked_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    VddIntrMasked_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
            #[inline(always)]
            pub fn vdda_active(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<30,1,0,VddIntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the digital supply VDDD."]
            #[inline(always)]
            pub fn vddd_active(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntrMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<31,1,0,VddIntrMasked_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddIntrMasked {
            #[inline(always)]
            fn default() -> VddIntrMasked {
                <crate::RegValueT<VddIntrMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddIntrSet_SPEC;
        impl crate::sealed::RegSpec for VddIntrSet_SPEC {
            type DataType = u32;
        }

        #[doc = "Supply detection interrupt set register"]
        pub type VddIntrSet = crate::RegValueT<VddIntrSet_SPEC>;

        impl VddIntrSet {
            #[doc = "Sets supply interrupt.\n\'0\': Interrupt state not affected\n\'1\': Interrupt set"]
            #[inline(always)]
            pub fn vddio_active(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                VddIntrSet_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffff,
                    1,
                    0,
                    u16,
                    u16,
                    VddIntrSet_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
            #[inline(always)]
            pub fn vdda_active(
                self,
            ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<30,1,0,VddIntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Same as VDDIO_ACTIVE for the digital supply VDDD."]
            #[inline(always)]
            pub fn vddd_active(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntrSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,VddIntrSet_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddIntrSet {
            #[inline(always)]
            fn default() -> VddIntrSet {
                <crate::RegValueT<VddIntrSet_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddPwrswStatus_SPEC;
        impl crate::sealed::RegSpec for VddPwrswStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "Power switch status"]
        pub type VddPwrswStatus = crate::RegValueT<VddPwrswStatus_SPEC>;

        impl VddPwrswStatus {
            #[doc = "Power Switch status."]
            #[inline(always)]
            pub fn pwrok(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, VddPwrswStatus_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,VddPwrswStatus_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddPwrswStatus {
            #[inline(always)]
            fn default() -> VddPwrswStatus {
                <crate::RegValueT<VddPwrswStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct VddPwrswCtl_SPEC;
        impl crate::sealed::RegSpec for VddPwrswCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "Power Switch control"]
        pub type VddPwrswCtl = crate::RegValueT<VddPwrswCtl_SPEC>;

        impl VddPwrswCtl {
            #[doc = "Inrush current limit level select."]
            #[inline(always)]
            pub fn ilim(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                u8,
                u8,
                VddPwrswCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    VddPwrswCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Threshold select."]
            #[inline(always)]
            pub fn thres_sel(
                self,
            ) -> crate::common::RegisterField<
                4,
                0x3,
                1,
                0,
                u8,
                u8,
                VddPwrswCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    4,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    VddPwrswCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Switch enable signal."]
            #[inline(always)]
            pub fn sw_on(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, VddPwrswCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,VddPwrswCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Switch is turn on and dc current limiting is disabled when PWROK_BYPASS and SW_ON are set to \'1\'"]
            #[inline(always)]
            pub fn pwrok_bypass(
                self,
            ) -> crate::common::RegisterFieldBool<9, 1, 0, VddPwrswCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<9,1,0,VddPwrswCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "This byte must be set to 0x3A for MODEHV to be taken affect by HW. When this byte is not equal to 0x3A, writes to MODEHV are ignored and HW ignores the value of MODEHV.\nDo not change MODEHV in the same write cycle as setting/clearing the MODEHV_LOCK code; Do these in separate write cycles. Only write to this field when the VDDIO is at the correct voltage. Wrong setting of MODEHV can cause damage to the part."]
            #[inline(always)]
            pub fn modehv_lock(
                self,
            ) -> crate::common::RegisterField<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                VddPwrswCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    VddPwrswCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Controls the bias circuit of 3.3V GPIOs\n1 = 3.3V supply mode\n0 = 1.8V supply mode\nThis bit can only be set/clear if MODEHV_LOCK==0x3A. SW/FW must make sure that VDDIO is at 1.8V before clearing the bit to 0. Failure to do so can cause damage to the part."]
            #[inline(always)]
            pub fn modehv(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, VddPwrswCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,VddPwrswCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for VddPwrswCtl {
            #[inline(always)]
            fn default() -> VddPwrswCtl {
                <crate::RegValueT<VddPwrswCtl_SPEC> as RegisterValue<_>>::new(2147483648)
            }
        }

        #[doc = "GPIO port registers"]
        #[non_exhaustive]
        pub struct _SmifPrt;

        #[doc = "GPIO port registers"]
        pub type SmifPrt = &'static _SmifPrt;

        unsafe impl ::core::marker::Sync for _SmifPrt {}
        impl _SmifPrt {
            #[inline(always)]
            pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
                &*(ptr as *const _)
            }

            #[inline(always)]
            pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
                self as *const Self as *mut u8
            }

            #[doc = "Port output data register"]
            #[inline(always)]
            pub const fn out(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::Out_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::Out_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(0usize),
                    )
                }
            }

            #[doc = "Port output data clear register"]
            #[inline(always)]
            pub const fn out_clr(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::OutClr_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::OutClr_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(4usize),
                    )
                }
            }

            #[doc = "Port output data set register"]
            #[inline(always)]
            pub const fn out_set(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::OutSet_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::OutSet_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(8usize),
                    )
                }
            }

            #[doc = "Port output data invert register"]
            #[inline(always)]
            pub const fn out_inv(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::OutInv_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::OutInv_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(12usize),
                    )
                }
            }

            #[doc = "Port input state register"]
            #[inline(always)]
            pub const fn r#in(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::In_SPEC, crate::common::R> {
                unsafe {
                    crate::common::Reg::<smif_prt::In_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(16usize),
                    )
                }
            }

            #[doc = "Port interrupt status register"]
            #[inline(always)]
            pub const fn intr(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::Intr_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::Intr_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(20usize),
                    )
                }
            }

            #[doc = "Port interrupt mask register"]
            #[inline(always)]
            pub const fn intr_mask(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::IntrMask_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::IntrMask_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(24usize),
                    )
                }
            }

            #[doc = "Port interrupt masked status register"]
            #[inline(always)]
            pub const fn intr_masked(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::IntrMasked_SPEC, crate::common::R>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::IntrMasked_SPEC, crate::common::R>::from_ptr(
                        self._svd2pac_as_ptr().add(28usize),
                    )
                }
            }

            #[doc = "Port interrupt set register"]
            #[inline(always)]
            pub const fn intr_set(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::IntrSet_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::IntrSet_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(32usize),
                    )
                }
            }

            #[doc = "Port interrupt configuration register"]
            #[inline(always)]
            pub const fn intr_cfg(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::IntrCfg_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::IntrCfg_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(64usize),
                    )
                }
            }

            #[doc = "Port configuration register"]
            #[inline(always)]
            pub const fn cfg(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::Cfg_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::Cfg_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(68usize),
                    )
                }
            }

            #[doc = "Port input buffer configuration register"]
            #[inline(always)]
            pub const fn cfg_in(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgIn_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgIn_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(72usize),
                    )
                }
            }

            #[doc = "Port output buffer configuration register"]
            #[inline(always)]
            pub const fn cfg_out(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgOut_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgOut_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(76usize),
                    )
                }
            }

            #[doc = "Port SIO configuration register"]
            #[inline(always)]
            pub const fn cfg_sio(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgSio_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgSio_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(80usize),
                    )
                }
            }

            #[doc = "Port input buffer AUTOLVL configuration register for S40E GPIO"]
            #[inline(always)]
            pub const fn cfg_in_autolvl(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgInAutolvl_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgInAutolvl_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(88usize),
                    )
                }
            }

            #[doc = "Port output buffer configuration register 2"]
            #[inline(always)]
            pub const fn cfg_out2(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgOut2_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgOut2_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(96usize),
                    )
                }
            }

            #[doc = "Port output buffer slew extension configuration register"]
            #[inline(always)]
            pub const fn cfg_slew_ext(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgSlewExt_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgSlewExt_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(100usize),
                    )
                }
            }

            #[doc = "Port output buffer drive sel extension configuration register"]
            #[inline(always)]
            pub const fn cfg_drive_ext0(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgDriveExt0_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgDriveExt0_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(104usize),
                    )
                }
            }

            #[doc = "Port output buffer drive sel extension configuration register"]
            #[inline(always)]
            pub const fn cfg_drive_ext1(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgDriveExt1_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgDriveExt1_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(108usize),
                    )
                }
            }

            #[doc = "Port output buffer configuration register 3"]
            #[inline(always)]
            pub const fn cfg_out3(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgOut3_SPEC, crate::common::RW>
            {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgOut3_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(112usize),
                    )
                }
            }

            #[doc = "Port resistor configuration register 3"]
            #[inline(always)]
            pub const fn cfg_res(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::CfgRes_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::CfgRes_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(116usize),
                    )
                }
            }

            #[doc = "Port MSCv3 AMUX enable"]
            #[inline(always)]
            pub const fn msc_ana(
                &self,
            ) -> &'static crate::common::Reg<smif_prt::MscAna_SPEC, crate::common::RW> {
                unsafe {
                    crate::common::Reg::<smif_prt::MscAna_SPEC, crate::common::RW>::from_ptr(
                        self._svd2pac_as_ptr().add(120usize),
                    )
                }
            }
        }

        unsafe impl AsPtr for _SmifPrt {
            fn as_ptr(&self) -> *mut u8 {
                self._svd2pac_as_ptr()
            }

            #[inline(always)]
            unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
                Self::_svd2pac_from_ptr(ptr)
            }
        }

        pub mod smif_prt {
            #[allow(unused_imports)]
            use crate::common::*;
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct Out_SPEC;
            impl crate::sealed::RegSpec for Out_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output data register"]
            pub type Out = crate::RegValueT<Out_SPEC>;

            impl Out {
                #[doc = "IO output data for pin 0\n\'0\': Output state set to \'0\'\n\'1\': Output state set to \'1\'"]
                #[inline(always)]
                pub fn out0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 1"]
                #[inline(always)]
                pub fn out1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 2"]
                #[inline(always)]
                pub fn out2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 3"]
                #[inline(always)]
                pub fn out3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 4"]
                #[inline(always)]
                pub fn out4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 5"]
                #[inline(always)]
                pub fn out5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 6"]
                #[inline(always)]
                pub fn out6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO output data for pin 7"]
                #[inline(always)]
                pub fn out7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, Out_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,Out_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for Out {
                #[inline(always)]
                fn default() -> Out {
                    <crate::RegValueT<Out_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct OutClr_SPEC;
            impl crate::sealed::RegSpec for OutClr_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output data clear register"]
            pub type OutClr = crate::RegValueT<OutClr_SPEC>;

            impl OutClr {
                #[doc = "IO clear output for pin 0:\n\'0\': Output state not affected.\n\'1\': Output state set to \'0\'."]
                #[inline(always)]
                pub fn out0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 1"]
                #[inline(always)]
                pub fn out1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 2"]
                #[inline(always)]
                pub fn out2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 3"]
                #[inline(always)]
                pub fn out3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 4"]
                #[inline(always)]
                pub fn out4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 5"]
                #[inline(always)]
                pub fn out5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 6"]
                #[inline(always)]
                pub fn out6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO clear output for pin 7"]
                #[inline(always)]
                pub fn out7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, OutClr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for OutClr {
                #[inline(always)]
                fn default() -> OutClr {
                    <crate::RegValueT<OutClr_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct OutSet_SPEC;
            impl crate::sealed::RegSpec for OutSet_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output data set register"]
            pub type OutSet = crate::RegValueT<OutSet_SPEC>;

            impl OutSet {
                #[doc = "IO set output for pin 0:\n\'0\': Output state not affected.\n\'1\': Output state set to \'1\'."]
                #[inline(always)]
                pub fn out0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 1"]
                #[inline(always)]
                pub fn out1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 2"]
                #[inline(always)]
                pub fn out2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 3"]
                #[inline(always)]
                pub fn out3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 4"]
                #[inline(always)]
                pub fn out4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 5"]
                #[inline(always)]
                pub fn out5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 6"]
                #[inline(always)]
                pub fn out6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO set output for pin 7"]
                #[inline(always)]
                pub fn out7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, OutSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for OutSet {
                #[inline(always)]
                fn default() -> OutSet {
                    <crate::RegValueT<OutSet_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct OutInv_SPEC;
            impl crate::sealed::RegSpec for OutInv_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output data invert register"]
            pub type OutInv = crate::RegValueT<OutInv_SPEC>;

            impl OutInv {
                #[doc = "IO invert output for pin 0:\n\'0\': Output state not affected.\n\'1\': Output state inverted (\'0\' => \'1\', \'1\' => \'0\')."]
                #[inline(always)]
                pub fn out0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 1"]
                #[inline(always)]
                pub fn out1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 2"]
                #[inline(always)]
                pub fn out2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 3"]
                #[inline(always)]
                pub fn out3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 4"]
                #[inline(always)]
                pub fn out4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 5"]
                #[inline(always)]
                pub fn out5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 6"]
                #[inline(always)]
                pub fn out6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO invert output for pin 7"]
                #[inline(always)]
                pub fn out7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, OutInv_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for OutInv {
                #[inline(always)]
                fn default() -> OutInv {
                    <crate::RegValueT<OutInv_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct In_SPEC;
            impl crate::sealed::RegSpec for In_SPEC {
                type DataType = u32;
            }

            #[doc = "Port input state register"]
            pub type In = crate::RegValueT<In_SPEC>;

            impl In {
                #[doc = "IO pin state for pin 0\n\'0\': Low logic level present on pin.\n\'1\': High logic level present on pin."]
                #[inline(always)]
                pub fn in0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<0,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 1"]
                #[inline(always)]
                pub fn in1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<1,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 2"]
                #[inline(always)]
                pub fn in2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<2,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 3"]
                #[inline(always)]
                pub fn in3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<3,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 4"]
                #[inline(always)]
                pub fn in4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<4,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 5"]
                #[inline(always)]
                pub fn in5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<5,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 6"]
                #[inline(always)]
                pub fn in6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<6,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 7"]
                #[inline(always)]
                pub fn in7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<7,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Reads of this register return the logical state of the filtered pin as selected in the INTR_CFG.FLT_SEL register."]
                #[inline(always)]
                pub fn flt_in(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, In_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<8,1,0,In_SPEC,crate::common::R>::from_register(self,0)
                }
            }
            impl ::core::default::Default for In {
                #[inline(always)]
                fn default() -> In {
                    <crate::RegValueT<In_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct Intr_SPEC;
            impl crate::sealed::RegSpec for Intr_SPEC {
                type DataType = u32;
            }

            #[doc = "Port interrupt status register"]
            pub type Intr = crate::RegValueT<Intr_SPEC>;

            impl Intr {
                #[doc = "Edge detect for IO pin 0\n\'0\': No edge was detected on pin.\n\'1\': An edge was detected on pin."]
                #[inline(always)]
                pub fn edge0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 1"]
                #[inline(always)]
                pub fn edge1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 2"]
                #[inline(always)]
                pub fn edge2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 3"]
                #[inline(always)]
                pub fn edge3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 4"]
                #[inline(always)]
                pub fn edge4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 5"]
                #[inline(always)]
                pub fn edge5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 6"]
                #[inline(always)]
                pub fn edge6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detect for IO pin 7"]
                #[inline(always)]
                pub fn edge7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Edge detected on filtered pin selected by INTR_CFG.FLT_SEL"]
                #[inline(always)]
                pub fn flt_edge(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,Intr_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 0"]
                #[inline(always)]
                pub fn in_in0(
                    self,
                ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<16,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 1"]
                #[inline(always)]
                pub fn in_in1(
                    self,
                ) -> crate::common::RegisterFieldBool<17, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<17,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 2"]
                #[inline(always)]
                pub fn in_in2(
                    self,
                ) -> crate::common::RegisterFieldBool<18, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<18,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 3"]
                #[inline(always)]
                pub fn in_in3(
                    self,
                ) -> crate::common::RegisterFieldBool<19, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<19,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 4"]
                #[inline(always)]
                pub fn in_in4(
                    self,
                ) -> crate::common::RegisterFieldBool<20, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<20,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 5"]
                #[inline(always)]
                pub fn in_in5(
                    self,
                ) -> crate::common::RegisterFieldBool<21, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<21,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 6"]
                #[inline(always)]
                pub fn in_in6(
                    self,
                ) -> crate::common::RegisterFieldBool<22, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<22,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "IO pin state for pin 7"]
                #[inline(always)]
                pub fn in_in7(
                    self,
                ) -> crate::common::RegisterFieldBool<23, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<23,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Filtered pin state for pin selected by INTR_CFG.FLT_SEL"]
                #[inline(always)]
                pub fn flt_in_in(
                    self,
                ) -> crate::common::RegisterFieldBool<24, 1, 0, Intr_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<24,1,0,Intr_SPEC,crate::common::R>::from_register(self,0)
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
            pub struct IntrMask_SPEC;
            impl crate::sealed::RegSpec for IntrMask_SPEC {
                type DataType = u32;
            }

            #[doc = "Port interrupt mask register"]
            pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

            impl IntrMask {
                #[doc = "Masks edge interrupt on IO pin 0\n\'0\': Pin interrupt forwarding disabled\n\'1\': Pin interrupt forwarding enabled"]
                #[inline(always)]
                pub fn edge0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 1"]
                #[inline(always)]
                pub fn edge1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 2"]
                #[inline(always)]
                pub fn edge2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 3"]
                #[inline(always)]
                pub fn edge3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 4"]
                #[inline(always)]
                pub fn edge4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 5"]
                #[inline(always)]
                pub fn edge5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 6"]
                #[inline(always)]
                pub fn edge6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on IO pin 7"]
                #[inline(always)]
                pub fn edge7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Masks edge interrupt on filtered pin selected by INTR_CFG.FLT_SEL"]
                #[inline(always)]
                pub fn flt_edge(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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

            #[doc = "Port interrupt masked status register"]
            pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

            impl IntrMasked {
                #[doc = "Edge detected AND masked on IO pin 0\n\'0\': Interrupt was not forwarded to CPU\n\'1\': Interrupt occurred and was forwarded to CPU"]
                #[inline(always)]
                pub fn edge0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 1"]
                #[inline(always)]
                pub fn edge1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 2"]
                #[inline(always)]
                pub fn edge2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 3"]
                #[inline(always)]
                pub fn edge3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 4"]
                #[inline(always)]
                pub fn edge4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 5"]
                #[inline(always)]
                pub fn edge5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 6"]
                #[inline(always)]
                pub fn edge6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<6,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on IO pin 7"]
                #[inline(always)]
                pub fn edge7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<7,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
                }

                #[doc = "Edge detected and masked on filtered pin selected by INTR_CFG.FLT_SEL"]
                #[inline(always)]
                pub fn flt_edge(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R>
                {
                    crate::common::RegisterFieldBool::<8,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
            pub struct IntrSet_SPEC;
            impl crate::sealed::RegSpec for IntrSet_SPEC {
                type DataType = u32;
            }

            #[doc = "Port interrupt set register"]
            pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

            impl IntrSet {
                #[doc = "Sets edge detect interrupt for IO pin 0\n\'0\': Interrupt state not affected\n\'1\': Interrupt set"]
                #[inline(always)]
                pub fn edge0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 1"]
                #[inline(always)]
                pub fn edge1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 2"]
                #[inline(always)]
                pub fn edge2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 3"]
                #[inline(always)]
                pub fn edge3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 4"]
                #[inline(always)]
                pub fn edge4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 5"]
                #[inline(always)]
                pub fn edge5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 6"]
                #[inline(always)]
                pub fn edge6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for IO pin 7"]
                #[inline(always)]
                pub fn edge7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets edge detect interrupt for filtered pin selected by INTR_CFG.FLT_SEL"]
                #[inline(always)]
                pub fn flt_edge(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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
            pub struct IntrCfg_SPEC;
            impl crate::sealed::RegSpec for IntrCfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Port interrupt configuration register"]
            pub type IntrCfg = crate::RegValueT<IntrCfg_SPEC>;

            impl IntrCfg {
                #[doc = "Sets which edge will trigger an IRQ for IO pin 0"]
                #[inline(always)]
                pub fn edge0_sel(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x3,
                    1,
                    0,
                    intr_cfg::Edge0Sel,
                    intr_cfg::Edge0Sel,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x3,
                        1,
                        0,
                        intr_cfg::Edge0Sel,
                        intr_cfg::Edge0Sel,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 1"]
                #[inline(always)]
                pub fn edge1_sel(
                    self,
                ) -> crate::common::RegisterField<
                    2,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        2,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 2"]
                #[inline(always)]
                pub fn edge2_sel(
                    self,
                ) -> crate::common::RegisterField<
                    4,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        4,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 3"]
                #[inline(always)]
                pub fn edge3_sel(
                    self,
                ) -> crate::common::RegisterField<
                    6,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        6,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 4"]
                #[inline(always)]
                pub fn edge4_sel(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 5"]
                #[inline(always)]
                pub fn edge5_sel(
                    self,
                ) -> crate::common::RegisterField<
                    10,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        10,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 6"]
                #[inline(always)]
                pub fn edge6_sel(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for IO pin 7"]
                #[inline(always)]
                pub fn edge7_sel(
                    self,
                ) -> crate::common::RegisterField<
                    14,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        14,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets which edge will trigger an IRQ for the glitch filtered pin (selected by INTR_CFG.FLT_SEL"]
                #[inline(always)]
                pub fn flt_edge_sel(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x3,
                    1,
                    0,
                    intr_cfg::FltEdgeSel,
                    intr_cfg::FltEdgeSel,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x3,
                        1,
                        0,
                        intr_cfg::FltEdgeSel,
                        intr_cfg::FltEdgeSel,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects which pin is routed through the 50ns glitch filter to provide a glitch-safe interrupt."]
                #[inline(always)]
                pub fn flt_sel(
                    self,
                ) -> crate::common::RegisterField<
                    18,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    IntrCfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        18,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        IntrCfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for IntrCfg {
                #[inline(always)]
                fn default() -> IntrCfg {
                    <crate::RegValueT<IntrCfg_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod intr_cfg {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct Edge0Sel_SPEC;
                pub type Edge0Sel = crate::EnumBitfieldStruct<u8, Edge0Sel_SPEC>;
                impl Edge0Sel {
                    #[doc = "Disabled"]
                    pub const DISABLE: Self = Self::new(0);

                    #[doc = "Rising edge"]
                    pub const RISING: Self = Self::new(1);

                    #[doc = "Falling edge"]
                    pub const FALLING: Self = Self::new(2);

                    #[doc = "Both rising and falling edges"]
                    pub const BOTH: Self = Self::new(3);
                }
                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct FltEdgeSel_SPEC;
                pub type FltEdgeSel = crate::EnumBitfieldStruct<u8, FltEdgeSel_SPEC>;
                impl FltEdgeSel {
                    #[doc = "Disabled"]
                    pub const DISABLE: Self = Self::new(0);

                    #[doc = "Rising edge"]
                    pub const RISING: Self = Self::new(1);

                    #[doc = "Falling edge"]
                    pub const FALLING: Self = Self::new(2);

                    #[doc = "Both rising and falling edges"]
                    pub const BOTH: Self = Self::new(3);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct Cfg_SPEC;
            impl crate::sealed::RegSpec for Cfg_SPEC {
                type DataType = u32;
            }

            #[doc = "Port configuration register"]
            pub type Cfg = crate::RegValueT<Cfg_SPEC>;

            impl Cfg {
                #[doc = "The GPIO drive mode for IO pin 0. Resistive pull-up and pull-down is selected in the drive mode.\nNote: when initializing IO\'s that are connected to a live bus (such as I2C), make sure the peripheral and HSIOM (HSIOM_PRT_SELx) is properly configured  before turning the IO on here to avoid producing glitches on the bus.\nNote: that peripherals other than GPIO & UDB/DSI directly control both the output and output-enable of the output buffer (peripherals can drive strong 0 or strong 1 in any mode except OFF=\'0\').  \nNote: D_OUT, D_OUT_EN are pins of GPIO cell."]
                #[inline(always)]
                pub fn drive_mode0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x7,
                    1,
                    0,
                    cfg::DriveMode0,
                    cfg::DriveMode0,
                    Cfg_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x7,
                        1,
                        0,
                        cfg::DriveMode0,
                        cfg::DriveMode0,
                        Cfg_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Enables the input buffer for IO pin 0.  This bit should be cleared when analog signals are present on the pin to avoid crowbar currents.  The output buffer can be used to drive analog signals high or low without issue.\n\'0\': Input buffer disabled\n\'1\': Input buffer enabled"]
                #[inline(always)]
                pub fn in_en0(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin 1"]
                #[inline(always)]
                pub fn drive_mode1(
                    self,
                ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<4,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 1"]
                #[inline(always)]
                pub fn in_en1(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin 2"]
                #[inline(always)]
                pub fn drive_mode2(
                    self,
                ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<8,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 2"]
                #[inline(always)]
                pub fn in_en2(
                    self,
                ) -> crate::common::RegisterFieldBool<11, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<11,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin 3"]
                #[inline(always)]
                pub fn drive_mode3(
                    self,
                ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<12,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 3"]
                #[inline(always)]
                pub fn in_en3(
                    self,
                ) -> crate::common::RegisterFieldBool<15, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<15,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin4"]
                #[inline(always)]
                pub fn drive_mode4(
                    self,
                ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<16,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 4"]
                #[inline(always)]
                pub fn in_en4(
                    self,
                ) -> crate::common::RegisterFieldBool<19, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<19,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin 5"]
                #[inline(always)]
                pub fn drive_mode5(
                    self,
                ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<20,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 5"]
                #[inline(always)]
                pub fn in_en5(
                    self,
                ) -> crate::common::RegisterFieldBool<23, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<23,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin 6"]
                #[inline(always)]
                pub fn drive_mode6(
                    self,
                ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<24,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 6"]
                #[inline(always)]
                pub fn in_en6(
                    self,
                ) -> crate::common::RegisterFieldBool<27, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<27,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "The GPIO drive mode for IO pin 7"]
                #[inline(always)]
                pub fn drive_mode7(
                    self,
                ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterField::<28,0x7,1,0,u8,u8,Cfg_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables the input buffer for IO pin 7"]
                #[inline(always)]
                pub fn in_en7(
                    self,
                ) -> crate::common::RegisterFieldBool<31, 1, 0, Cfg_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<31,1,0,Cfg_SPEC,crate::common::RW>::from_register(self,0)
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
                pub struct DriveMode0_SPEC;
                pub type DriveMode0 = crate::EnumBitfieldStruct<u8, DriveMode0_SPEC>;
                impl DriveMode0 {
                    #[doc = "Enables  CFG3.Bit 0 to control Port Pin 0."]
                    pub const CFG_3_EN: Self = Self::new(0);

                    #[doc = "N/A"]
                    pub const RSVD: Self = Self::new(1);

                    #[doc = "Resistive pull up"]
                    pub const PULLUP: Self = Self::new(2);

                    #[doc = "Resistive pull down"]
                    pub const PULLDOWN: Self = Self::new(3);

                    #[doc = "Open drain, drives low"]
                    pub const OD_DRIVESLOW: Self = Self::new(4);

                    #[doc = "Open drain, drives high"]
                    pub const OD_DRIVESHIGH: Self = Self::new(5);

                    #[doc = "Strong D_OUTput buffer"]
                    pub const STRONG: Self = Self::new(6);

                    #[doc = "Pull up or pull down"]
                    pub const PULLUP_DOWN: Self = Self::new(7);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgIn_SPEC;
            impl crate::sealed::RegSpec for CfgIn_SPEC {
                type DataType = u32;
            }

            #[doc = "Port input buffer configuration register"]
            pub type CfgIn = crate::RegValueT<CfgIn_SPEC>;

            impl CfgIn {
                #[doc = "Configures the pin 0 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel0_0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x1,
                    1,
                    0,
                    cfg_in::VtripSel00,
                    cfg_in::VtripSel00,
                    CfgIn_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x1,
                        1,
                        0,
                        cfg_in::VtripSel00,
                        cfg_in::VtripSel00,
                        CfgIn_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Configures the pin 1 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel1_0(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Configures the pin 2 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel2_0(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Configures the pin 3 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel3_0(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Configures the pin 4 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel4_0(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Configures the pin 5 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel5_0(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Configures the pin 6 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel6_0(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Configures the pin 7 input buffer mode (trip points and hysteresis)"]
                #[inline(always)]
                pub fn vtrip_sel7_0(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, CfgIn_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for CfgIn {
                #[inline(always)]
                fn default() -> CfgIn {
                    <crate::RegValueT<CfgIn_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod cfg_in {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct VtripSel00_SPEC;
                pub type VtripSel00 = crate::EnumBitfieldStruct<u8, VtripSel00_SPEC>;
                impl VtripSel00 {
                    #[doc = "Input buffer compatible with CMOS and I2C interfaces"]
                    pub const CMOS: Self = Self::new(0);

                    #[doc = "Input buffer compatible with TTL and MediaLB interfaces"]
                    pub const TTL: Self = Self::new(1);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgOut_SPEC;
            impl crate::sealed::RegSpec for CfgOut_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output buffer configuration register"]
            pub type CfgOut = crate::RegValueT<CfgOut_SPEC>;

            impl CfgOut {
                #[doc = "Enables slow slew rate for IO pin 0\n\'0\': Fast slew rate\n\'1\': Slow slew rate"]
                #[inline(always)]
                pub fn slow0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 1"]
                #[inline(always)]
                pub fn slow1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 2"]
                #[inline(always)]
                pub fn slow2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 3"]
                #[inline(always)]
                pub fn slow3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 4"]
                #[inline(always)]
                pub fn slow4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 5"]
                #[inline(always)]
                pub fn slow5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 6"]
                #[inline(always)]
                pub fn slow6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Enables slow slew rate for IO pin 7"]
                #[inline(always)]
                pub fn slow7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, CfgOut_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 0"]
                #[inline(always)]
                pub fn drive_sel0(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x3,
                    1,
                    0,
                    cfg_out::DriveSel0,
                    cfg_out::DriveSel0,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x3,
                        1,
                        0,
                        cfg_out::DriveSel0,
                        cfg_out::DriveSel0,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 1"]
                #[inline(always)]
                pub fn drive_sel1(
                    self,
                ) -> crate::common::RegisterField<
                    18,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        18,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 2"]
                #[inline(always)]
                pub fn drive_sel2(
                    self,
                ) -> crate::common::RegisterField<
                    20,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        20,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 3"]
                #[inline(always)]
                pub fn drive_sel3(
                    self,
                ) -> crate::common::RegisterField<
                    22,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        22,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 4"]
                #[inline(always)]
                pub fn drive_sel4(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 5"]
                #[inline(always)]
                pub fn drive_sel5(
                    self,
                ) -> crate::common::RegisterField<
                    26,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        26,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 6"]
                #[inline(always)]
                pub fn drive_sel6(
                    self,
                ) -> crate::common::RegisterField<
                    28,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        28,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 7"]
                #[inline(always)]
                pub fn drive_sel7(
                    self,
                ) -> crate::common::RegisterField<
                    30,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        30,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgOut {
                #[inline(always)]
                fn default() -> CfgOut {
                    <crate::RegValueT<CfgOut_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod cfg_out {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct DriveSel0_SPEC;
                pub type DriveSel0 = crate::EnumBitfieldStruct<u8, DriveSel0_SPEC>;
                impl DriveSel0 {
                    #[doc = "N/A"]
                    pub const DRIVE_SEL_ZERO: Self = Self::new(0);

                    #[doc = "N/A"]
                    pub const DRIVE_SEL_ONE: Self = Self::new(1);

                    #[doc = "N/A"]
                    pub const DRIVE_SEL_TWO: Self = Self::new(2);

                    #[doc = "N/A"]
                    pub const DRIVE_SEL_THREE: Self = Self::new(3);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgSio_SPEC;
            impl crate::sealed::RegSpec for CfgSio_SPEC {
                type DataType = u32;
            }

            #[doc = "Port SIO configuration register"]
            pub type CfgSio = crate::RegValueT<CfgSio_SPEC>;

            impl CfgSio {
                #[doc = "The regulated output mode is selected ONLY if the CFG.DRIVE_MODE bits are set to the strong pull up (Z_1 = \'5\') mode If the CFG.DRIVE_MODE bits are set to any other mode the regulated output buffer will be disabled and the standard CMOS output buffer is used."]
                #[inline(always)]
                pub fn vreg_en01(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn ibuf_sel01(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vtrip_sel01(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vref_sel01(
                    self,
                ) -> crate::common::RegisterField<
                    3,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        3,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Selects trip-point of input buffer. In single ended input buffer mode (IBUF01_SEL = \'0\'):\n0: input buffer functions as a CMOS input buffer.\n1: input buffer functions as a LVTTL input buffer.\nIn differential input buffer mode (IBUF01_SEL = \'1\'):                                                                  VTRIP_SEL=0:                                                                                                                                a) VREF_SEL=00, VOH_SEL=X -> Trip point=50 percent of vddio\nb) VREF_SEL=01, VOH_SEL=000 -> Trip point=Vohref (buffered)\nc) VREF_SEL=01, VOH_SEL=\\[1-7\\] -> Input buffer functions as CMOS input buffer.                                                                                                                                             \nd) VREF_SEL=10/11, VOH_SEL=000 -> Trip point=Amuxbus_a/b (buffered)\ne) VREF_SEL=10/11, VOH_SEL=\\[1-7\\]  ->  Input buffer functions as CMOS input buffer.                                                                                                                                             VTRIP_SEL=1:                                                                                                                                a) VREF_SEL=00, VOH_SEL=X -> Trip point=40 percent of vddio\nb) VREF_SEL=01, VOH_SEL=000 -> Trip point=0.5*Vohref\nc) VREF_SEL=01, VOH_SEL=\\[1-7\\] -> Input buffer functions as LVTTL input buffer.                                                                                                                                            d) VREF_SEL=10/11, VOH_SEL=000 -> Trip point=0.5*Amuxbus_a/b (buffered)\ne) VREF_SEL=10/11, VOH_SEL=\\[1-7\\]  -> Input buffer functions as LVTTL input buffer."]
                #[inline(always)]
                pub fn voh_sel01(
                    self,
                ) -> crate::common::RegisterField<
                    5,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        5,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vreg_en23(
                    self,
                ) -> crate::common::RegisterFieldBool<8, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<8,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn ibuf_sel23(
                    self,
                ) -> crate::common::RegisterFieldBool<9, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<9,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vtrip_sel23(
                    self,
                ) -> crate::common::RegisterFieldBool<10, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<10,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vref_sel23(
                    self,
                ) -> crate::common::RegisterField<
                    11,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        11,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn voh_sel23(
                    self,
                ) -> crate::common::RegisterField<
                    13,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        13,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vreg_en45(
                    self,
                ) -> crate::common::RegisterFieldBool<16, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<16,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn ibuf_sel45(
                    self,
                ) -> crate::common::RegisterFieldBool<17, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<17,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vtrip_sel45(
                    self,
                ) -> crate::common::RegisterFieldBool<18, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<18,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vref_sel45(
                    self,
                ) -> crate::common::RegisterField<
                    19,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        19,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn voh_sel45(
                    self,
                ) -> crate::common::RegisterField<
                    21,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        21,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vreg_en67(
                    self,
                ) -> crate::common::RegisterFieldBool<24, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<24,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn ibuf_sel67(
                    self,
                ) -> crate::common::RegisterFieldBool<25, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<25,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vtrip_sel67(
                    self,
                ) -> crate::common::RegisterFieldBool<26, 1, 0, CfgSio_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<26,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn vref_sel67(
                    self,
                ) -> crate::common::RegisterField<
                    27,
                    0x3,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        27,
                        0x3,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "N/A"]
                #[inline(always)]
                pub fn voh_sel67(
                    self,
                ) -> crate::common::RegisterField<
                    29,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSio_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        29,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSio_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgSio {
                #[inline(always)]
                fn default() -> CfgSio {
                    <crate::RegValueT<CfgSio_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgInAutolvl_SPEC;
            impl crate::sealed::RegSpec for CfgInAutolvl_SPEC {
                type DataType = u32;
            }

            #[doc = "Port input buffer AUTOLVL configuration register for S40E GPIO"]
            pub type CfgInAutolvl = crate::RegValueT<CfgInAutolvl_SPEC>;

            impl CfgInAutolvl {
                #[doc = "Configures the input buffer mode (trip points and hysteresis) for S40E GPIO upper bit.  Lower bit is still selected by CFG_IN.VTRIP_SEL0_0 field.  This field is used along with CFG_IN.VTRIP_SEL0_0 field as below:\n{CFG_IN_AUTOLVL.VTRIP_SEL0_1,CFG_IN.VTRIP_SEL0_0}:\n0,0: CMOS\n0,1: TTL\n1,0: input buffer is compatible with automotive.\n1,1: input buffer is compatible with MediaLB."]
                #[inline(always)]
                pub fn vtrip_sel0_1(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x1,
                    1,
                    0,
                    cfg_in_autolvl::VtripSel01,
                    cfg_in_autolvl::VtripSel01,
                    CfgInAutolvl_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x1,
                        1,
                        0,
                        cfg_in_autolvl::VtripSel01,
                        cfg_in_autolvl::VtripSel01,
                        CfgInAutolvl_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel1_1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel2_1(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel3_1(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel4_1(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel5_1(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel6_1(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "Input buffer compatible with automotive (elevated Vil) interfaces."]
                #[inline(always)]
                pub fn vtrip_sel7_1(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, CfgInAutolvl_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,CfgInAutolvl_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for CfgInAutolvl {
                #[inline(always)]
                fn default() -> CfgInAutolvl {
                    <crate::RegValueT<CfgInAutolvl_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod cfg_in_autolvl {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct VtripSel01_SPEC;
                pub type VtripSel01 = crate::EnumBitfieldStruct<u8, VtripSel01_SPEC>;
                impl VtripSel01 {
                    #[doc = "Input buffer compatible with CMOS/TTL interfaces as described in CFG_IN.VTRIP_SEL0_0."]
                    pub const CMOS_OR_TTL: Self = Self::new(0);

                    #[doc = "Input buffer compatible with AUTO/MediaLB (elevated Vil) interfaces when used along with CFG_IN.VTRIP_SEL0_0."]
                    pub const AUTO_OR_MEDIA_LB: Self = Self::new(1);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgOut2_SPEC;
            impl crate::sealed::RegSpec for CfgOut2_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output buffer configuration register 2"]
            pub type CfgOut2 = crate::RegValueT<CfgOut2_SPEC>;

            impl CfgOut2 {
                #[doc = "Sets the Drive Select Trim for  IO pin 0\n0 - Default (50ohms)\n1 - 120ohms\n2 - 90ohms\n3 - 60ohms\n4 - 50ohms\n5 - 30ohms\n6 - 20ohms\n7 - 15ohms"]
                #[inline(always)]
                pub fn ds_trim0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x7,
                    1,
                    0,
                    cfg_out2::DsTrim0,
                    cfg_out2::DsTrim0,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x7,
                        1,
                        0,
                        cfg_out2::DsTrim0,
                        cfg_out2::DsTrim0,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 1"]
                #[inline(always)]
                pub fn ds_trim1(
                    self,
                ) -> crate::common::RegisterField<
                    3,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        3,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 2"]
                #[inline(always)]
                pub fn ds_trim2(
                    self,
                ) -> crate::common::RegisterField<
                    6,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        6,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 3"]
                #[inline(always)]
                pub fn ds_trim3(
                    self,
                ) -> crate::common::RegisterField<
                    9,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        9,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 4"]
                #[inline(always)]
                pub fn ds_trim4(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 5"]
                #[inline(always)]
                pub fn ds_trim5(
                    self,
                ) -> crate::common::RegisterField<
                    15,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        15,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 6"]
                #[inline(always)]
                pub fn ds_trim6(
                    self,
                ) -> crate::common::RegisterField<
                    18,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        18,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive Select Trim for IO pin 7"]
                #[inline(always)]
                pub fn ds_trim7(
                    self,
                ) -> crate::common::RegisterField<
                    21,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut2_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        21,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut2_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgOut2 {
                #[inline(always)]
                fn default() -> CfgOut2 {
                    <crate::RegValueT<CfgOut2_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod cfg_out2 {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct DsTrim0_SPEC;
                pub type DsTrim0 = crate::EnumBitfieldStruct<u8, DsTrim0_SPEC>;
                impl DsTrim0 {
                    #[doc = "N/A"]
                    pub const DEFAULT: Self = Self::new(0);

                    #[doc = "N/A"]
                    pub const DS_120_OHM: Self = Self::new(1);

                    #[doc = "N/A"]
                    pub const DS_90_OHM: Self = Self::new(2);

                    #[doc = "N/A"]
                    pub const DS_60_OHM: Self = Self::new(3);

                    #[doc = "N/A"]
                    pub const DS_50_OHM: Self = Self::new(4);

                    #[doc = "N/A"]
                    pub const DS_30_OHM: Self = Self::new(5);

                    #[doc = "N/A"]
                    pub const DS_20_OHM: Self = Self::new(6);

                    #[doc = "N/A"]
                    pub const DS_15_OHM: Self = Self::new(7);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgSlewExt_SPEC;
            impl crate::sealed::RegSpec for CfgSlewExt_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output buffer slew extension configuration register"]
            pub type CfgSlewExt = crate::RegValueT<CfgSlewExt_SPEC>;

            impl CfgSlewExt {
                #[doc = "Enables slow slew rate for IO pin 0\n\'0\': Fast slew rate\n\'1\': Slow slew rate"]
                #[inline(always)]
                pub fn slew0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 1"]
                #[inline(always)]
                pub fn slew1(
                    self,
                ) -> crate::common::RegisterField<
                    4,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        4,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 2"]
                #[inline(always)]
                pub fn slew2(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 3"]
                #[inline(always)]
                pub fn slew3(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 4"]
                #[inline(always)]
                pub fn slew4(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 5"]
                #[inline(always)]
                pub fn slew5(
                    self,
                ) -> crate::common::RegisterField<
                    20,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        20,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 6"]
                #[inline(always)]
                pub fn slew6(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Slew rate for IO pin 7"]
                #[inline(always)]
                pub fn slew7(
                    self,
                ) -> crate::common::RegisterField<
                    28,
                    0x7,
                    1,
                    0,
                    u8,
                    u8,
                    CfgSlewExt_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        28,
                        0x7,
                        1,
                        0,
                        u8,
                        u8,
                        CfgSlewExt_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgSlewExt {
                #[inline(always)]
                fn default() -> CfgSlewExt {
                    <crate::RegValueT<CfgSlewExt_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgDriveExt0_SPEC;
            impl crate::sealed::RegSpec for CfgDriveExt0_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output buffer drive sel extension configuration register"]
            pub type CfgDriveExt0 = crate::RegValueT<CfgDriveExt0_SPEC>;

            impl CfgDriveExt0 {
                #[doc = "Sets the GPIO drive strength for IO pin 0"]
                #[inline(always)]
                pub fn drive_sel_ext0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 1"]
                #[inline(always)]
                pub fn drive_sel_ext1(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 2"]
                #[inline(always)]
                pub fn drive_sel_ext2(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 3"]
                #[inline(always)]
                pub fn drive_sel_ext3(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt0_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt0_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgDriveExt0 {
                #[inline(always)]
                fn default() -> CfgDriveExt0 {
                    <crate::RegValueT<CfgDriveExt0_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgDriveExt1_SPEC;
            impl crate::sealed::RegSpec for CfgDriveExt1_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output buffer drive sel extension configuration register"]
            pub type CfgDriveExt1 = crate::RegValueT<CfgDriveExt1_SPEC>;

            impl CfgDriveExt1 {
                #[doc = "Sets the GPIO drive strength for IO pin 4"]
                #[inline(always)]
                pub fn drive_sel_ext4(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 5"]
                #[inline(always)]
                pub fn drive_sel_ext5(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 6"]
                #[inline(always)]
                pub fn drive_sel_ext6(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the GPIO drive strength for IO pin 7"]
                #[inline(always)]
                pub fn drive_sel_ext7(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    CfgDriveExt1_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0x1f,
                        1,
                        0,
                        u8,
                        u8,
                        CfgDriveExt1_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgDriveExt1 {
                #[inline(always)]
                fn default() -> CfgDriveExt1 {
                    <crate::RegValueT<CfgDriveExt1_SPEC> as RegisterValue<_>>::new(0)
                }
            }

            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgOut3_SPEC;
            impl crate::sealed::RegSpec for CfgOut3_SPEC {
                type DataType = u32;
            }

            #[doc = "Port output buffer configuration register 3"]
            pub type CfgOut3 = crate::RegValueT<CfgOut3_SPEC>;

            impl CfgOut3 {
                #[doc = "Sets the Drive mode for pin 0.\nThis fields are valid only if CFG.DRIVE_MODE0=0.\nSee the bit value definitions below for functions."]
                #[inline(always)]
                pub fn drivemode_ext0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xf,
                    1,
                    0,
                    cfg_out3::DrivemodeExt0,
                    cfg_out3::DrivemodeExt0,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        cfg_out3::DrivemodeExt0,
                        cfg_out3::DrivemodeExt0,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 1."]
                #[inline(always)]
                pub fn drivemode_ext1(
                    self,
                ) -> crate::common::RegisterField<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        4,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 2."]
                #[inline(always)]
                pub fn drivemode_ext2(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 3."]
                #[inline(always)]
                pub fn drivemode_ext3(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 4."]
                #[inline(always)]
                pub fn drivemode_ext4(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 5."]
                #[inline(always)]
                pub fn drivemode_ext5(
                    self,
                ) -> crate::common::RegisterField<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        20,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 6."]
                #[inline(always)]
                pub fn drivemode_ext6(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets the Drive mode for pin 7."]
                #[inline(always)]
                pub fn drivemode_ext7(
                    self,
                ) -> crate::common::RegisterField<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgOut3_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        28,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgOut3_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgOut3 {
                #[inline(always)]
                fn default() -> CfgOut3 {
                    <crate::RegValueT<CfgOut3_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod cfg_out3 {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct DrivemodeExt0_SPEC;
                pub type DrivemodeExt0 = crate::EnumBitfieldStruct<u8, DrivemodeExt0_SPEC>;
                impl DrivemodeExt0 {
                    #[doc = "Hi Z \ndata_out_en=1: data_out=X-> HIZ, data_out_en=0, data_out=X-> HiZ"]
                    pub const HIGHZ: Self = Self::new(0);

                    #[doc = "Strong drive 0/1 when enabled - else pull_up and pull_down both enabled\ndata_out_en=1: data_out=1/0->Strong 1/0, data_out_en=0, data_out=X-> Pull Up & Pull Down"]
                    pub const PUPD: Self = Self::new(1);

                    #[doc = "Strong drive 0/1 when enabled - else pull_up  enabled\ndata_out_en=1: data_out= 1/0->Strong 1/0, data_out_en=0, data_out=X-> Pull Up"]
                    pub const PULLUP: Self = Self::new(2);

                    #[doc = "Strong drive 0/1 when enabled - else pull_down  enabled\ndata_out_en=1: data_out=1/0->Strong 1/0 , data_out_en=0, data_out=X-> Pull Down"]
                    pub const PULLDOWN: Self = Self::new(3);

                    #[doc = "Strong drive 0/1 when enabled - else HIZ\ndata_out_en=1: data_out=1/0-> Strong 1/0, data_out_en=0, data_out=X-> HiZ"]
                    pub const OE_0_HIZHIZ_0: Self = Self::new(4);

                    #[doc = "Strong drive 0/1 when enabled - else HIZ\ndata_out_en=1: data_out=1/0-> Strong 1/0, data_out_en=0, data_out=X-> HiZ"]
                    pub const OE_0_HIZHIZ_1: Self = Self::new(5);

                    #[doc = "Strong drive 0/1 when enabled - else HIZ\ndata_out_en=1: data_out=1/0-> Strong 1/0, data_out_en=0, data_out=X-> HiZ"]
                    pub const OE_0_HIZHIZ_2: Self = Self::new(6);

                    #[doc = "Strong drive 0/1 when enabled else data_out driven by pull_up or pull _down following data_out\ndata_out_en=1: data_out=1/0-> Strong 1/0, data_out_en=0, data_out=0-> pull_down, data_out_en=0,data_out=1->pull_up"]
                    pub const OE_0_PUPD: Self = Self::new(7);

                    #[doc = "Strong drive 0/1 when enabled else data_out driven by pull_up or HiZ following data_out\ndata_out_en=1: data_out=1/0-> Strong 1/0, data_out_en=0, data_out=0-> pull_down, data_out_en=0,data_out=1->pull_up"]
                    pub const OE_0_PUHIZ: Self = Self::new(8);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct CfgRes_SPEC;
            impl crate::sealed::RegSpec for CfgRes_SPEC {
                type DataType = u32;
            }

            #[doc = "Port resistor configuration register 3"]
            pub type CfgRes = crate::RegValueT<CfgRes_SPEC>;

            impl CfgRes {
                #[doc = "Sets resistor value in IO cell for pin 1.  - 50K pullup is NOT controlled by these bits. Used in conjuntion with CFG_OUT3\\[N\\]=OE0_PUHIZ (8)."]
                #[inline(always)]
                pub fn resistor_cfg0(
                    self,
                ) -> crate::common::RegisterField<
                    0,
                    0xf,
                    1,
                    0,
                    cfg_res::ResistorCfg0,
                    cfg_res::ResistorCfg0,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        0,
                        0xf,
                        1,
                        0,
                        cfg_res::ResistorCfg0,
                        cfg_res::ResistorCfg0,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg1(
                    self,
                ) -> crate::common::RegisterField<
                    4,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        4,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg2(
                    self,
                ) -> crate::common::RegisterField<
                    8,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        8,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg3(
                    self,
                ) -> crate::common::RegisterField<
                    12,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        12,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg4(
                    self,
                ) -> crate::common::RegisterField<
                    16,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        16,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg5(
                    self,
                ) -> crate::common::RegisterField<
                    20,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        20,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg6(
                    self,
                ) -> crate::common::RegisterField<
                    24,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        24,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }

                #[doc = "Sets resistor value in IO cell for pin 1."]
                #[inline(always)]
                pub fn resistor_cfg7(
                    self,
                ) -> crate::common::RegisterField<
                    28,
                    0xf,
                    1,
                    0,
                    u8,
                    u8,
                    CfgRes_SPEC,
                    crate::common::RW,
                > {
                    crate::common::RegisterField::<
                        28,
                        0xf,
                        1,
                        0,
                        u8,
                        u8,
                        CfgRes_SPEC,
                        crate::common::RW,
                    >::from_register(self, 0)
                }
            }
            impl ::core::default::Default for CfgRes {
                #[inline(always)]
                fn default() -> CfgRes {
                    <crate::RegValueT<CfgRes_SPEC> as RegisterValue<_>>::new(0)
                }
            }
            pub mod cfg_res {

                #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
                pub struct ResistorCfg0_SPEC;
                pub type ResistorCfg0 = crate::EnumBitfieldStruct<u8, ResistorCfg0_SPEC>;
                impl ResistorCfg0 {
                    #[doc = "Disable additional Pull-ups"]
                    pub const I_3_C_PU_DISABLE: Self = Self::new(0);

                    #[doc = "Pull-up 570 ohms"]
                    pub const I_3_C_PU_570: Self = Self::new(7);

                    #[doc = "Pull-up 720 Ohms"]
                    pub const I_3_C_PU_720: Self = Self::new(6);

                    #[doc = "Pull-up 840 Ohms"]
                    pub const I_3_C_PU_840: Self = Self::new(5);

                    #[doc = "Pull-up 1100 Ohms"]
                    pub const I_3_C_PU_1100: Self = Self::new(3);

                    #[doc = "Pull-up 1200 Ohms"]
                    pub const I_3_C_PU_1200: Self = Self::new(4);

                    #[doc = "Pull-up 1800 Ohms"]
                    pub const I_3_C_PU_1800: Self = Self::new(2);

                    #[doc = "Pull-up 2800 Ohms"]
                    pub const I_3_C_PU_2800: Self = Self::new(1);
                }
            }
            #[doc(hidden)]
            #[derive(Copy, Clone, Eq, PartialEq)]
            pub struct MscAna_SPEC;
            impl crate::sealed::RegSpec for MscAna_SPEC {
                type DataType = u32;
            }

            #[doc = "Port MSCv3 AMUX enable"]
            pub type MscAna = crate::RegValueT<MscAna_SPEC>;

            impl MscAna {
                #[doc = "IO pad 0 MSC_ANA_EN"]
                #[inline(always)]
                pub fn data0(
                    self,
                ) -> crate::common::RegisterFieldBool<0, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<0,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 1  MSC_ANA_EN."]
                #[inline(always)]
                pub fn data1(
                    self,
                ) -> crate::common::RegisterFieldBool<1, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<1,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 2  MSC_ANA_EN"]
                #[inline(always)]
                pub fn data2(
                    self,
                ) -> crate::common::RegisterFieldBool<2, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<2,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 3  MSC_ANA_EN"]
                #[inline(always)]
                pub fn data3(
                    self,
                ) -> crate::common::RegisterFieldBool<3, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<3,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 4  MSC_ANA_EN"]
                #[inline(always)]
                pub fn data4(
                    self,
                ) -> crate::common::RegisterFieldBool<4, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<4,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 5  MSC_ANA_EN"]
                #[inline(always)]
                pub fn data5(
                    self,
                ) -> crate::common::RegisterFieldBool<5, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<5,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 6  MSC_ANA_EN."]
                #[inline(always)]
                pub fn data6(
                    self,
                ) -> crate::common::RegisterFieldBool<6, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<6,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }

                #[doc = "IO pad 7  MSC_ANA_EN"]
                #[inline(always)]
                pub fn data7(
                    self,
                ) -> crate::common::RegisterFieldBool<7, 1, 0, MscAna_SPEC, crate::common::RW>
                {
                    crate::common::RegisterFieldBool::<7,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
                }
            }
            impl ::core::default::Default for MscAna {
                #[inline(always)]
                fn default() -> MscAna {
                    <crate::RegValueT<MscAna_SPEC> as RegisterValue<_>>::new(0)
                }
            }
        }
    }
}
