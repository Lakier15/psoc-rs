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
#[doc = r"RRAM controller registers"]
unsafe impl ::core::marker::Send for super::Rramc {}
unsafe impl ::core::marker::Sync for super::Rramc {}
impl super::Rramc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "RRAMC controller registers"]
    #[inline(always)]
    pub const fn rramc(self) -> crate::rramc::Rramc {
        unsafe { crate::rramc::_Rramc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(65536usize)) }
    }

    #[doc = "MPC Memory Protection Controller registers"]
    #[inline(always)]
    pub fn mpc(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::rramc::_Mpc, 2, 0x1000> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x11000usize))
        }
    }

    #[doc = "RRAM macro SFR registers"]
    #[inline(always)]
    pub const fn rram_sfr(self) -> crate::rramc::RramSfr {
        unsafe { crate::rramc::_RramSfr::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(77824usize)) }
    }
}

#[doc = "RRAMC controller registers"]
#[non_exhaustive]
pub struct _Rramc;

#[doc = "RRAMC controller registers"]
pub type Rramc = &'static _Rramc;

unsafe impl ::core::marker::Sync for _Rramc {}
impl _Rramc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "RRAMC AHB HRESP"]
    #[inline(always)]
    pub const fn ahb_hresp(
        &self,
    ) -> &'static crate::common::Reg<rramc::AhbHresp_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::AhbHresp_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "PC acquisition and releasing"]
    #[inline(always)]
    pub const fn pc_mask(
        &self,
    ) -> &'static crate::common::Reg<rramc::PcMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::PcMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Size of PROTECTED_NVM subregion (8KB * X)"]
    #[inline(always)]
    pub const fn rram_protected_x(
        &self,
    ) -> &'static crate::common::Reg<rramc::RramProtectedX_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<rramc::RramProtectedX_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Size of SFLASH_NVM subregion (8KB * Y)"]
    #[inline(always)]
    pub const fn rram_sflash_y(
        &self,
    ) -> &'static crate::common::Reg<rramc::RramSflashY_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<rramc::RramSflashY_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Size of WORK_NVM subregion (8KB * Z)"]
    #[inline(always)]
    pub const fn rram_work_z(
        &self,
    ) -> &'static crate::common::Reg<rramc::RramWorkZ_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<rramc::RramWorkZ_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }

    #[doc = "Size of MAIN_NVM subregion (8KB * N)"]
    #[inline(always)]
    pub const fn rram_main_n(
        &self,
    ) -> &'static crate::common::Reg<rramc::RramMainN_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<rramc::RramMainN_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "RRAM macro OSC control"]
    #[inline(always)]
    pub const fn rram_ctl(
        &self,
    ) -> &'static crate::common::Reg<rramc::RramCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::RramCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "PROTECTED_NVM lockable configuarion"]
    #[inline(always)]
    pub const fn protected_lockable_lock(
        &self,
    ) -> &'static crate::common::Reg<rramc::ProtectedLockableLock_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::ProtectedLockableLock_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "UDS control"]
    #[inline(always)]
    pub const fn uds_ctl(
        &self,
    ) -> &'static crate::common::Reg<rramc::UdsCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::UdsCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "Reclaimed size (KB) from upgradeable"]
    #[inline(always)]
    pub const fn reclaimed_main_nvm_size(
        &self,
    ) -> &'static crate::common::Reg<rramc::ReclaimedMainNvmSize_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::ReclaimedMainNvmSize_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(276usize),
            )
        }
    }

    #[doc = "Turn-off Tagbit post-read gating control check"]
    #[inline(always)]
    pub const fn tb_gating_ctl(
        &self,
    ) -> &'static crate::common::Reg<rramc::TbGatingCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rramc::TbGatingCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(280usize),
            )
        }
    }
}

unsafe impl AsPtr for _Rramc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod rramc {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AhbHresp_SPEC;
    impl crate::sealed::RegSpec for AhbHresp_SPEC {
        type DataType = u32;
    }

    #[doc = "RRAMC AHB HRESP"]
    pub type AhbHresp = crate::RegValueT<AhbHresp_SPEC>;

    impl AhbHresp {
        #[doc = "4\'b0000: No AHB bus error\n4\'b0001: OTP Tagbit\\[2:0\\] violation during write (the target OTP is tagged 3\'b111) or wrong interface updating OTP.\n4\'b0010: Post-read check Tagbit\\[2:0\\] violation during read (when target NVM/OTP tagged other than 3\'b000)\n4\'b0011: Post-read check address fault alarm\n4\'b0100: RARM IP AHB bus error (Needs to read RRAM SFR NVM_HRESP for causes of the error)\n4\'b0101: Incomplete write or 8/16 write on the protected interface\n4\'b0110: Indirect sequence where AHB write address mismatch with SFR NVM_ADDR on the protected interface or direct write target address not in defined range on the BISR interface\n4\'b0111: Programming PROTECTED_NVM lockable subsection when PROTECTED_LOCKABLE_LOCK.LOCK is locked (write-protected)\n4\'b1000: \n4\'b1001: Detecting UDS read access while UDS is locked\n4\'b1010: \n4\'b1011: \n4\'b1100: Executing indirect operation without a PC acquired\n4\'b1101: Transaction PC is different (or same PC but different HMASTER_ID) than the acquired PC or transaction PC is not PC0 in VIRGIN/SORT LCS\n4\'b1110: Executing forming or looped forming in SORT LCS\n4\'b1111: Protected interface MPC violation"]
        #[inline(always)]
        pub fn hresp(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, AhbHresp_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,AhbHresp_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0: No reset to AHB_HRESP\n1: Triggering reset to AHB_HRESP by hardware after one clock cycle"]
        #[inline(always)]
        pub fn reset_hresp(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, AhbHresp_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,AhbHresp_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AhbHresp {
        #[inline(always)]
        fn default() -> AhbHresp {
            <crate::RegValueT<AhbHresp_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PcMask_SPEC;
    impl crate::sealed::RegSpec for PcMask_SPEC {
        type DataType = u32;
    }

    #[doc = "PC acquisition and releasing"]
    pub type PcMask = crate::RegValueT<PcMask_SPEC>;

    impl PcMask {
        #[doc = "PC allowed for an indirect sequence"]
        #[inline(always)]
        pub fn pc(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, PcMask_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,PcMask_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "4\'b0000: Not locked, any PC can lock again\n4\'b1111: PC \\[3:0\\] locked\nPC_LOCK is redundantly implemented. Any other bit encoding during programming or at any instance in time, AHB bus error (while programming) is generated and fault/interrupt is triggered to the system fault reporting infrastructure"]
        #[inline(always)]
        pub fn pc_lock(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, PcMask_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,PcMask_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PcMask {
        #[inline(always)]
        fn default() -> PcMask {
            <crate::RegValueT<PcMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RramProtectedX_SPEC;
    impl crate::sealed::RegSpec for RramProtectedX_SPEC {
        type DataType = u32;
    }

    #[doc = "Size of PROTECTED_NVM subregion (8KB * X)"]
    pub type RramProtectedX = crate::RegValueT<RramProtectedX_SPEC>;

    impl RramProtectedX {
        #[doc = "Size of PROTECTED_NVM, same value as RTL parameter PROTECTED_X"]
        #[inline(always)]
        pub fn protected_x(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RramProtectedX_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RramProtectedX_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RramProtectedX {
        #[inline(always)]
        fn default() -> RramProtectedX {
            <crate::RegValueT<RramProtectedX_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RramSflashY_SPEC;
    impl crate::sealed::RegSpec for RramSflashY_SPEC {
        type DataType = u32;
    }

    #[doc = "Size of SFLASH_NVM subregion (8KB * Y)"]
    pub type RramSflashY = crate::RegValueT<RramSflashY_SPEC>;

    impl RramSflashY {
        #[doc = "Size of SFLASH_NVM, same value as RTL parameter SFLASH_Y"]
        #[inline(always)]
        pub fn sflash_y(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RramSflashY_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RramSflashY_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RramSflashY {
        #[inline(always)]
        fn default() -> RramSflashY {
            <crate::RegValueT<RramSflashY_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RramWorkZ_SPEC;
    impl crate::sealed::RegSpec for RramWorkZ_SPEC {
        type DataType = u32;
    }

    #[doc = "Size of WORK_NVM subregion (8KB * Z)"]
    pub type RramWorkZ = crate::RegValueT<RramWorkZ_SPEC>;

    impl RramWorkZ {
        #[doc = "Size of WORK_NVM, same value as RTL parameter WORK_Z"]
        #[inline(always)]
        pub fn work_z(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RramWorkZ_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RramWorkZ_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RramWorkZ {
        #[inline(always)]
        fn default() -> RramWorkZ {
            <crate::RegValueT<RramWorkZ_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RramMainN_SPEC;
    impl crate::sealed::RegSpec for RramMainN_SPEC {
        type DataType = u32;
    }

    #[doc = "Size of MAIN_NVM subregion (8KB * N)"]
    pub type RramMainN = crate::RegValueT<RramMainN_SPEC>;

    impl RramMainN {
        #[doc = "Size of MAIN_NVM, same value as RTL parameter MAIN_N"]
        #[inline(always)]
        pub fn main_n(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RramMainN_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RramMainN_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RramMainN {
        #[inline(always)]
        fn default() -> RramMainN {
            <crate::RegValueT<RramMainN_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RramCtl_SPEC;
    impl crate::sealed::RegSpec for RramCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "RRAM macro OSC control"]
    pub type RramCtl = crate::RegValueT<RramCtl_SPEC>;

    impl RramCtl {
        #[doc = "Enables the RRAM macro oscillator output with default oscillator frequency.\n0: Disabled .\n1: Enabled. \nThis is effective only when OSC_OUT_ON is 1."]
        #[inline(always)]
        pub fn osc_exclk160_en(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, RramCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,RramCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables the RRAM macro oscillator output with oscillator frequency/2.\n0: Disabled .\n1: Enabled. \nThis is effective only when OSC_OUT_ON is 1."]
        #[inline(always)]
        pub fn osc_exclk80_en(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, RramCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,RramCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables the RRAM macro oscillator output with oscillator frequency/4.\n0: Disabled .\n1: Enabled. \nThis is effective only when OSC_OUT_ON is 1."]
        #[inline(always)]
        pub fn osc_exclk40_en(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, RramCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,RramCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables the RRAM macro oscillator output with oscillator frequency/16.\n0: Disabled .\n1: Enabled. \nThis is effective only when OSC_OUT_ON is 1."]
        #[inline(always)]
        pub fn osc_exclk10_en(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, RramCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,RramCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Keep internal oscillator running. If osc_exkeeprun_i is \'0\', and the FSM\nsignals the internal oscillator to switch off, it is really switched off (without generating spikeson the clock signal). If osc_exkeeprun_i is \'1\' and the FSM signals the internal oscillator to switch off, it is not switched off. Instead it waits for osc_exkeeprun_i to become \'0\' and then isswitched off (without generating spikes on the clock signal). When osc_exkeeprun_i becomes\'1\', the internal oscillator is switched on again.\nNote: For NVM_OSCCONF.OSC_ON = \'0\', the oscillator is switched off independent of\nsignal osc_exkeeprun_i."]
        #[inline(always)]
        pub fn osc_exkeep_run(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, RramCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,RramCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables the RRAM macro oscillator output after RRAM reset.  Determines  the  reset  value  of\nNVM_OSCCONF.OSC_OUT Static signal of RRAM macro.\n0: Disabled .\n1: Enabled."]
        #[inline(always)]
        pub fn osc_out_on(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, RramCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,RramCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RramCtl {
        #[inline(always)]
        fn default() -> RramCtl {
            <crate::RegValueT<RramCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ProtectedLockableLock_SPEC;
    impl crate::sealed::RegSpec for ProtectedLockableLock_SPEC {
        type DataType = u32;
    }

    #[doc = "PROTECTED_NVM lockable configuarion"]
    pub type ProtectedLockableLock = crate::RegValueT<ProtectedLockableLock_SPEC>;

    impl ProtectedLockableLock {
        #[doc = "8\'h00: 1KB lockable subsection in PROTECTED_NVM\n8\'h01: 2KB lockable subsection in PROTECTED_NVM\n8\'h02: 3KB lockable subsection in PROTECTED_NVM\n..\n..\n8\'hfd: 254KB lockable subsection in PROTECTED_NVM\n8\'hfe: 255KB lockable subsection in PROTECTED_NVM\n8\'hff:  256KB lockable subsection in PROTECTED_NVM\nIn case size is larger than PROTECTERD_NVM, the entire PROTECTED_NVM is lockable, there is no upgradable subsection"]
        #[inline(always)]
        pub fn partition_size_0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            ProtectedLockableLock_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ProtectedLockableLock_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Redundant implementation of the size encoding\nIf bit\\[7:0\\] and bit\\[15:8\\] are different during programming or at any instance in time, AHB bus error (while programming) is generated and fault/interrupt is triggered to the system fault reporting infrastructure\nSW must write both PARTITION_SIZE_0/1 at the same transaction"]
        #[inline(always)]
        pub fn partition_size_1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            ProtectedLockableLock_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                ProtectedLockableLock_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "4\'b0000: Not locked, PARTITION_SIZE_0/1 changes and lockable programming are allowed\n4\'b1111: Locked, PARTITION_SIZE_0/1 changes and Lockable programming are NOT allowed except the topmost 1KB of lockable which is always writable regardless of \'LOCK\' status \nThe MXS22RRMC logic allows only 4\'b0000 and 4\'b1111. Any other bit encoding during programming or at any instance in time, AHB bus error (while programming) is generated and fault/interrupt is triggered to the host (fault reporting infrastructure)\nTrying to program PROTECTED_NVM lockable subsection or program/change PARTITION_SIZE_0/1 during locked LOCK triggers AHB bus error\nSW can write to PARTITION_SIZE and LOCK at the same transaction"]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterField<
            28,
            0xf,
            1,
            0,
            u8,
            u8,
            ProtectedLockableLock_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                ProtectedLockableLock_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ProtectedLockableLock {
        #[inline(always)]
        fn default() -> ProtectedLockableLock {
            <crate::RegValueT<ProtectedLockableLock_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct UdsCtl_SPEC;
    impl crate::sealed::RegSpec for UdsCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "UDS control"]
    pub type UdsCtl = crate::RegValueT<UdsCtl_SPEC>;

    impl UdsCtl {
        #[doc = "1\'b0: When LOCKED, read access triggers \'read-as-zero\' and no error\n1\'b1: When LOCKED, read access triggers AHB bus error"]
        #[inline(always)]
        pub fn config(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, UdsCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,UdsCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "4\'b0000: Not locked\n4\'b1111: Locked. No access to UDS_KEY. Once locked, cannot be changed till next reset\nThe MXS22RRMC logic allows only 4\'b0000 and 4\'b1111. Any other bit encoding during programming or at any instance in time, AHB bus error (while programming) is generated and fault/interrupt is triggered to the system fault reporting infrastructure"]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, UdsCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,UdsCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for UdsCtl {
        #[inline(always)]
        fn default() -> UdsCtl {
            <crate::RegValueT<UdsCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ReclaimedMainNvmSize_SPEC;
    impl crate::sealed::RegSpec for ReclaimedMainNvmSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Reclaimed size (KB) from upgradeable"]
    pub type ReclaimedMainNvmSize = crate::RegValueT<ReclaimedMainNvmSize_SPEC>;

    impl ReclaimedMainNvmSize {
        #[doc = "8\'h00: 0KB upgradeable reclaimed from PROTECTED_NVM\n8\'h01: 1KB upgradeable reclaimed from PROTECTED_NVM\n8\'h02: 2KB upgradeable reclaimed from PROTECTED_NVM\n..\n..\n8\'hfd: 253KB upgradeable reclaimed from PROTECTED_NVM\n8\'hfe: 254KB upgradeable reclaimed from PROTECTED_NVM\n8\'hff:  255KB upgradeable reclaimed from PROTECTED_NVM\nIn case the size of the reclaimed is larger than PROTECTERD_NVM, the entire PROTECTED_NVM is reclaimed, there is no PROTECTED_NVM"]
        #[inline(always)]
        pub fn reclaimed_size_0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            ReclaimedMainNvmSize_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                ReclaimedMainNvmSize_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Redundant implementation of RECLAIMED_SIZE encoding\nIf bit\\[7:0\\] and bit\\[15:8\\] are different during programming or at any instance in time, AHB bus error (while programming) is generated and fault/interrupt is triggered to the system fault reporting infrastructure\nSW must write both RECLAIMED_SIZE_0/RECLAIMED_SIZE_1 at the same transaction"]
        #[inline(always)]
        pub fn reclaimed_size_1(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            ReclaimedMainNvmSize_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                ReclaimedMainNvmSize_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for ReclaimedMainNvmSize {
        #[inline(always)]
        fn default() -> ReclaimedMainNvmSize {
            <crate::RegValueT<ReclaimedMainNvmSize_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TbGatingCtl_SPEC;
    impl crate::sealed::RegSpec for TbGatingCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Turn-off Tagbit post-read gating control check"]
    pub type TbGatingCtl = crate::RegValueT<TbGatingCtl_SPEC>;

    impl TbGatingCtl {
        #[doc = "4\'b0000: Gating control on \n4\'b1111: Gating control off (in test mode)\nThe MXS22RRMC logic allows only 4\'b0000 and 4\'b1111. Any other bit encoding during programming or at any instance in time, AHB bus error (while programming) is generated and fault/interrupt is triggered to the system fault reporting infrastructure\nWrite 4\'b1111 (once only) to clear to 4\'b0000, write 4\'b0000 is ignored (no error response/no fault)"]
        #[inline(always)]
        pub fn tb_gating_off(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, TbGatingCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,TbGatingCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TbGatingCtl {
        #[inline(always)]
        fn default() -> TbGatingCtl {
            <crate::RegValueT<TbGatingCtl_SPEC> as RegisterValue<_>>::new(4026531840)
        }
    }
}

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
    pub const fn cfg(&self) -> &'static crate::common::Reg<mpc::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Control register with lock bit and auto-increment only (Separate CTRL for each PC depends on access_pc)"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<mpc::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<mpc::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "Max value of block-based index register"]
    #[inline(always)]
    pub const fn blk_max(&self) -> &'static crate::common::Reg<mpc::BlkMax_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<mpc::BlkMax_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "Block size & initialization in progress"]
    #[inline(always)]
    pub const fn blk_cfg(&self) -> &'static crate::common::Reg<mpc::BlkCfg_SPEC, crate::common::R> {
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
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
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
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Security lockdown for this protection context. Software can set this bit but not clear it once set.  When set, write operations to BLK_LUT are not possible  from this protection context. Setting LOCK also blocks writes to CTRL itself (for that PC copy). All writes are ignored."]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW> {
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
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,BlkCfg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to BLK_LUT is blocked (BLK_IDX increment is also ignored). The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
        #[inline(always)]
        pub fn init_in_progress(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkCfg_SPEC, crate::common::R> {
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 1 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 2 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 3 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 4 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 5 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 6 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 7 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 8 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns8(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 9 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns9(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 10 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns10(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 11 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns11(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 12 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns12(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 13 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns13(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 14 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns14(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 15 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns15(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 16 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns16(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 17 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns17(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 18 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns18(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 19 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns19(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 20 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns20(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 21 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns21(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<21,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 22 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns22(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<22,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 23 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns23(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<23,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 24 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns24(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 25 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns25(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 26 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns26(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 27 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns27(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 28 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns28(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 29 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns29(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<29,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 30 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns30(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, BlkLut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,BlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NS bit for block 31 based on BLK_IDX"]
        #[inline(always)]
        pub fn attr_ns31(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, BlkLut_SPEC, crate::common::RW> {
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
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RotCtrl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RotCtrl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Security lockdown for the root-of-trust configuration registers. Software can set this bit but not clear it once set.  When set, write operations to ROT_BLK_LUT are not possible. Write is ignored."]
        #[inline(always)]
        pub fn lock(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, RotCtrl_SPEC, crate::common::RW> {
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
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RotBlkCfg_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,RotBlkCfg_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "During initialization INIT_IN_PROGRESS is \'1\' and MMIO register accesses to ROT_BLK_LUT is RAZWI. The block attributes are retained in DeepSleep (and obviously Active) power mode. Initialization is only required from a power mode in which the block attributes are not retained. E.g., initialization is required for a cold boot (after a Power-on-Reset).\nHW initializes the block attributes: the NS attributes are set to \'0\' (secure), the R attributes are set to \'1\' (read access allowed) and the W attributes are set to \'1\' (write access allowed). During initialization, the MPC supports memory accesses (memory accesses are NOT blocked) with the initialization block attribute values as mentioned above. This e.g. allows MPC initialization to proceed in parallel with boot program memory accesses (as opposed to serializing the two), improving device boot time."]
        #[inline(always)]
        pub fn init_in_progress(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, RotBlkCfg_SPEC, crate::common::R> {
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
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, RotBlkPc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,RotBlkPc_SPEC,crate::common::RW>::from_register(self,0)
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
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 1 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr1(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 2 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr2(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 3 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr3(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 4 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr4(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 5 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr5(
            self,
        ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 6 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr6(
            self,
        ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "W/R/NS bits for block 7 indicated by ROT_BLK_IDX for ROT_BLK_PC PC"]
        #[inline(always)]
        pub fn attr7(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, RotBlkLut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,RotBlkLut_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RotBlkLut {
        #[inline(always)]
        fn default() -> RotBlkLut {
            <crate::RegValueT<RotBlkLut_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "RRAM macro SFR registers"]
#[non_exhaustive]
pub struct _RramSfr;

#[doc = "RRAM macro SFR registers"]
pub type RramSfr = &'static _RramSfr;

unsafe impl ::core::marker::Sync for _RramSfr {}
impl _RramSfr {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "status register"]
    #[inline(always)]
    pub const fn nvm_status(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "programming control register"]
    #[inline(always)]
    pub const fn nvm_prog(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmProg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmProg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "address register"]
    #[inline(always)]
    pub const fn nvm_addr(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "configuration register"]
    #[inline(always)]
    pub const fn nvm_conf1(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmConf1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmConf1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "hardening configuration register"]
    #[inline(always)]
    pub const fn nvm_harden1(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmHarden1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmHarden1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "hardening address register"]
    #[inline(always)]
    pub const fn nvm_hardaddr(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmHardaddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmHardaddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "bus response register"]
    #[inline(always)]
    pub const fn nvm_hresp(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmHresp_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmHresp_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "ECC failure logging register"]
    #[inline(always)]
    pub const fn nvm_ecclog(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmEcclog_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmEcclog_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "ECC failure logging interrupt register"]
    #[inline(always)]
    pub const fn nvm_ecclogir(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmEcclogir_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmEcclogir_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "voltage mode register"]
    #[inline(always)]
    pub const fn nvm_vmode(
        &self,
    ) -> &'static crate::common::Reg<rram_sfr::NvmVmode_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<rram_sfr::NvmVmode_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }
}

unsafe impl AsPtr for _RramSfr {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod rram_sfr {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmStatus_SPEC;
    impl crate::sealed::RegSpec for NvmStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "status register"]
    pub type NvmStatus = crate::RegValueT<NvmStatus_SPEC>;

    impl NvmStatus {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn busy(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn sleep(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn verr(
            self,
        ) -> crate::common::RegisterField<2, 0x7, 1, 0, u8, u8, NvmStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<2,0x7,1,0,u8,u8,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn wrperr(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn rwwerr(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc1read(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<7,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc2read(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc3read(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc4read(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn eccaread(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<11,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Filling state for the write-buffer data words. E.g. WBFILL = 0000 (Write-Buffer invalid), WBFILL = 0011 (Write-Buffer intermediate), WBFILL = 1111 (Write-Buffer valid)\n\nThe bits of WBFILL are set by the hardware, when write, verify-only, or forming data is written into the write-buffer.\nWBFILL is reset after each direct write, online-repair, or hardening operation."]
        #[inline(always)]
        pub fn wbfill(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, NvmStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc1mrd(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc2mrd(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc3mrd(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ecc4mrd(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<19,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn eccamrd(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<20,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn confstate(
            self,
        ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, NvmStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x7,1,0,u8,u8,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn olrflag(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<27,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn hardflag(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<28,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn rerea(
            self,
        ) -> crate::common::RegisterField<29, 0x3, 1, 0, u8, u8, NvmStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<29,0x3,1,0,u8,u8,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn wsusp(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, NvmStatus_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,NvmStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmStatus {
        #[inline(always)]
        fn default() -> NvmStatus {
            <crate::RegValueT<NvmStatus_SPEC> as RegisterValue<_>>::new(2)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmProg_SPEC;
    impl crate::sealed::RegSpec for NvmProg_SPEC {
        type DataType = u32;
    }

    #[doc = "programming control register"]
    pub type NvmProg = crate::RegValueT<NvmProg_SPEC>;

    impl NvmProg {
        #[doc = "Selects indirect write, verify-only, hardening or forming operations:\n0000: Idle state, no action triggered. Writing \'0000\' exits current mode.\n0001: Select indirect write operation, using algorithm selected by SELAL, NVM_SELALGO1/2.SEL*ALGO1/2/3, and NVM_SETUP1.FSMSEQ.\n0010: Select verify-only: Written data is compared to array content.\n0100: Select hardening: Existing data is verified and hardened/corrected if \nnecessary.\n1000: Select forming operation, using algorithm selected by NVM_SELALGO2.SELFALGO.\n1110: Select looped write operation, using algorithm selected by SLSTRAL, NVM_SELALGO1/2.SEL*ALGO1/2/3, and NVM_SETUP1.FSMSEQ; \ncannot be set, if NVM_ACC.ACC2_EN = \'0\'.\nNote: Only to be used in production test flow.\n0111: Select looped forming operation, using algorithm selected by NVM_SELALGO2.SELFALGO; \ncannot be set, if NVM_ACC.ACC2_EN = \'0\'.\nNote: Only to be used in production test flow.\n1011: Select operation \'retrieve configuration settings\' from configuration space in extra area;\ncannot be set, if NVM_ACC.ACC3_EN = \'0\'.\nOthers: Interpreted and stored in SFR as \'0000\'\nThe operation selected by ACTION is performed, when STARTOP = \'11\' is written while ACTION stays constant. NVM_ADDR \ndefines the address for the operation.\nVerification results can be read at NVM_STATUS.VERR.\nACTION can only be changed to a value other than \'0000\', if the current value of ACTION is \'0000\'. Otherwise ACTION = \'0000\' is stored. Once \nACTION is set to a value other than \'0000\', ACTION can only be written again with its current value; any other value leads to a reset of ACTION to \'0000\'"]
        #[inline(always)]
        pub fn action(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, NvmProg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Select parameter for operation \'retrieve configuration settings\' from configuration space in extra area.\n0: Retrieve SYSCONF information and configuration settings, but do not retrieve write algorithm information.\n1: Retrieve SYSCONF information, configuration settings, and write algorithm information.\nNote: SELRCS only applies to the sequence explicitly started with ACTION = \'1011\', but not to the implicitly started sequences during wake-up and write sequences"]
        #[inline(always)]
        pub fn selrcs(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Can only be set by software, is reset automatically by hardware after one clock cycle.\n0: No reset of NVM ready trap on nvm_trap_req_o.\n1: Reset of NVM ready trap on nvm_trap_req_o."]
        #[inline(always)]
        pub fn rsttrap(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Can only be set by software, is reset automatically by hardware after one clock cycle.\n0: No reset of ECC logging interrupt on nvm_ir_ecclog_req_o.\n1: Reset of ECC logging interrupt on nvm_ir_ecclog_req_o."]
        #[inline(always)]
        pub fn rstir(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Can only be set by software, is reset automatically by hardware after one clock cycle.\n0: No invalidation of read-buffer content.\n1: Invalidation of read-buffer content."]
        #[inline(always)]
        pub fn rbinval(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Can only be set by software, is reset automatically by hardware after one clock cycle.\n0: No reset of NVM_STATUS.VERR, NVM_STATUS.HARDFLAG, and NVM_STATUS.OLRFLAG.\n1: Reset of NVM_STATUS.VERR, NVM_STATUS.HARDFLAG, and NVM_STATUS.OLRFLAG."]
        #[inline(always)]
        pub fn rstverr(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Can only be set by software, is reset automatically by hardware after one clock cycle.\n0: No reset of NVM_STATUS.ECC*READ, NVM_STATUS.REREA, NVM_STATUS.RWWERR, and NVM_STATUS.WRPERR.\n1: Reset of NVM_STATUS.ECC*READ, NVM_STATUS.REREA, NVM_STATUS.RWWERR, and NVM_STATUS.WRPERR."]
        #[inline(always)]
        pub fn rstecc(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<13,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Can only be set by software, is reset automatically by hardware after one clock cycle.\n00: No start of operation defined by ACTION.\n11: Start operation defined by ACTION, if these are not changed with the same write operation that sets STARTOP.\nOthers: Interpreted and stored in SFR as \'00\'."]
        #[inline(always)]
        pub fn startop(
            self,
        ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, NvmProg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3,1,0,u8,u8,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "000: disable online-repair (OLR).\n001: enable online-repair for >= single-bit write or forming fail in block.\n010: enable online-repair for >= double-bit write or forming fail in block.\n011: enable online-repair for>= triple-bit write or forming fail in block.\n1xx: enable online-repair for > triple-bit write or forming fail in block."]
        #[inline(always)]
        pub fn olren(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, NvmProg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Select type of write algorithm:\n00: Employ first (typically standard, 8 bit parallel) algorithm defined by NVM_SELALGO1.SEL*ALGO1.\n01: Employ second (typically strong, 8 bit parallel) algorithm defined by NVM_SELALGO1.SEL*ALGO2.\n1x: Employ third (typically standard, 1 bit parallel) algorithm defined by NVM_SELALGO2.SEL*ALGO3."]
        #[inline(always)]
        pub fn selal(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, NvmProg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Read from write-buffer:\n0: disabled.\n1: enabled for memory bus reads with ACTION = \\[\'0001\', \'0010\', \'1000\', \'1110\', \'0111\'\\] and read address matching content of NVMADDR.\nRDWB is automatically reset, when the content of the write-buffer is invalidated or when ACTION is changed."]
        #[inline(always)]
        pub fn rdwb(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, NvmProg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "actual junction temperature:\n0000: invalid/unknown junction temperature value.\nothers: junction temperature value to be used for voltage compensation in programming algorithms.\nExample for coding:\n0001: Tj <= 50C\n0010: 50C < Tj <= 85C \n0100: 85C < Tj <= 100C\n1000: 100C < Tj <= 110C\n1010: 110C < Tj <=120C\n1100: Tj > 120C\nNote: The coding has to use increasing values of TEMP for increasing temperatures and it has to match to the coding employed in NVM_COMPEN.TMIN*."]
        #[inline(always)]
        pub fn temp(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, NvmProg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,NvmProg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmProg {
        #[inline(always)]
        fn default() -> NvmProg {
            <crate::RegValueT<NvmProg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmAddr_SPEC;
    impl crate::sealed::RegSpec for NvmAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "address register"]
    pub type NvmAddr = crate::RegValueT<NvmAddr_SPEC>;

    impl NvmAddr {
        #[doc = "block address for operations started with NVM_PROG."]
        #[inline(always)]
        pub fn addrb(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, NvmAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,NvmAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "wordline address for operations started with NVM_PROG."]
        #[inline(always)]
        pub fn addrwl(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, NvmAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,NvmAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "sector address for operations started with NVM_PROG."]
        #[inline(always)]
        pub fn addrs(
            self,
        ) -> crate::common::RegisterField<8, 0x3ff, 1, 0, u16, u16, NvmAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3ff,1,0,u16,u16,NvmAddr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmAddr {
        #[inline(always)]
        fn default() -> NvmAddr {
            <crate::RegValueT<NvmAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmConf1_SPEC;
    impl crate::sealed::RegSpec for NvmConf1_SPEC {
        type DataType = u32;
    }

    #[doc = "configuration register"]
    pub type NvmConf1 = crate::RegValueT<NvmConf1_SPEC>;

    impl NvmConf1 {
        #[doc = "defines single hardread level for verify-only operation started for NVM_PROG.ACTION = \'0010\':\n00: normal read.\n01: hardread reset.\n1x: hardread set."]
        #[inline(always)]
        pub fn hrlev(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, NvmConf1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,NvmConf1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "for direct write operations, defines the threshold for a verify error indication:\n000: verify is pass only, if no fail bit.\n001: verify is pass only, if at most a single-bit fail.\n010: verify is pass only, if at most a double-bit fail.\n011: verify is pass only, if at most a triple-bit fail.\n1xx: verify is always pass, independent of any fail bits."]
        #[inline(always)]
        pub fn dwverr(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, NvmConf1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,NvmConf1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: no NVM ready traps are generated on nvm_trap_req_o.\n1: NVM ready traps are generated when long lasting NVM actions (indirect write, hardening, forming, and wake-up) are finished\nNote: Direct write operations and verify-only operations never generate a ready trap."]
        #[inline(always)]
        pub fn trap_on(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, NvmConf1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<14,1,0,NvmConf1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: NVM is switched to or stays in NVM sleep mode.\n1: NVM is switched to or stays in normal mode."]
        #[inline(always)]
        pub fn nvm_on(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, NvmConf1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,NvmConf1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "number of write protected sectors, starting with sector 0.\nSECPROT cannot be changed, if WPLCK = \'1\'."]
        #[inline(always)]
        pub fn secprot(
            self,
        ) -> crate::common::RegisterField<16, 0x3ff, 1, 0, u16, u16, NvmConf1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0x3ff,
                1,
                0,
                u16,
                u16,
                NvmConf1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Locking of protection settings in SECPROT:\n0: SECPROT can be changed.\n1: SECPROT cannot be changed.\nWPLCK cannot be written by software, if it is \'1\'."]
        #[inline(always)]
        pub fn wplck(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, NvmConf1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,NvmConf1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmConf1 {
        #[inline(always)]
        fn default() -> NvmConf1 {
            <crate::RegValueT<NvmConf1_SPEC> as RegisterValue<_>>::new(32800)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmHarden1_SPEC;
    impl crate::sealed::RegSpec for NvmHarden1_SPEC {
        type DataType = u32;
    }

    #[doc = "hardening configuration register"]
    pub type NvmHarden1 = crate::RegValueT<NvmHarden1_SPEC>;

    impl NvmHarden1 {
        #[doc = "BLOCKS+1 defines number of blocks in address range selected for hardening:\nstart of hardening address range = NVM_ADDR\nend of hardening address range = NVM_ADDR + BLOCKS\nonly valid for ALLMEM = \'0\'"]
        #[inline(always)]
        pub fn blocks(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1ff,
            1,
            0,
            u16,
            u16,
            NvmHarden1_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1ff,
                1,
                0,
                u16,
                u16,
                NvmHarden1_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "selected address range for hardening operation: \n0: defined by NVM_ADDR and BLOCKS.\n1: complete memory."]
        #[inline(always)]
        pub fn allmem(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, NvmHarden1_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<15,1,0,NvmHarden1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmHarden1 {
        #[inline(always)]
        fn default() -> NvmHarden1 {
            <crate::RegValueT<NvmHarden1_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmHardaddr_SPEC;
    impl crate::sealed::RegSpec for NvmHardaddr_SPEC {
        type DataType = u32;
    }

    #[doc = "hardening address register"]
    pub type NvmHardaddr = crate::RegValueT<NvmHardaddr_SPEC>;

    impl NvmHardaddr {
        #[doc = "block address for automatic hardening"]
        #[inline(always)]
        pub fn addrb(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, NvmHardaddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,NvmHardaddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "wordline address for automatic hardening"]
        #[inline(always)]
        pub fn addrwl(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, NvmHardaddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,NvmHardaddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "sector address for automatic hardening"]
        #[inline(always)]
        pub fn addrs(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3ff,
            1,
            0,
            u16,
            u16,
            NvmHardaddr_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3ff,
                1,
                0,
                u16,
                u16,
                NvmHardaddr_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for NvmHardaddr {
        #[inline(always)]
        fn default() -> NvmHardaddr {
            <crate::RegValueT<NvmHardaddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmHresp_SPEC;
    impl crate::sealed::RegSpec for NvmHresp_SPEC {
        type DataType = u32;
    }

    #[doc = "bus response register"]
    pub type NvmHresp = crate::RegValueT<NvmHresp_SPEC>;

    impl NvmHresp {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn hresp(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, NvmHresp_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,NvmHresp_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "reset of NVM_HRESP: \n0: no reset of HRESP triggered trigger \n1: reset of HRESP \nRSTHRESP is reset automatically by hardware after one clock cycle"]
        #[inline(always)]
        pub fn rsthresp(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, NvmHresp_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,NvmHresp_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmHresp {
        #[inline(always)]
        fn default() -> NvmHresp {
            <crate::RegValueT<NvmHresp_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmEcclog_SPEC;
    impl crate::sealed::RegSpec for NvmEcclog_SPEC {
        type DataType = u32;
    }

    #[doc = "ECC failure logging register"]
    pub type NvmEcclog = crate::RegValueT<NvmEcclog_SPEC>;

    impl NvmEcclog {
        #[doc = "Number of ECC single-bit failures detected and corrected during the last memory read operations (or the initial reading of existing data for a write operation).\nECC1CNT is only updated, if NVM_TEST1.ECCOFFRD = \'0x\' and if even the last re-read operation (configured in NVM_SETUP1.REREAD) yields an ECC single-bit failure.\nFor NVM_TEST1.ECCOFFRD = \'1x\', ECC1CNT stays unchanged."]
        #[inline(always)]
        pub fn ecc1cnt(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, NvmEcclog_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                NvmEcclog_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Number of ECC double-bit failures detected and corrected during the last memory read operations (or the initial reading of existing data for a write operation).\nECC2CNT is only updated, if NVM_TEST1.ECCOFFRD = \'0x\' and if even the last re-read operation (configured in NVM_SETUP1.REREAD) yields an ECC double-bit failure.\nFor NVM_TEST1.ECCOFFRD = \'1x\', ECC2CNT stays unchanged."]
        #[inline(always)]
        pub fn ecc2cnt(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, NvmEcclog_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,NvmEcclog_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of ECC triple-bit failures detected and corrected during the last memory read operations (or the initial reading of existing data for a write operation).\nECC3CNT is only updated, if NVM_TEST1.ECCOFFRD = \'0x\' and if even the last re-read operation (configured in NVM_SETUP1.REREAD) yields an ECC triple-bit failure.\nFor NVM_TEST1.ECCOFFRD = \'1x\', ECC3CNT stays unchanged."]
        #[inline(always)]
        pub fn ecc3cnt(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, NvmEcclog_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,NvmEcclog_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of ECC-uncorrectable multi-bit failures detected during the last memory read operations (or the initial reading of existing data for a write operation).\nECC4CNT is only updated, if NVM_TEST1.ECCOFFRD = \'0x\' and if even the last re-read operation (configured in NVM_SETUP1.REREAD) still yields an ECC-uncorrectable multi-bit failure.\nFor NVM_TEST1.ECCOFFRD = \'1x\', ECC4CNT stays unchanged."]
        #[inline(always)]
        pub fn ecc4cnt(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, NvmEcclog_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,NvmEcclog_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmEcclog {
        #[inline(always)]
        fn default() -> NvmEcclog {
            <crate::RegValueT<NvmEcclog_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmEcclogir_SPEC;
    impl crate::sealed::RegSpec for NvmEcclogir_SPEC {
        type DataType = u32;
    }

    #[doc = "ECC failure logging interrupt register"]
    pub type NvmEcclogir = crate::RegValueT<NvmEcclogir_SPEC>;

    impl NvmEcclogir {
        #[doc = "Interrupt threshold for number of ECC single-bit failures indicated in NVM_ECCLOG.ECC1CNT:\nIf NVM_ECCLOG.ECC1CNT becomes larger than ECC1CNTIR, an ECC logging interrupt is triggered."]
        #[inline(always)]
        pub fn ecc1cntir(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            NvmEcclogir_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                NvmEcclogir_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Interrupt threshold for number of ECC double-bit failures indicated in NVM_ECCLOG.ECC2CNT:\nIf NVM_ECCLOG.ECC2CNT becomes larger than ECC2CNTIR, an ECC logging interrupt is triggered."]
        #[inline(always)]
        pub fn ecc2cntir(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, NvmEcclogir_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                NvmEcclogir_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Interrupt threshold for number of ECC triple-bit failures indicated in NVM_ECCLOG.ECC3CNT:\nIf NVM_ECCLOG.ECC3CNT becomes larger than ECC3CNTIR, an ECC logging interrupt is triggered"]
        #[inline(always)]
        pub fn ecc3cntir(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, NvmEcclogir_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,NvmEcclogir_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Interrupt threshold for number of ECC-uncorrectable multi-bit failures indicated in NVM_ECCLOG.ECC4CNT:\nIf NVM_ECCLOG.ECC4CNT becomes larger than ECC4CNTIR, an ECC logging interrupt is triggered."]
        #[inline(always)]
        pub fn ecc4cntir(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, NvmEcclogir_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,NvmEcclogir_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmEcclogir {
        #[inline(always)]
        fn default() -> NvmEcclogir {
            <crate::RegValueT<NvmEcclogir_SPEC> as RegisterValue<_>>::new(4294967295)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NvmVmode_SPEC;
    impl crate::sealed::RegSpec for NvmVmode_SPEC {
        type DataType = u32;
    }

    #[doc = "voltage mode register"]
    pub type NvmVmode = crate::RegValueT<NvmVmode_SPEC>;

    impl NvmVmode {
        #[doc = "voltage/frequency mode for operations:\n00: undefined / unknown\n01: ULP mode\n10: MF mode\n11: LP mode"]
        #[inline(always)]
        pub fn vmode(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, NvmVmode_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,NvmVmode_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for NvmVmode {
        #[inline(always)]
        fn default() -> NvmVmode {
            <crate::RegValueT<NvmVmode_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
