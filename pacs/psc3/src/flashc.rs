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
#[doc = r"FLASHC"]
unsafe impl ::core::marker::Send for super::Flashc {}
unsafe impl ::core::marker::Sync for super::Flashc {}
impl super::Flashc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Flash control"]
    #[inline(always)]
    pub const fn flash_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::FlashCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FlashCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "# of sector of a FM"]
    #[inline(always)]
    pub const fn flash_sector_m(
        &self,
    ) -> &'static crate::common::Reg<self::FlashSectorM_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FlashSectorM_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "Size of MAIN in 8KB block for each pair of sectors"]
    #[inline(always)]
    pub const fn flash_main_n(
        &self,
    ) -> &'static crate::common::Reg<self::FlashMainN_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FlashMainN_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "Size of WORK in 8KB block for each pair of sectors"]
    #[inline(always)]
    pub const fn flash_work_z(
        &self,
    ) -> &'static crate::common::Reg<self::FlashWorkZ_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FlashWorkZ_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "Size of SLFASH in 8KB block in Sector 1"]
    #[inline(always)]
    pub const fn flash_sflash_y(
        &self,
    ) -> &'static crate::common::Reg<self::FlashSflashY_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FlashSflashY_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "Size of refresh rows for each sector"]
    #[inline(always)]
    pub const fn flash_refresh_row(
        &self,
    ) -> &'static crate::common::Reg<self::FlashRefreshRow_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FlashRefreshRow_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(276usize),
            )
        }
    }

    #[doc = "Command"]
    #[inline(always)]
    pub const fn flash_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::FlashCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FlashCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Flash Controller Lock Register"]
    #[inline(always)]
    pub const fn flash_lock(
        &self,
    ) -> &'static crate::common::Reg<self::FlashLock_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FlashLock_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(516usize),
            )
        }
    }

    #[doc = "Flash power control"]
    #[inline(always)]
    pub const fn flash_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::FlashPwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FlashPwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "Shadow bit of FLASH_CTL.ENFORCE_PC_LOCK"]
    #[inline(always)]
    pub const fn enforce_pc_lock_shadow(
        &self,
    ) -> &'static crate::common::Reg<self::EnforcePcLockShadow_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::EnforcePcLockShadow_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(524usize),
            )
        }
    }

    #[doc = "ECC injection enable on read"]
    #[inline(always)]
    pub const fn ecc_inj_en(
        &self,
    ) -> &'static crate::common::Reg<self::EccInjEn_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccInjEn_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2048usize),
            )
        }
    }

    #[doc = "ECC injection control"]
    #[inline(always)]
    pub const fn ecc_inj_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::EccInjCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccInjCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2052usize),
            )
        }
    }

    #[doc = "Interrupt threshold for number of ECC correctable error"]
    #[inline(always)]
    pub const fn ecc_logir(
        &self,
    ) -> &'static crate::common::Reg<self::EccLogir_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccLogir_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2056usize),
            )
        }
    }

    #[doc = "MPC Memory Protection Controller registers"]
    #[inline(always)]
    pub const fn mpc(self) -> crate::flashc::Mpc {
        unsafe { crate::flashc::_Mpc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(4096usize)) }
    }

    #[doc = "Flash Macro Registers are maintained by SONOS FM team. Please read 002-26677 BROS for details."]
    #[inline(always)]
    pub const fn fm_ctl(self) -> crate::flashc::FmCtl {
        unsafe { crate::flashc::_FmCtl::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(8192usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashCtl_SPEC;
impl crate::sealed::RegSpec for FlashCtl_SPEC {
    type DataType = u32;
}

#[doc = "Flash control"]
pub type FlashCtl = crate::RegValueT<FlashCtl_SPEC>;

impl FlashCtl {
    #[doc = "FLASH macro main interface (R-bus) wait states:\n\'0\': 0 wait states.\n...\n\'15\': 15 wait states"]
    #[inline(always)]
    pub fn rbus_ws(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies mapping of FLASH macro main subregion.\n00: MAIN (Mapping A), WORK (Mapping A).\n01: MAIN (Mapping B), WORK (Mapping A).\n10: MAIN (Mapping A), WORK (Mapping B).\n11: MAIN (Mapping B), WORK (Mapping B).\n\nThis field is only used when MAIN_BANK_MODE is \'1\' (dual bank mode)."]
    #[inline(always)]
    pub fn bank_mapping(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies bank mode of FLASH macro main array.\n0: Single bank mode.\n1: Dual bank mode."]
    #[inline(always)]
    pub fn bank_mode(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable ECC checking for FLASH main (R-bus) interface:\n0: Disabled. ECC checking/reporting on FLASH main interface is disabled. No correctable or non-correctable faults are reported.\n1: Enabled."]
    #[inline(always)]
    pub fn ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Please note that it is SW\'s responsibility that I$ of M33 must be disabled before setting RBUS_ERR_SILENT HIGH. Otherwise, the erroneous goes to I$ which is NOT desired.\nSpecifies bus transfer behavior for a non-recoverable error on the FLASH macro main interface (either a non-correctable ECC error, a FLASH macro main interface internal error, a FLASH macro main interface memory hole access):\n0: Bus transfer has a bus error.\n1: Bus transfer does NOT have a bus error; i.e. the error is \'silent\'\nIn either case, the erroneous FLASH macro data is returned to CPU since I$ is disabled.\n\nThis field is ONLY used by CPU bus transfers. Non-CPU bus transfers always have a bus transfer with a bus error and fault/interrupt, in case of a non-recoverable error.\n\nNote: All CPU bus masters have dedicated status registers (CM33 to register the occurrence of FLASH macro main interface (R-bus) internal errors.\n\nNote: fault reporting can be used to identify the error that occurred:\n- FLASH macro main interface internal error.\n- FLASH macro main interface non-recoverable ECC error.\n- FLASH macro main interface recoverable ECC error (over its threshold).\n- FLASH macro main interface memory hole error."]
    #[inline(always)]
    pub fn rbus_err_silent(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This bit can be set once and not cleared thereafter.  When set the PC inheritiance and locking mechanism described with the FLASH_LOCK register is enabled.  When cleared, access to the flash controller and flash macro is possible from any protection context with appropriate PPC permissions."]
    #[inline(always)]
    pub fn enforce_pc_lock(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This bit can be set once and not cleared thereafter.  When set it is no longer possible to perform sector erase or sector DFT operations.  The flash controller will block any write operations to the FM_CTL register pertaining to such operations."]
    #[inline(always)]
    pub fn block_sector_operations(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This bit can be set once and not cleared thereafter.  When set it is no longer possible to perform subsector erase or subsector DFT operations.  The flash controller will block any write operations to the FM_CTL register pertaining to such operations."]
    #[inline(always)]
    pub fn block_subsector_operations(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This bit can be set once and not cleared thereafter.  When set it is no longer possible to perform bulk erase or bulk DFT operations.  The flash controller will block any write operations to the FM_CTL register pertaining to such operations."]
    #[inline(always)]
    pub fn block_bulk_operations(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for FlashCtl {
    #[inline(always)]
    fn default() -> FlashCtl {
        <crate::RegValueT<FlashCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashSectorM_SPEC;
impl crate::sealed::RegSpec for FlashSectorM_SPEC {
    type DataType = u32;
}

#[doc = "# of sector of a FM"]
pub type FlashSectorM = crate::RegValueT<FlashSectorM_SPEC>;

impl FlashSectorM {
    #[doc = "# of sectors of a FM, must be an even number, same value as RTL parameter SECTOR_M."]
    #[inline(always)]
    pub fn sector_m(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FlashSectorM_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FlashSectorM_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FlashSectorM {
    #[inline(always)]
    fn default() -> FlashSectorM {
        <crate::RegValueT<FlashSectorM_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashMainN_SPEC;
impl crate::sealed::RegSpec for FlashMainN_SPEC {
    type DataType = u32;
}

#[doc = "Size of MAIN in 8KB block for each pair of sectors"]
pub type FlashMainN = crate::RegValueT<FlashMainN_SPEC>;

impl FlashMainN {
    #[doc = "Size of MAIN_NVM in 8KB blocks for each pair of sectors, same value as RTL parameter MAIN_N."]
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
        FlashMainN_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FlashMainN_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FlashMainN {
    #[inline(always)]
    fn default() -> FlashMainN {
        <crate::RegValueT<FlashMainN_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashWorkZ_SPEC;
impl crate::sealed::RegSpec for FlashWorkZ_SPEC {
    type DataType = u32;
}

#[doc = "Size of WORK in 8KB block for each pair of sectors"]
pub type FlashWorkZ = crate::RegValueT<FlashWorkZ_SPEC>;

impl FlashWorkZ {
    #[doc = "Size of WORK_NVM in 8KB blocks for each pair of sectors, same value as RTL parameter WORK_Z, the value WORK_Z can be zero."]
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
        FlashWorkZ_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FlashWorkZ_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FlashWorkZ {
    #[inline(always)]
    fn default() -> FlashWorkZ {
        <crate::RegValueT<FlashWorkZ_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashSflashY_SPEC;
impl crate::sealed::RegSpec for FlashSflashY_SPEC {
    type DataType = u32;
}

#[doc = "Size of SLFASH in 8KB block in Sector 1"]
pub type FlashSflashY = crate::RegValueT<FlashSflashY_SPEC>;

impl FlashSflashY {
    #[doc = "Size of SFLASH_NVM in 8KB blocks in Sector 1, same value as RTL parameter SFLASH_Y."]
    #[inline(always)]
    pub fn sflash_y(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, FlashSflashY_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,FlashSflashY_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "0: Not allowed\n1: SM only in Sector 1"]
    #[inline(always)]
    pub fn sflash_secnum(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FlashSflashY_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,FlashSflashY_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for FlashSflashY {
    #[inline(always)]
    fn default() -> FlashSflashY {
        <crate::RegValueT<FlashSflashY_SPEC> as RegisterValue<_>>::new(2147483648)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashRefreshRow_SPEC;
impl crate::sealed::RegSpec for FlashRefreshRow_SPEC {
    type DataType = u32;
}

#[doc = "Size of refresh rows for each sector"]
pub type FlashRefreshRow = crate::RegValueT<FlashRefreshRow_SPEC>;

impl FlashRefreshRow {
    #[doc = "Size of refresh rows for each sector, same value as RTL parameter REFRESH_ROW\nAll sectors of a FM must have the same refresh rows\nIt is 4 per sector for s40flash.3 FM."]
    #[inline(always)]
    pub fn refresh_row(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FlashRefreshRow_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FlashRefreshRow_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FlashRefreshRow {
    #[inline(always)]
    fn default() -> FlashRefreshRow {
        <crate::RegValueT<FlashRefreshRow_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashCmd_SPEC;
impl crate::sealed::RegSpec for FlashCmd_SPEC {
    type DataType = u32;
}

#[doc = "Command"]
pub type FlashCmd = crate::RegValueT<FlashCmd_SPEC>;

impl FlashCmd {
    #[doc = "Invalidation of ALL buffers. SW writes a \'1\' to clear the buffers. HW sets this field to \'0\' when the operation is completed. The operation takes a maximum of three clock cycles."]
    #[inline(always)]
    pub fn buff_inv(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FlashCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, FlashCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for FlashCmd {
    #[inline(always)]
    fn default() -> FlashCmd {
        <crate::RegValueT<FlashCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashLock_SPEC;
impl crate::sealed::RegSpec for FlashLock_SPEC {
    type DataType = u32;
}

#[doc = "Flash Controller Lock Register"]
pub type FlashLock = crate::RegValueT<FlashLock_SPEC>;

impl FlashLock {
    #[doc = "When FLASH_LOCK is acquired, even PPC allows, further MMIO access is possible only to this FLASH_LOCK.PC (& same HMASTER_ID) irrespective of corresponding PPC attributes. Other PCs or the same PC but different HMASTER_ID violation results in bus error & operation ignored. There is no further interrupt/fault triggered for this violation."]
    #[inline(always)]
    pub fn pc(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FlashLock_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,FlashLock_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Software writes this register bit to 1 to \'lock\' the flash controller to its own protection context (after setting the protection context by writing to a flash memory location).\nOnce set, any subsequent (AHB) writes result in bus error and operation ignored.\nSoftware (FLASH.PC) reads back this field to check whether the lock succeeded.  Software (FLASH_LOCK.PC) clears this field when it has completed a program/erase operation.\nTo avoid deadlock and for management purpose, HW entitles PC0 the omnipotent capability to read FLASH_LOCK.PC and to release FLASH_LOCK.LOCKED no matter which PC acquires it.\nAll PCs allowed by PPC can access FLASH_LOCK when its LOCKED bit is LOW (not locked)."]
    #[inline(always)]
    pub fn locked(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, FlashLock_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,FlashLock_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for FlashLock {
    #[inline(always)]
    fn default() -> FlashLock {
        <crate::RegValueT<FlashLock_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashPwrCtl_SPEC;
impl crate::sealed::RegSpec for FlashPwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "Flash power control"]
pub type FlashPwrCtl = crate::RegValueT<FlashPwrCtl_SPEC>;

impl FlashPwrCtl {
    #[doc = "Controls \'enable\' pin of the Flash memory."]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FlashPwrCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,FlashPwrCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Controls \'enable_hv\' pin of the Flash memory."]
    #[inline(always)]
    pub fn enable_hv(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, FlashPwrCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,FlashPwrCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for FlashPwrCtl {
    #[inline(always)]
    fn default() -> FlashPwrCtl {
        <crate::RegValueT<FlashPwrCtl_SPEC> as RegisterValue<_>>::new(3)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EnforcePcLockShadow_SPEC;
impl crate::sealed::RegSpec for EnforcePcLockShadow_SPEC {
    type DataType = u32;
}

#[doc = "Shadow bit of FLASH_CTL.ENFORCE_PC_LOCK"]
pub type EnforcePcLockShadow = crate::RegValueT<EnforcePcLockShadow_SPEC>;

impl EnforcePcLockShadow {
    #[doc = "Shadow register of FLASH_CTL.ENFORCE_PC_LOCK. Read only irrespective of PPC\'s configuration."]
    #[inline(always)]
    pub fn pc_lock_shadow(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, EnforcePcLockShadow_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,EnforcePcLockShadow_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for EnforcePcLockShadow {
    #[inline(always)]
    fn default() -> EnforcePcLockShadow {
        <crate::RegValueT<EnforcePcLockShadow_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccInjEn_SPEC;
impl crate::sealed::RegSpec for EccInjEn_SPEC {
    type DataType = u32;
}

#[doc = "ECC injection enable on read"]
pub type EccInjEn = crate::RegValueT<EccInjEn_SPEC>;

impl EccInjEn {
    #[doc = "Enable ECC error injection for FLASH R-bus interface (while FLASH_CTL.ECC_EN enabled) .\n1\'b0: ECC_INJ_EN is disabled.\n1\'b1: ECC_INJ_EN is enabled.\nOnly the PC specified by ECC_INJ_PC can access (read/write)  ECC_INJ_ENABLE and ECC_ERROR when ECC_INJ_ENABLE is high excpet PC0 which can access it at any time to break the potential deadlock of ECC_INJ_EN."]
    #[inline(always)]
    pub fn ecc_inj_enable(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, EccInjEn_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, EccInjEn_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "1\'b0: If the injected ECC does not trigger any non-recoverable error (ECC errors <= 1).\n1\'b1: If the injected ECC triggers non-recoverable error (ECC errors >= 2). The AHB read transaction results in bus error. There is no additional fault/interrupt trigged."]
    #[inline(always)]
    pub fn ecc_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, EccInjEn_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, EccInjEn_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "The PC is inherited from the master who enabled ECC_INJ_ENABLE (while ECC_INJ_ENABLE is low)"]
    #[inline(always)]
    pub fn ecc_inj_pc(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, EccInjEn_SPEC, crate::common::R> {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,EccInjEn_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for EccInjEn {
    #[inline(always)]
    fn default() -> EccInjEn {
        <crate::RegValueT<EccInjEn_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccInjCtl_SPEC;
impl crate::sealed::RegSpec for EccInjCtl_SPEC {
    type DataType = u32;
}

#[doc = "ECC injection control"]
pub type EccInjCtl = crate::RegValueT<EccInjCtl_SPEC>;

impl EccInjCtl {
    #[doc = "Specifies the word address where an error will be injected.\nThe word address WORD_ADDR\\[22:0\\] is FM column address (module-internal offset), including cxa, bax, axa, sector, row/page definitions. On a FLASH R-bus read and when ECC_INJ_EN bit is \'1\', and when ECC_INJ_EN.ECC_INJ_PC value matches, the parity (PARITY\\[8:0\\]) replaces the FM parity.\nWhen ECC_INJ_ENABLE is 1\'b1, only PC specified by ECC_INJ_EN.ECC_INJ_PC can access (read/write) WORD_ADDR  and PARITY."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<0, 0x7fffff, 1, 0, u32, u32, EccInjCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7fffff,1,0,u32,u32,EccInjCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECC parity to use for ECC error injection at address WORD_ADDR.\nThe 9-bit ECC PARITY\\[8:0\\] is for a 128bit long word."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<23, 0x1ff, 1, 0, u16, u16, EccInjCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<23,0x1ff,1,0,u16,u16,EccInjCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccInjCtl {
    #[inline(always)]
    fn default() -> EccInjCtl {
        <crate::RegValueT<EccInjCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccLogir_SPEC;
impl crate::sealed::RegSpec for EccLogir_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt threshold for number of ECC correctable error"]
pub type EccLogir = crate::RegValueT<EccLogir_SPEC>;

impl EccLogir {
    #[doc = "Interrupt/fault threshold for number of ECC single-bit failures indicated in\nbit\\[31:16\\]."]
    #[inline(always)]
    pub fn eccthreshold(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, EccLogir_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,EccLogir_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of ECC single-bit failures detected and corrected during the memory read operations\nSW writes to register ECC_LOGIR.ECC1CNT are ignored if SW writes any number other than the real RTL counter. But write value of 16\'b0 is allowed to clear ECC_LOGIR.ECC1CNT (when the number of ECC single-bit failures detected and corrected reaches threshold value)."]
    #[inline(always)]
    pub fn ecc1cnt(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, EccLogir_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,EccLogir_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccLogir {
    #[inline(always)]
    fn default() -> EccLogir {
        <crate::RegValueT<EccLogir_SPEC> as RegisterValue<_>>::new(255)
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

#[doc = "Flash Macro Registers are maintained by SONOS FM team. Please read 002-26677 BROS for details."]
#[non_exhaustive]
pub struct _FmCtl;

#[doc = "Flash Macro Registers are maintained by SONOS FM team. Please read 002-26677 BROS for details."]
pub type FmCtl = &'static _FmCtl;

unsafe impl ::core::marker::Sync for _FmCtl {}
impl _FmCtl {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Redundancy Control normal sectors 0,1"]
    #[inline(always)]
    pub const fn red_ctl01(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RedCtl01_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RedCtl01_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Redundancy Control normal sectors 2,3"]
    #[inline(always)]
    pub const fn red_ctl23(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RedCtl23_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RedCtl23_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Flash macro Page Latches data"]
    #[inline(always)]
    pub const fn fm_pl_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<fm_ctl::FmPlData_SPEC, crate::common::RW>,
        132,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }

    #[doc = "Flash macro control"]
    #[inline(always)]
    pub const fn flash_macro_ctl(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::FlashMacroCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::FlashMacroCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2576usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn status(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fm_ctl::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(2580usize),
            )
        }
    }

    #[doc = "Flash macro address"]
    #[inline(always)]
    pub const fn fm_addr(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::FmAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::FmAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2584usize),
            )
        }
    }

    #[doc = "Bookmark register - keeps the current FW HV seq"]
    #[inline(always)]
    pub const fn bookmark(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::Bookmark_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::Bookmark_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2588usize),
            )
        }
    }

    #[doc = "Regular flash geometry"]
    #[inline(always)]
    pub const fn geometry(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::Geometry_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fm_ctl::Geometry_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(2592usize),
            )
        }
    }

    #[doc = "Supervisory flash geometry"]
    #[inline(always)]
    pub const fn geometry_supervisory(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::GeometrySupervisory_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fm_ctl::GeometrySupervisory_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(2596usize),
            )
        }
    }

    #[doc = "Analog control 0"]
    #[inline(always)]
    pub const fn ana_ctl0(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::AnaCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::AnaCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2600usize),
            )
        }
    }

    #[doc = "Analog control 1"]
    #[inline(always)]
    pub const fn ana_ctl1(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::AnaCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::AnaCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2604usize),
            )
        }
    }

    #[doc = "Flash macro write page latches all"]
    #[inline(always)]
    pub const fn fm_pl_wrdata_all(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::FmPlWrdataAll_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::FmPlWrdataAll_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2608usize),
            )
        }
    }

    #[doc = "Address bit to point to scratch area"]
    #[inline(always)]
    pub const fn fm_refresh_addr(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::FmRefreshAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::FmRefreshAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2612usize),
            )
        }
    }

    #[doc = "R-grant delay for erase"]
    #[inline(always)]
    pub const fn rgrant_delay_ers(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RgrantDelayErs_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RgrantDelayErs_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2616usize),
            )
        }
    }

    #[doc = "R-grant delay scale for erase"]
    #[inline(always)]
    pub const fn rgrant_scale_ers(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RgrantScaleErs_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RgrantScaleErs_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2620usize),
            )
        }
    }

    #[doc = "HV Pulse Delay for seq2 post & seq3"]
    #[inline(always)]
    pub const fn pw_seq23(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::PwSeq23_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::PwSeq23_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2624usize),
            )
        }
    }

    #[doc = "HV Pulse Delay for seq 1&2 pre"]
    #[inline(always)]
    pub const fn pw_seq12(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::PwSeq12_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::PwSeq12_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2628usize),
            )
        }
    }

    #[doc = "Wait State control"]
    #[inline(always)]
    pub const fn wait_ctl(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::WaitCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::WaitCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2632usize),
            )
        }
    }

    #[doc = "R-grant delay for program"]
    #[inline(always)]
    pub const fn rgrant_delay_prg(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RgrantDelayPrg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RgrantDelayPrg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2636usize),
            )
        }
    }

    #[doc = "Timer prescaler (clk_t to timer clock frequency divider)"]
    #[inline(always)]
    pub const fn timer_clk_ctl(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::TimerClkCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::TimerClkCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2640usize),
            )
        }
    }

    #[doc = "Timer control"]
    #[inline(always)]
    pub const fn timer_ctl(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::TimerCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::TimerCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2644usize),
            )
        }
    }

    #[doc = "MPCON clock"]
    #[inline(always)]
    pub const fn aclk_ctl(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::AclkCtl_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<fm_ctl::AclkCtl_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(2648usize),
            )
        }
    }

    #[doc = "Interrupt"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<fm_ctl::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2652usize),
            )
        }
    }

    #[doc = "Interrupt set"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2656usize),
            )
        }
    }

    #[doc = "Interrupt mask"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2660usize),
            )
        }
    }

    #[doc = "Interrupt masked"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<fm_ctl::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(2664usize),
            )
        }
    }

    #[doc = "Cal control - VCT, VBG, CDAC, IPREF"]
    #[inline(always)]
    pub const fn cal_ctl0(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2668usize),
            )
        }
    }

    #[doc = "Cal control - ICREF, IPREF"]
    #[inline(always)]
    pub const fn cal_ctl1(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2672usize),
            )
        }
    }

    #[doc = "Cal control - IDAC, IBS_CTL, LAT_DIS"]
    #[inline(always)]
    pub const fn cal_ctl2(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2676usize),
            )
        }
    }

    #[doc = "Cal control - OSC trims, FDIV, REG_ACT, TURBO, LP_ULP_SW"]
    #[inline(always)]
    pub const fn cal_ctl3(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2680usize),
            )
        }
    }

    #[doc = "Cal control - VLIM, IDAC, SDAC, ITIM ULP trims"]
    #[inline(always)]
    pub const fn cal_ctl4(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2684usize),
            )
        }
    }

    #[doc = "Cal control - VLIM, IDAC, SDAC, ITIM LP trims"]
    #[inline(always)]
    pub const fn cal_ctl5(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2688usize),
            )
        }
    }

    #[doc = "Cal control - SA CTL LP/ULP trims"]
    #[inline(always)]
    pub const fn cal_ctl6(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2692usize),
            )
        }
    }

    #[doc = "Cal control - ERSX8_CLK_SEL, FM_ACTIVE, TURBO_EXT"]
    #[inline(always)]
    pub const fn cal_ctl7(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(2696usize),
            )
        }
    }

    #[doc = "Flash macro Page Latches ECC"]
    #[inline(always)]
    pub const fn fm_pl_ecc(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<fm_ctl::FmPlEcc_SPEC, crate::common::RW>,
        33,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xb00usize))
        }
    }

    #[doc = "Flash macro memory sense amplifier data"]
    #[inline(always)]
    pub const fn fm_mem_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<fm_ctl::FmMemData_SPEC, crate::common::R>,
        132,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xc00usize))
        }
    }

    #[doc = "Flash macro memory sense amplifier ECC."]
    #[inline(always)]
    pub const fn fm_mem_ecc(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<fm_ctl::FmMemEcc_SPEC, crate::common::R>,
        33,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xf00usize))
        }
    }
}

unsafe impl AsPtr for _FmCtl {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod fm_ctl {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RedCtl01_SPEC;
    impl crate::sealed::RegSpec for RedCtl01_SPEC {
        type DataType = u32;
    }

    #[doc = "Redundancy Control normal sectors 0,1"]
    pub type RedCtl01 = crate::RegValueT<RedCtl01_SPEC>;

    impl RedCtl01 {
        #[doc = "Bad Row Pair Address for Sector 0"]
        #[inline(always)]
        pub fn red_addr_0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RedCtl01_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,RedCtl01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "\'1\': Redundancy Enable for Sector 0"]
        #[inline(always)]
        pub fn red_en_0(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RedCtl01_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RedCtl01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bad Row Pair Address for Sector 1"]
        #[inline(always)]
        pub fn red_addr_1(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RedCtl01_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,RedCtl01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "\'1\': Redundancy Enable for Sector 1"]
        #[inline(always)]
        pub fn red_en_1(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, RedCtl01_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,RedCtl01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "\'1\': Redundancy Enable for SM Rows in Sector 1; Uses RED_ADDR_1 bits for Bad Row Pair Address"]
        #[inline(always)]
        pub fn red_axa(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, RedCtl01_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,RedCtl01_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RedCtl01 {
        #[inline(always)]
        fn default() -> RedCtl01 {
            <crate::RegValueT<RedCtl01_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RedCtl23_SPEC;
    impl crate::sealed::RegSpec for RedCtl23_SPEC {
        type DataType = u32;
    }

    #[doc = "Redundancy Control normal sectors 2,3"]
    pub type RedCtl23 = crate::RegValueT<RedCtl23_SPEC>;

    impl RedCtl23 {
        #[doc = "Bad Row Pair Address for Sector 2"]
        #[inline(always)]
        pub fn red_addr_2(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RedCtl23_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,RedCtl23_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1\': Redundancy Enable for Sector 2"]
        #[inline(always)]
        pub fn red_en_2(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RedCtl23_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RedCtl23_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bad Row Pair Address for Sector 3"]
        #[inline(always)]
        pub fn red_addr_3(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RedCtl23_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,RedCtl23_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1\': Redundancy Enable for Sector 3"]
        #[inline(always)]
        pub fn red_en_3(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, RedCtl23_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,RedCtl23_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RedCtl23 {
        #[inline(always)]
        fn default() -> RedCtl23 {
            <crate::RegValueT<RedCtl23_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmPlData_SPEC;
    impl crate::sealed::RegSpec for FmPlData_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro Page Latches data"]
    pub type FmPlData = crate::RegValueT<FmPlData_SPEC>;

    impl FmPlData {
        #[doc = "Normal PL data read: four page latch Bytes\nWhen reading the page latches it requires FM_CTL.IF_SEL to be \'1\'\nNote: the high Voltage page latches are readable for test mode functionality."]
        #[inline(always)]
        pub fn data32(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FmPlData_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                FmPlData_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FmPlData {
        #[inline(always)]
        fn default() -> FmPlData {
            <crate::RegValueT<FmPlData_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FlashMacroCtl_SPEC;
    impl crate::sealed::RegSpec for FlashMacroCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro control"]
    pub type FlashMacroCtl = crate::RegValueT<FlashMacroCtl_SPEC>;

    impl FlashMacroCtl {
        #[doc = "Requires (IF_SEL|WR_EN)=1\nFlash macro mode selection"]
        #[inline(always)]
        pub fn fm_mode(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FlashMacroCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0xf,
                1,
                0,
                u8,
                u8,
                FlashMacroCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Requires (IF_SEL|WR_EN)=1\nFlash macro sequence selection"]
        #[inline(always)]
        pub fn fm_seq(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, FlashMacroCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                u8,
                u8,
                FlashMacroCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Direct memory cell access address."]
        #[inline(always)]
        pub fn daa_mux_sel(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            FlashMacroCtl_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                FlashMacroCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Interface selection. Specifies the interface that is used for flash memory read operations:\n0: R interface is used (default value). In this case, the flash memory address is provided as part of the R signal interface.\n1: C interface is used. In this case, the flash memory address is provided by FM_MEM_ADDR (the page address) and by the C interface access offset in the FM_MEM_DATA structure.\nNote: IF_SEL and WR_EN cannot be changed at the same time"]
        #[inline(always)]
        pub fn if_sel(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, FlashMacroCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<24,1,0,FlashMacroCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: normal mode\n1: Fm Write Enable\nNote: IF_SEL and WR_EN cannot be changed at the same time"]
        #[inline(always)]
        pub fn wr_en(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, FlashMacroCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<25,1,0,FlashMacroCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FlashMacroCtl {
        #[inline(always)]
        fn default() -> FlashMacroCtl {
            <crate::RegValueT<FlashMacroCtl_SPEC> as RegisterValue<_>>::new(0)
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
        #[doc = "This is the timer_en bit set by writing a \'1\' in the TIMER_CTL bit 31. It is reset by HW when the timer expires\n0: timer not running\n1: Timer is enabled and not expired yet"]
        #[inline(always)]
        pub fn timer_status(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Indicates the isolation status at HV trim and redundancy registers inputs\n0: Not isolated, writing permitted\n1: isolated writing disabled"]
        #[inline(always)]
        pub fn hv_regs_isolated(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Indicates a bulk,sector erase, program has been requested when axa=1\n0: no error\n1: illegal HV operation error"]
        #[inline(always)]
        pub fn illegal_hvop(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "After FM power up indicates the analog blocks currents are boosted to faster reach their functional state..\nUsed in the testchip boot only as an \'FM READY\' flag.\n0: turbo mode\n1: normal mode"]
        #[inline(always)]
        pub fn turbo_n(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "FM_CTL.WR_EN bit after being synchronized in clk_r domain"]
        #[inline(always)]
        pub fn wr_en_mon(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "FM_CTL.IF_SEL bit after being synchronized in clk_r domain"]
        #[inline(always)]
        pub fn if_sel_mon(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "The actual timer state sync-ed in clk_c domain:\n0: timer is not running:\n1: timer is running;"]
        #[inline(always)]
        pub fn timer_pe_sync(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0: R_GRANT_DELAY timer is not running\n1: R_GRANT_DELAY timer is running"]
        #[inline(always)]
        pub fn r_grant_delay_status(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<7,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0\': FM not busy\n1: FM BUSY : R_GRANT is 0 as result of a busy request from FM ready, or from HV operations."]
        #[inline(always)]
        pub fn fm_busy(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0: FM not ready\n1: FM ready"]
        #[inline(always)]
        pub fn fm_ready(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "POS pump VLO"]
        #[inline(always)]
        pub fn pos_pump_vlo(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "NEG pump VHI"]
        #[inline(always)]
        pub fn neg_pump_vhi(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<11,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "FM Type  (Read While Write or Not Read While Write):\n0: Non RWW FM Type\n1:  RWW FM Type"]
        #[inline(always)]
        pub fn rww(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<12,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Geometry ECC configuration:\n0: FM with No ECC\n1: FM with ECC"]
        #[inline(always)]
        pub fn ecc_cfg(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<13,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0:  Sector 1 does not contain special rows. The special rows are located in separate special sectors.\n1:  Sector 1 contains special rows"]
        #[inline(always)]
        pub fn sector1_sr(
            self,
        ) -> crate::common::RegisterFieldBool<14, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<14,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  reset_mm"]
        #[inline(always)]
        pub fn reset_mm(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<15,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  row_odd"]
        #[inline(always)]
        pub fn row_odd(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  row_even"]
        #[inline(always)]
        pub fn row_even(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  bk_subb"]
        #[inline(always)]
        pub fn hvop_sub_sector_n(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  bk_sec"]
        #[inline(always)]
        pub fn hvop_sector(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<19,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  bk_all"]
        #[inline(always)]
        pub fn hvop_bulk_all(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<20,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  ra match"]
        #[inline(always)]
        pub fn cbus_ra_match(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<21,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: mpcon  red_row_en"]
        #[inline(always)]
        pub fn cbus_red_row_en(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<22,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node:  rq_error  sync-de in clk_c domain"]
        #[inline(always)]
        pub fn rq_error(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<23,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: regif pdac outputs to pos pump"]
        #[inline(always)]
        pub fn pump_pdac(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Test_only, internal node: regif ndac outputs to pos pump"]
        #[inline(always)]
        pub fn pump_ndac(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Status_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Status {
        #[inline(always)]
        fn default() -> Status {
            <crate::RegValueT<Status_SPEC> as RegisterValue<_>>::new(6144)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmAddr_SPEC;
    impl crate::sealed::RegSpec for FmAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro address"]
    pub type FmAddr = crate::RegValueT<FmAddr_SPEC>;

    impl FmAddr {
        #[doc = "Row address."]
        #[inline(always)]
        pub fn ra(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, FmAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,FmAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bank address."]
        #[inline(always)]
        pub fn ba(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, FmAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,FmAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Auxiliairy address field:\n0: regular flash memory.\n1: supervisory flash memory."]
        #[inline(always)]
        pub fn axa(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, FmAddr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,FmAddr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FmAddr {
        #[inline(always)]
        fn default() -> FmAddr {
            <crate::RegValueT<FmAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bookmark_SPEC;
    impl crate::sealed::RegSpec for Bookmark_SPEC {
        type DataType = u32;
    }

    #[doc = "Bookmark register - keeps the current FW HV seq"]
    pub type Bookmark = crate::RegValueT<Bookmark_SPEC>;

    impl Bookmark {
        #[doc = "Used by FW. Keeps the Current HV cycle sequence"]
        #[inline(always)]
        pub fn bookmark(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Bookmark_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                Bookmark_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Bookmark {
        #[inline(always)]
        fn default() -> Bookmark {
            <crate::RegValueT<Bookmark_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Geometry_SPEC;
    impl crate::sealed::RegSpec for Geometry_SPEC {
        type DataType = u32;
    }

    #[doc = "Regular flash geometry"]
    pub type Geometry = crate::RegValueT<Geometry_SPEC>;

    impl Geometry {
        #[doc = "Number of rows (minus 1):\n0: 1 row\n1: 2 rows\n2: 3 rows\n...\n\'65535\': 65536 rows\nFor 128kB macro the value of this field  is x7F (128 rows)\nFor 256kB macro the value of this field  is xFF (256 rows)\nFor 512kB macro the value of this field  is x1FF (512 rows)\nFor 1MB macro the value of this field  is x1FF (512 rows)"]
        #[inline(always)]
        pub fn row_count(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of banks (minus 1):\n0: 1 bank\n1: 2 banks\n...\n\'255\': 256 banks\nFor 128kB, 256kB and 512kB macros the value of this field  is 1 (2 banks)\nFor 1MB macro the value of this field  is 3 (4 banks)"]
        #[inline(always)]
        pub fn bank_count(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of Bytes per word (log 2). A word is defined as the data that is read from the flash macro over the R interface with a single read access:\n0: 1 Byte\n1: 2 Bytes\n2: 4 Bytes\n...\n3: 128 Bytes\n\nThe currently planned flash macros have a word size of either 32-bit, 64-bit or 128-bit, resulting in WORD_SIZE_LOG2 settings of 2, 3 and 4 respectively.\nAll 4 macros used in PSOC C3 family will see this field as 4"]
        #[inline(always)]
        pub fn word_size_log2(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of Bytes per page (log 2):\n0: 1 Byte\n1: 2 Bytes\n2: 4 Bytes\n...\n15: 32768 Bytes\n\nThe currently planned flash macros have a page size of either 256 Byte or 512 Byte, resulting in PAGE_SIZE_LOG2 settings of 8 and 9 respectively.\nAll 4 macros used in PSOC C3 family will see this field as 9"]
        #[inline(always)]
        pub fn page_size_log2(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Geometry {
        #[inline(always)]
        fn default() -> Geometry {
            <crate::RegValueT<Geometry_SPEC> as RegisterValue<_>>::new(2483093759)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GeometrySupervisory_SPEC;
    impl crate::sealed::RegSpec for GeometrySupervisory_SPEC {
        type DataType = u32;
    }

    #[doc = "Supervisory flash geometry"]
    pub type GeometrySupervisory = crate::RegValueT<GeometrySupervisory_SPEC>;

    impl GeometrySupervisory {
        #[doc = "Number of rows (minus 1). ROW_COUNT is typically less than GEOMETRY.ROW_COUNT"]
        #[inline(always)]
        pub fn row_count(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            GeometrySupervisory_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                GeometrySupervisory_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Number of banks (minus 1). BANK_COUNT is less or equal to GEOMETRY.BANK_COUNT."]
        #[inline(always)]
        pub fn bank_count(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            GeometrySupervisory_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                GeometrySupervisory_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Number of Bytes per word (log 2). See GEOMETRY.WORD_SIZE_LOG2. Typically, WORD_SIZE_LOG2 equals GEOMETRY.WORD_SIZE_LOG2."]
        #[inline(always)]
        pub fn word_size_log2(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xf,
            1,
            0,
            u8,
            u8,
            GeometrySupervisory_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                GeometrySupervisory_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "Number of Bytes per page (log 2). See GEOMETRY.PAGE_SIZE_LOG2. Typically, PAGE_SIZE_LOG2 equals GEOMETRY.PAGE_SIZE_LOG2."]
        #[inline(always)]
        pub fn page_size_log2(
            self,
        ) -> crate::common::RegisterField<
            28,
            0xf,
            1,
            0,
            u8,
            u8,
            GeometrySupervisory_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                28,
                0xf,
                1,
                0,
                u8,
                u8,
                GeometrySupervisory_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for GeometrySupervisory {
        #[inline(always)]
        fn default() -> GeometrySupervisory {
            <crate::RegValueT<GeometrySupervisory_SPEC> as RegisterValue<_>>::new(2483028031)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AnaCtl0_SPEC;
    impl crate::sealed::RegSpec for AnaCtl0_SPEC {
        type DataType = u32;
    }

    #[doc = "Analog control 0"]
    pub type AnaCtl0 = crate::RegValueT<AnaCtl0_SPEC>;

    impl AnaCtl0 {
        #[doc = "Trimming of the output margin Voltage as a function of Vpos and Vneg."]
        #[inline(always)]
        pub fn mdac(
            self,
        ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7f,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare bit"]
        #[inline(always)]
        pub fn spare_ana_ctl0(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, AnaCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0\': ECC encoder is enabled for the FM with ECC feature. The PL ECC bits are loaded automatically\n\'1\': ECC encoder disabled. - The Macro needs to be in C-BUS mode - IF_SEL=1 to write and keep this bit at 1"]
        #[inline(always)]
        pub fn ecc_enc_dis(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, AnaCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Do Not Use this bit as it is for test Mode use only. Write only to 0 in normal mode  (tm_ecc_dis in RTL)"]
        #[inline(always)]
        pub fn dnu_2_tm_ecc_dis(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, AnaCtl0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<9,1,0,AnaCtl0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "1:  Page Latches Soft Reset"]
        #[inline(always)]
        pub fn rst_sft_hvpl(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, AnaCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Flips amuxbusa and amuxbusb\n0: amuxbusa, amuxbusb\n1:  amuxbusb, amuxbusb"]
        #[inline(always)]
        pub fn flip_amuxbus_ab(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, AnaCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "NDAC staircase min value"]
        #[inline(always)]
        pub fn ndac_min(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PDAC staircase min value"]
        #[inline(always)]
        pub fn pdac_min(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: Scale for R_GRANT_DELAY on seq0-seq1 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
        #[inline(always)]
        pub fn scale_prg_seq01(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: Scale for R_GRANT_DELAY on seq1-seq2 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
        #[inline(always)]
        pub fn scale_prg_seq12(
            self,
        ) -> crate::common::RegisterField<22, 0x3, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<22,0x3,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: Scale for R_GRANT_DELAY on seq2-seq3 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
        #[inline(always)]
        pub fn scale_prg_seq23(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG& ERASE: Scale for R_GRANT_DELAY on seq3-seq0 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
        #[inline(always)]
        pub fn scale_seq30(
            self,
        ) -> crate::common::RegisterField<26, 0x3, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<26,0x3,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: Scale for R_GRANT_DELAY on PE On transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
        #[inline(always)]
        pub fn scale_prg_peon(
            self,
        ) -> crate::common::RegisterField<28, 0x3, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x3,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: Scale for R_GRANT_DELAY on PE OFF transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
        #[inline(always)]
        pub fn scale_prg_peoff(
            self,
        ) -> crate::common::RegisterField<30, 0x3, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<30,0x3,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AnaCtl0 {
        #[inline(always)]
        fn default() -> AnaCtl0 {
            <crate::RegValueT<AnaCtl0_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AnaCtl1_SPEC;
    impl crate::sealed::RegSpec for AnaCtl1_SPEC {
        type DataType = u32;
    }

    #[doc = "Analog control 1"]
    pub type AnaCtl1 = crate::RegValueT<AnaCtl1_SPEC>;

    impl AnaCtl1 {
        #[doc = "Ndac Max Value.Trimming of negative pump output Voltage."]
        #[inline(always)]
        pub fn ndac_max(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, AnaCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,AnaCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Ndac step increment"]
        #[inline(always)]
        pub fn ndac_step(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, AnaCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,AnaCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Pdac Max Value.Trimming of positive pump output Voltage:"]
        #[inline(always)]
        pub fn pdac_max(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, AnaCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,AnaCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Pdac step increment"]
        #[inline(always)]
        pub fn pdac_step(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, AnaCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,AnaCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Ndac/Pdac step duration: (1uS .. 255uS) * 8\nWhen = 0 N/PDAC_MAX control the pumps"]
        #[inline(always)]
        pub fn npdac_step_time(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, AnaCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,AnaCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Ndac/Pdac LO duration: (1uS .. 255uS) * 8\nWhen 0, N/PDAC don\'t return to 0"]
        #[inline(always)]
        pub fn npdac_zero_time(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, AnaCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xff,1,0,u8,u8,AnaCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AnaCtl1 {
        #[inline(always)]
        fn default() -> AnaCtl1 {
            <crate::RegValueT<AnaCtl1_SPEC> as RegisterValue<_>>::new(221444858)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmPlWrdataAll_SPEC;
    impl crate::sealed::RegSpec for FmPlWrdataAll_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro write page latches all"]
    pub type FmPlWrdataAll = crate::RegValueT<FmPlWrdataAll_SPEC>;

    impl FmPlWrdataAll {
        #[doc = "Write all high Voltage page latches with the same 32-bit data in a single write cycle. In order to also write same lower 8bit from 32-bit data to all the ECC bits in the page latches, set ANA_CTL0.ECC_ENC_DIS=1.\nRead always returns 0. Used for test mode and sims only"]
        #[inline(always)]
        pub fn data32(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FmPlWrdataAll_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                FmPlWrdataAll_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FmPlWrdataAll {
        #[inline(always)]
        fn default() -> FmPlWrdataAll {
            <crate::RegValueT<FmPlWrdataAll_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmRefreshAddr_SPEC;
    impl crate::sealed::RegSpec for FmRefreshAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Address bit to point to scratch area"]
    pub type FmRefreshAddr = crate::RegValueT<FmRefreshAddr_SPEC>;

    impl FmRefreshAddr {
        #[doc = "Address bit to point to scratch area\n0: Point to normal rows in sector\n1: Point to scratch rows in sector. For engineering use only."]
        #[inline(always)]
        pub fn fm_bxa(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, FmRefreshAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<0,1,0,FmRefreshAddr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Address bit to point to Column 33\n0: Point to normal columns in sector\n1: Point to Column 33 used for BL Disturb Counter. For engineering use only."]
        #[inline(always)]
        pub fn fm_cxa(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, FmRefreshAddr_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<4,1,0,FmRefreshAddr_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FmRefreshAddr {
        #[inline(always)]
        fn default() -> FmRefreshAddr {
            <crate::RegValueT<FmRefreshAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RgrantDelayErs_SPEC;
    impl crate::sealed::RegSpec for RgrantDelayErs_SPEC {
        type DataType = u32;
    }

    #[doc = "R-grant delay for erase"]
    pub type RgrantDelayErs = crate::RegValueT<RgrantDelayErs_SPEC>;

    impl RgrantDelayErs {
        #[doc = "ERASE: R-grant blocking delay on seq0-seq1 transition. Scale = ANA_CTL0.SCALE_SEQ01\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_ers_seq01(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantDelayErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantDelayErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: R-grant blocking delay on seq1-seq2 transition. Scale = ANA_CTL0.SCALE_SEQ12\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_ers_seq12(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantDelayErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantDelayErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: R-grant blocking delay on seq2-seq3 transition. Scale = ANA_CTL0.SCALE_SEQ23\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_ers_seq23(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantDelayErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantDelayErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RgrantDelayErs {
        #[inline(always)]
        fn default() -> RgrantDelayErs {
            <crate::RegValueT<RgrantDelayErs_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RgrantScaleErs_SPEC;
    impl crate::sealed::RegSpec for RgrantScaleErs_SPEC {
        type DataType = u32;
    }

    #[doc = "R-grant delay scale for erase"]
    pub type RgrantScaleErs = crate::RegValueT<RgrantScaleErs_SPEC>;

    impl RgrantScaleErs {
        #[doc = "ERASE: Scale for R_GRANT_DELAY on seq0-seq1 transition:\n\'00\': 0.125uS\n\'01\': 1uS\n\'10\': 10uS\n\'11\': 100uS"]
        #[inline(always)]
        pub fn scale_ers_seq01(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x3,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x3,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: Scale for R_GRANT_DELAY on seq1-seq2 transition:\n\'00\': 0.125uS\n\'01\': 1uS\n\'10\': 10uS\n\'11\': 100uS"]
        #[inline(always)]
        pub fn scale_ers_seq12(
            self,
        ) -> crate::common::RegisterField<
            2,
            0x3,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                2,
                0x3,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: Scale for R_GRANT_DELAY on seq2-seq3 transition:\n\'00\': 0.125uS\n\'01\': 1uS\n\'10\': 10uS\n\'11\': 100uS"]
        #[inline(always)]
        pub fn scale_ers_seq23(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x3,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x3,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: Scale for R_GRANT_DELAY on PE On transition:\n\'00\': 0.125uS\n\'01\': 1uS\n\'10\': 10uS\n\'11\': 100uS"]
        #[inline(always)]
        pub fn scale_ers_peon(
            self,
        ) -> crate::common::RegisterField<
            6,
            0x3,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                6,
                0x3,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: Scale for R_GRANT_DELAY on PE OFF transition:\n\'00\': 0.125uS\n\'01\': 1uS\n\'10\': 10uS\n\'11\': 100uS"]
        #[inline(always)]
        pub fn scale_ers_peoff(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x3,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x3,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: R-grant blocking delay on PE ON. Scale = ANA_CTL0.SCALE_PEON\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_ers_peon(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "ERASE: R-grant blocking delay on PE OFF. Scale = ANA_CTL0.SCALE_PEOFF\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_ers_peoff(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantScaleErs_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantScaleErs_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for RgrantScaleErs {
        #[inline(always)]
        fn default() -> RgrantScaleErs {
            <crate::RegValueT<RgrantScaleErs_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PwSeq23_SPEC;
    impl crate::sealed::RegSpec for PwSeq23_SPEC {
        type DataType = u32;
    }

    #[doc = "HV Pulse Delay for seq2 post & seq3"]
    pub type PwSeq23 = crate::RegValueT<PwSeq23_SPEC>;

    impl PwSeq23 {
        #[doc = "Seq2 post delay"]
        #[inline(always)]
        pub fn pw_seq2_post(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, PwSeq23_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,PwSeq23_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Seq3 delay"]
        #[inline(always)]
        pub fn pw_seq3(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, PwSeq23_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                PwSeq23_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PwSeq23 {
        #[inline(always)]
        fn default() -> PwSeq23 {
            <crate::RegValueT<PwSeq23_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PwSeq12_SPEC;
    impl crate::sealed::RegSpec for PwSeq12_SPEC {
        type DataType = u32;
    }

    #[doc = "HV Pulse Delay for seq 1&2 pre"]
    pub type PwSeq12 = crate::RegValueT<PwSeq12_SPEC>;

    impl PwSeq12 {
        #[doc = "Seq1 delay"]
        #[inline(always)]
        pub fn pw_seq1(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, PwSeq12_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,PwSeq12_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Seq2 pre delay"]
        #[inline(always)]
        pub fn pw_seq2_pre(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, PwSeq12_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                PwSeq12_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PwSeq12 {
        #[inline(always)]
        fn default() -> PwSeq12 {
            <crate::RegValueT<PwSeq12_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct WaitCtl_SPEC;
    impl crate::sealed::RegSpec for WaitCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Wait State control"]
    pub type WaitCtl = crate::RegValueT<WaitCtl_SPEC>;

    impl WaitCtl {
        #[doc = "Number of C interface wait cycles (on \'clk_c\') for a read from the memory"]
        #[inline(always)]
        pub fn wait_fm_mem_rd(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, WaitCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Number of C interface wait cycles (on \'clk_c\') for a read from the Page Latches.\nCommon for reading HV Page Latches and the DATA_COMP_RESULT bit"]
        #[inline(always)]
        pub fn wait_fm_hv_rd(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, WaitCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Number of C interface wait cycles (on \'clk_c\') for a write to the Page Latches."]
        #[inline(always)]
        pub fn wait_fm_hv_wr(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, WaitCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "2\'b00: Full CBUS MODE\n2\'b01: RWW\n2\'b10: RWW. R_GRANT is stalling r_bus for the whole program/erase duration"]
        #[inline(always)]
        pub fn fm_rww_mode(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, WaitCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare register"]
        #[inline(always)]
        pub fn lv_spare_1(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, WaitCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Page latch soft set enable, 0 = disabled, 1 = enabled (at end of seq_2), taken care in API"]
        #[inline(always)]
        pub fn pl_soft_set_en(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, WaitCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<29,1,0,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for WaitCtl {
        #[inline(always)]
        fn default() -> WaitCtl {
            <crate::RegValueT<WaitCtl_SPEC> as RegisterValue<_>>::new(199433)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RgrantDelayPrg_SPEC;
    impl crate::sealed::RegSpec for RgrantDelayPrg_SPEC {
        type DataType = u32;
    }

    #[doc = "R-grant delay for program"]
    pub type RgrantDelayPrg = crate::RegValueT<RgrantDelayPrg_SPEC>;

    impl RgrantDelayPrg {
        #[doc = "PROG&PRE_PROG: R-grant blocking delay on seq1-seq2 transition. Scale = ANA_CTL0.SCALE_SEQ12\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_prg_seq12(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantDelayPrg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantDelayPrg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "PROG&PRE_PROG: R-grant blocking delay on seq2-seq3 transition. Scale = ANA_CTL0.SCALE_SEQ23\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_prg_seq23(
            self,
        ) -> crate::common::RegisterField<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantDelayPrg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantDelayPrg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "PROG&PRE_PROG & ERASE: R-grant blocking delay on seq3-seq0 transition. Scale = ANA_CTL0.SCALE_SEQ30\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_seq30(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            RgrantDelayPrg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                RgrantDelayPrg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Frequency divider from clk_t  to create the 8MHz reference clock for R_grant delay.\nThe value of 0 is equivalent with 1. If the clock clk_t = 8MHz the value needs to be 1\nThe value of this field is the integer result of \'clk_t frequency / 8\'.\nExample: for clk_t=100 this field is INT(100/8) =12.\nThis field is updated at runtime with the  \'SW_RGRANT_DELAY_CLK \' value from the HV parameters table"]
        #[inline(always)]
        pub fn rgrant_delay_clk(
            self,
        ) -> crate::common::RegisterField<
            24,
            0xf,
            1,
            0,
            u8,
            u8,
            RgrantDelayPrg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0xf,
                1,
                0,
                u8,
                u8,
                RgrantDelayPrg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "0\': HV Pulse common params not loaded\n\'1\': HV Pulse common params  loaded: r-grant delays, r-grant scale, prescaler, timer values for seq1,seq2_pre, seq2_post, seq3"]
        #[inline(always)]
        pub fn hv_params_loaded(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, RgrantDelayPrg_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<31,1,0,RgrantDelayPrg_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RgrantDelayPrg {
        #[inline(always)]
        fn default() -> RgrantDelayPrg {
            <crate::RegValueT<RgrantDelayPrg_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TimerClkCtl_SPEC;
    impl crate::sealed::RegSpec for TimerClkCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Timer prescaler (clk_t to timer clock frequency divider)"]
    pub type TimerClkCtl = crate::RegValueT<TimerClkCtl_SPEC>;

    impl TimerClkCtl {
        #[doc = "Clk_t frequency divider to provide the 1MHz reference clock for the Regif Timer.\nEqual to the frequency in MHz of the timer clock \'clk_t\'.\nExample: if \'clk_t\' has a frequency of 4 MHz then this field value is \'4\'\nMax clk_t frequency = 100MHz.\nThis field is updated at runtime with the  \'SW_TIMER_CLOCK_FREQ \' value from the HV parameters table"]
        #[inline(always)]
        pub fn timer_clock_freq(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TimerClkCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,TimerClkCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: R-grant blocking delay on PE ON. Scale = ANA_CTL0.SCALE_PEON\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_prg_peon(
            self,
        ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TimerClkCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xff,1,0,u8,u8,TimerClkCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "PROG&PRE_PROG: R-grant blocking delay on PE OFF. Scale = ANA_CTL0.SCALE_PEOFF\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_prg_peoff(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TimerClkCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                16,
                0xff,
                1,
                0,
                u8,
                u8,
                TimerClkCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "PROG&PRE_PROG: R-grant blocking delay on seq0-seq1 transition. Scale = ANA_CTL0.SCALE_SEQ01\nWhen = 0  R_GRANT_DELAY control is disabled\nwhen IF_SEL=1  R_GRANT_DELAY control is disabled"]
        #[inline(always)]
        pub fn rgrant_delay_prg_seq01(
            self,
        ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, TimerClkCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                24,
                0xff,
                1,
                0,
                u8,
                u8,
                TimerClkCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for TimerClkCtl {
        #[inline(always)]
        fn default() -> TimerClkCtl {
            <crate::RegValueT<TimerClkCtl_SPEC> as RegisterValue<_>>::new(8)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TimerCtl_SPEC;
    impl crate::sealed::RegSpec for TimerCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Timer control"]
    pub type TimerCtl = crate::RegValueT<TimerCtl_SPEC>;

    impl TimerCtl {
        #[doc = "Timer period in either microseconds (SCALE is \'0\') or 100\'s of microseconds (SCALE is \'1\') multiples."]
        #[inline(always)]
        pub fn period(
            self,
        ) -> crate::common::RegisterField<0, 0x7fff, 1, 0, u16, u16, TimerCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                0,
                0x7fff,
                1,
                0,
                u16,
                u16,
                TimerCtl_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Timer tick scale:\n0: 1 microsecond.\n1: 100 microseconds."]
        #[inline(always)]
        pub fn scale(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1\': Starts1 the HV automatic sequencing\nCleared by HW"]
        #[inline(always)]
        pub fn auto_sequence(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1 during pre-program operation"]
        #[inline(always)]
        pub fn pre_prog(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: CSL lines driven by MDAC\n1: CSL lines driven by VNEG_G"]
        #[inline(always)]
        pub fn pre_prog_csl(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Pump enable:\n0: disabled\n1: enabled (also requires FM_CTL.IF_SEL to be\'1\', this additional restriction is required to prevent non intentional clearing of the FM).\nSW sets this field to \'1\' to generate a single PE pulse.\nHW clears this field when timer is expired."]
        #[inline(always)]
        pub fn pump_en(
            self,
        ) -> crate::common::RegisterFieldBool<29, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<29,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ACLK enable (generates a single cycle pulse for the FM):\n0: disabled\n1: enabled. SW set this field to \'1\' to generate a single cycle pulse. HW sets this field to \'0\' when the pulse is generated."]
        #[inline(always)]
        pub fn aclk_en(
            self,
        ) -> crate::common::RegisterFieldBool<30, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<30,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Timer enable:\n0: disabled\n1: enabled. SW sets this field to \'1\' to start the timer. HW sets this field to \'0\' when the timer is expired."]
        #[inline(always)]
        pub fn timer_en(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TimerCtl {
        #[inline(always)]
        fn default() -> TimerCtl {
            <crate::RegValueT<TimerCtl_SPEC> as RegisterValue<_>>::new(67108865)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AclkCtl_SPEC;
    impl crate::sealed::RegSpec for AclkCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "MPCON clock"]
    pub type AclkCtl = crate::RegValueT<AclkCtl_SPEC>;

    impl AclkCtl {
        #[doc = "Write \'1b1\'  to generate one clock pulse for HV control registers (mpcon outputs)"]
        #[inline(always)]
        pub fn aclk_gen(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, AclkCtl_SPEC, crate::common::W> {
            crate::common::RegisterFieldBool::<0,1,0,AclkCtl_SPEC,crate::common::W>::from_register(self,0)
        }
    }
    impl ::core::default::Default for AclkCtl {
        #[inline(always)]
        fn default() -> AclkCtl {
            <crate::RegValueT<AclkCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Intr_SPEC;
    impl crate::sealed::RegSpec for Intr_SPEC {
        type DataType = u32;
    }

    #[doc = "Interrupt"]
    pub type Intr = crate::RegValueT<Intr_SPEC>;

    impl Intr {
        #[doc = "Set to \'1\', when event is detected. Write INTR field with \'1\', to clear bit. Write INTR_SET field with \'1\', to set bit."]
        #[inline(always)]
        pub fn timer_expired(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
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

    #[doc = "Interrupt set"]
    pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

    impl IntrSet {
        #[doc = "Write INTR_SET field with \'1\' to set corresponding INTR field (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn timer_expired(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Interrupt mask"]
    pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

    impl IntrMask {
        #[doc = "Mask for corresponding field in INTR register."]
        #[inline(always)]
        pub fn timer_expired(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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

    #[doc = "Interrupt masked"]
    pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

    impl IntrMasked {
        #[doc = "Logical and of corresponding request and mask fields."]
        #[inline(always)]
        pub fn timer_expired(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
    pub struct CalCtl0_SPEC;
    impl crate::sealed::RegSpec for CalCtl0_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - VCT, VBG, CDAC, IPREF"]
    pub type CalCtl0 = crate::RegValueT<CalCtl0_SPEC>;

    impl CalCtl0 {
        #[doc = "Bandgap Voltage Temperature Compensation trim control."]
        #[inline(always)]
        pub fn vct_trim_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Temperature compensated trim DAC. To control Vctat slope for VNEG."]
        #[inline(always)]
        pub fn cdac_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bandgap Voltage trim control."]
        #[inline(always)]
        pub fn vbg_trim_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x3f, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3f,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bandgap Voltage Temperature Compensation trim control"]
        #[inline(always)]
        pub fn vbg_tc_trim_hv(
            self,
        ) -> crate::common::RegisterField<14, 0xf, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0xf,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Adds 100-150nA boost on IPREF"]
        #[inline(always)]
        pub fn ipref_trima_hv(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, CalCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare trim bits, DNU"]
        #[inline(always)]
        pub fn spare_ctl0_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl0 {
        #[inline(always)]
        fn default() -> CalCtl0 {
            <crate::RegValueT<CalCtl0_SPEC> as RegisterValue<_>>::new(93590)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl1_SPEC;
    impl crate::sealed::RegSpec for CalCtl1_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - ICREF, IPREF"]
    pub type CalCtl1 = crate::RegValueT<CalCtl1_SPEC>;

    impl CalCtl1 {
        #[doc = "Bandgap Current  trim control."]
        #[inline(always)]
        pub fn icref_trim_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3f,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bandgap Current Temperature Compensation trim control"]
        #[inline(always)]
        pub fn icref_tc_trim_hv(
            self,
        ) -> crate::common::RegisterField<6, 0xf, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0xf,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bandgap IPTAT trim control."]
        #[inline(always)]
        pub fn ipref_trim_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x1f, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x1f,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IPREF Slope Control"]
        #[inline(always)]
        pub fn ipref_tc_hv(
            self,
        ) -> crate::common::RegisterField<15, 0xf, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0xf,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare trim bit, DNU"]
        #[inline(always)]
        pub fn spare_ctl1_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl1 {
        #[inline(always)]
        fn default() -> CalCtl1 {
            <crate::RegValueT<CalCtl1_SPEC> as RegisterValue<_>>::new(277735)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl2_SPEC;
    impl crate::sealed::RegSpec for CalCtl2_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - IDAC, IBS_CTL, LAT_DIS"]
    pub type CalCtl2 = crate::RegValueT<CalCtl2_SPEC>;

    impl CalCtl2 {
        #[doc = "Sets the sense current reference offset value. Refer to trim tables for details."]
        #[inline(always)]
        pub fn idac_ulp_hv(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, CalCtl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare bit to be used in ULP configuration"]
        #[inline(always)]
        pub fn spare_ulp_ctl2_hv(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, CalCtl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Uses VBG as reference for VLIM - ULP Mode\n1: Uses VCTAT as reference for VLIM - ULP mode"]
        #[inline(always)]
        pub fn vref_sel_ulp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, CalCtl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference offset value. Refer to trim tables for details."]
        #[inline(always)]
        pub fn idac_lp_hv(
            self,
        ) -> crate::common::RegisterField<10, 0xff, 1, 0, u8, u8, CalCtl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0xff,1,0,u8,u8,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare bit to be used in LP configuration"]
        #[inline(always)]
        pub fn spare_lp_ctl2_hv(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, CalCtl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Uses VBG as reference for VLIM - LP Mode\n1: Uses VCTAT as reference for VLIM - LP mode"]
        #[inline(always)]
        pub fn vref_sel_lp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl2 {
        #[inline(always)]
        fn default() -> CalCtl2 {
            <crate::RegValueT<CalCtl2_SPEC> as RegisterValue<_>>::new(41000)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl3_SPEC;
    impl crate::sealed::RegSpec for CalCtl3_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - OSC trims, FDIV, REG_ACT, TURBO, LP_ULP_SW"]
    pub type CalCtl3 = crate::RegValueT<CalCtl3_SPEC>;

    impl CalCtl3 {
        #[doc = "Flash macro pump clock trim control."]
        #[inline(always)]
        pub fn osc_trim_hv(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, CalCtl3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Oscillator Low Frequency range\n1: Oscillator High Frequency Range"]
        #[inline(always)]
        pub fn osc_range_trim_hv(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Forces VPROT in active mode all the time"]
        #[inline(always)]
        pub fn vprot_act_hv(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Uses VBG as reference\n1: Uses VCTAT as reference"]
        #[inline(always)]
        pub fn osc_tempco_hv(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Enable saen3 control for data out latches\n1: Disable saen3 control for data out latches"]
        #[inline(always)]
        pub fn lat_dis3_hv(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Sense Amp bias similar to _ver2\n1: pbias enabled in Sense Amp for Better Margin"]
        #[inline(always)]
        pub fn pm_en_hv(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: VBST regulator will operate in active/standby mode based on control signal.\n1: Forces the VBST regulator in active mode all the time"]
        #[inline(always)]
        pub fn reg_act_hv(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "FDIV_TRIM_HV\\[1:0\\]: Assuming oscillator frequency of 8MHz in standby.\nFollowing are the clock frequencies seen by doubler\n00: F = 0.5MHz\n01: F = 1MHz\n10: F = 2MHz\n11: F = 4MHz"]
        #[inline(always)]
        pub fn fdiv_trim_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, CalCtl3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: vdd < 2.3V\n1: vdd >= 2.3V\n\'0\' setting can used for vdd > 2.3V also, but with a current penalty."]
        #[inline(always)]
        pub fn vddhi_hv(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Turbo pulse width trim (Typical)\n00: 40 us\n01: 20 us\n10: 15 us\n11: 8 us"]
        #[inline(always)]
        pub fn turbo_pulsew_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x3, 1, 0, u8, u8, CalCtl3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x3,1,0,u8,u8,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Oscillator Bias Current Trim during Standby\n0.33 uA -- 1.65 uA"]
        #[inline(always)]
        pub fn iosc_trim_hv(
            self,
        ) -> crate::common::RegisterField<15, 0x3, 1, 0, u8, u8, CalCtl3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x3,1,0,u8,u8,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: The internal logic controlls the CL isolation\n1: Forces CL bypass"]
        #[inline(always)]
        pub fn cl_iso_dis_hv(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: r_grant handshake disabled, r_grant always 1.\n1: r_grant handshake  enabled"]
        #[inline(always)]
        pub fn r_grant_en_hv(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LP<-->ULP switch for trim signals:\n0: LP\n1: ULP"]
        #[inline(always)]
        pub fn lp_ulp_sw_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl3 {
        #[inline(always)]
        fn default() -> CalCtl3 {
            <crate::RegValueT<CalCtl3_SPEC> as RegisterValue<_>>::new(10132)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl4_SPEC;
    impl crate::sealed::RegSpec for CalCtl4_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - VLIM, IDAC, SDAC, ITIM ULP trims"]
    pub type CalCtl4 = crate::RegValueT<CalCtl4_SPEC>;

    impl CalCtl4 {
        #[doc = "VLIM_TRIM\\[1:0\\]:\n00: V2 = 650mV\n01: V2 = 700mV\n10: V2 = 750mV - Default\n11: V2 = 800mV"]
        #[inline(always)]
        pub fn vlim_trim_ulp_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare_ctl4_ulp_hv(
            self,
        ) -> crate::common::RegisterField<2, 0x7, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x7,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference temp slope. Refer to trim tables for details."]
        #[inline(always)]
        pub fn sdac_ulp_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x3, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x3,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trimming of timing current"]
        #[inline(always)]
        pub fn itim_ulp_hv(
            self,
        ) -> crate::common::RegisterField<7, 0x3f, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<7,0x3f,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00: Default : delay 1ns\n01: Delayed by 1.5us\n10: Delayed by 2.0us\n11: Delayed by 2.5us"]
        #[inline(always)]
        pub fn fm_ready_del_ulp_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x3, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x3,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "saen3 pulse width trim (Current trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t8_ulp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, CalCtl4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Toggle: 1-->0, ready goes low, ready will remain low as long as the bit is low. Toggle the bit back to 1 to activate the ready logic. To be used by API only."]
        #[inline(always)]
        pub fn ready_restart_n_hv(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, CalCtl4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: VBST_S voltage for each sector to allow VBST level to be dropped to VCC during Erase in the selected sector, reducing coupling to GBL.\n1: VBST_S voltage for each sector stays at VBST level during Erase in the selected sector."]
        #[inline(always)]
        pub fn vbst_s_dis_hv(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, CalCtl4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: HV Pulse controlled by FW\n1: HV Pulse controlled by Hardware"]
        #[inline(always)]
        pub fn auto_hvpulse_hv(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, CalCtl4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "UGB enable in TM control"]
        #[inline(always)]
        pub fn ugb_en_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl4_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl4 {
        #[inline(always)]
        fn default() -> CalCtl4 {
            <crate::RegValueT<CalCtl4_SPEC> as RegisterValue<_>>::new(102178)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl5_SPEC;
    impl crate::sealed::RegSpec for CalCtl5_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - VLIM, IDAC, SDAC, ITIM LP trims"]
    pub type CalCtl5 = crate::RegValueT<CalCtl5_SPEC>;

    impl CalCtl5 {
        #[doc = "VLIM_TRIM\\[1:0\\]:\n00: V2 = 650mV\n01: V2 = 700mV\n10: V2 = 750mV - Default\n11: V2 = 800mV"]
        #[inline(always)]
        pub fn vlim_trim_lp_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare Bit, not used"]
        #[inline(always)]
        pub fn spare_ctl5_lp_hv(
            self,
        ) -> crate::common::RegisterField<2, 0x7, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x7,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference temp slope. Refer to trim tables for details."]
        #[inline(always)]
        pub fn sdac_lp_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trimming of timing current"]
        #[inline(always)]
        pub fn itim_lp_hv(
            self,
        ) -> crate::common::RegisterField<7, 0x3f, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<7,0x3f,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00: Delayed by 1us\n01: Delayed by 1.5us\n10: Delayed by 2.0us\n11: Delayed by 2.5us"]
        #[inline(always)]
        pub fn fm_ready_del_lp_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "saen3 pulse width trim (Current trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t8_lp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, CalCtl5_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Spare Bit, not used"]
        #[inline(always)]
        pub fn spare2_ctl5_lp_hv(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Amux Select in AMUX_UGB\n00: Bypass UGB for both amuxbusa and amuxbusb\n01: Bypass UGB for amuxbusb while passing amuxbusa through UGB.\n10: Bypass UGB for amuxbusa while passing amuxbusb through UGB.\n11: UGB Calibrate mode"]
        #[inline(always)]
        pub fn amux_sel_hv(
            self,
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl5 {
        #[inline(always)]
        fn default() -> CalCtl5 {
            <crate::RegValueT<CalCtl5_SPEC> as RegisterValue<_>>::new(5154)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl6_SPEC;
    impl crate::sealed::RegSpec for CalCtl6_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - SA CTL LP/ULP trims"]
    pub type CalCtl6 = crate::RegValueT<CalCtl6_SPEC>;

    impl CalCtl6 {
        #[doc = "clk_trk delay"]
        #[inline(always)]
        pub fn sa_ctl_trim_t1_ulp_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T4_ULP_HV<2>= eqi (eq current trim)\nSA_CTL_TRIM_T4_ULP_HV<1:0> = eqc (eq cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t4_ulp_hv(
            self,
        ) -> crate::common::RegisterField<2, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T5_ULP_HV<2>= evi (integration current trim)\nSA_CTL_TRIM_T5_ULP_HV<1:0> = evc (integration cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t5_ulp_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T6_ULP_HV<1>= eni (enable current trim)\nSA_CTL_TRIM_T6_ULP_HV<0> = ecn (enable cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t6_ulp_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "clk_trk delay"]
        #[inline(always)]
        pub fn sa_ctl_trim_t1_lp_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T4_LP_HV<2>= eqi (eq current trim)\nSA_CTL_TRIM_T4_LP_HV<1:0> = eqc (eq cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t4_lp_hv(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T5_LP_HV<2>= evi (integration current trim)\nSA_CTL_TRIM_T5_LP_HV<1:0> = evc (integration cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t5_lp_hv(
            self,
        ) -> crate::common::RegisterField<15, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T6_LP_HV<1>= eni (enable current trim)\nSA_CTL_TRIM_T6_LP_HV<0> = ecn (enable cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t6_lp_hv(
            self,
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl6 {
        #[inline(always)]
        fn default() -> CalCtl6 {
            <crate::RegValueT<CalCtl6_SPEC> as RegisterValue<_>>::new(445143)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl7_SPEC;
    impl crate::sealed::RegSpec for CalCtl7_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control - ERSX8_CLK_SEL, FM_ACTIVE, TURBO_EXT"]
    pub type CalCtl7 = crate::RegValueT<CalCtl7_SPEC>;

    impl CalCtl7 {
        #[doc = "Clock frequency into the ersx8 shift register block\n00: Oscillator clock\n01: Oscillator clock / 2\n10: Oscillator clock / 4\n11: Oscillator clock / 8"]
        #[inline(always)]
        pub fn ersx8_clk_sel_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Normal operation\n1: Forces FM SYS in active mode"]
        #[inline(always)]
        pub fn fm_active_hv(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Normal operation\n1: Uses external turbo pulse"]
        #[inline(always)]
        pub fn turbo_ext_hv(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0\': ndac, pdac staircase hardware controlled\n1: ndac, pdac staircase disabled. Enables FW control."]
        #[inline(always)]
        pub fn npdac_hwctl_dis_hv(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0\': fm ready is enabled\n1: fm ready is disabled (fm_ready is always \'1\')"]
        #[inline(always)]
        pub fn fm_ready_dis_hv(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0\': Staggered turn on/off of GWL\n1: GWL are turned on/off at the same time (old FM legacy)"]
        #[inline(always)]
        pub fn ersx8_en_all_hv(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Ready Delay trim.\n1: Ready Delay trim."]
        #[inline(always)]
        pub fn ready_del_hv(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare_ctl7_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA PBIAS Trim for ULP Operation"]
        #[inline(always)]
        pub fn ptrim_ulp_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare2_ctl7_ulp_hv(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA PBIAS Trim for LP Operation"]
        #[inline(always)]
        pub fn ptrim_lp_hv(
            self,
        ) -> crate::common::RegisterField<15, 0x3, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x3,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare3_ctl7_lp_hv(
            self,
        ) -> crate::common::RegisterField<17, 0x7, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<17,0x7,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl7 {
        #[inline(always)]
        fn default() -> CalCtl7 {
            <crate::RegValueT<CalCtl7_SPEC> as RegisterValue<_>>::new(101376)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmPlEcc_SPEC;
    impl crate::sealed::RegSpec for FmPlEcc_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro Page Latches ECC"]
    pub type FmPlEcc = crate::RegValueT<FmPlEcc_SPEC>;

    impl FmPlEcc {
        #[doc = "if_sel must be 1\nNormal PL ECC  data read: one page latch Byte\nWhen reading the page latches it requires FM_CTL.IF_SEL to be \'1\'\nNote: the high Voltage page latches are readable for test mode functionality.\nOnly even addresses, address step =8."]
        #[inline(always)]
        pub fn data9(
            self,
        ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, FmPlEcc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,FmPlEcc_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "ECC encoder output. Can be read any time at address 0xa00"]
        #[inline(always)]
        pub fn data9_1(
            self,
        ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, FmPlEcc_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x1ff,1,0,u16,u16,FmPlEcc_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FmPlEcc {
        #[inline(always)]
        fn default() -> FmPlEcc {
            <crate::RegValueT<FmPlEcc_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmMemData_SPEC;
    impl crate::sealed::RegSpec for FmMemData_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro memory sense amplifier data"]
    pub type FmMemData = crate::RegValueT<FmMemData_SPEC>;

    impl FmMemData {
        #[doc = "Sense amplifier and column multiplexer structure Bytes. The read data is dependent on FM_CTL.IF_SEL\n- IF_SEL is 0: data as specified by the R interface address; If accessed when IF_SEL=0, the data read is not valid.\n- IF_SEL is 1: data as specified by FM_MEM_ADDR and the offset of the accessed FM_MEM_DATA register.\n\nFour FM data out Bytes.\nEach access is a full FM core read through C-BUS.\nThe row address is given by the FM_ADDRESS register, the word and column addresses are driven by c_addr bus."]
        #[inline(always)]
        pub fn data32(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FmMemData_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                FmMemData_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for FmMemData {
        #[inline(always)]
        fn default() -> FmMemData {
            <crate::RegValueT<FmMemData_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmMemEcc_SPEC;
    impl crate::sealed::RegSpec for FmMemEcc_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro memory sense amplifier ECC."]
    pub type FmMemEcc = crate::RegValueT<FmMemEcc_SPEC>;

    impl FmMemEcc {
        #[doc = "Sense amplifier ECC Bits.  FM_CTL.IF_SEL must be 1.\nFM ECC data.\nEach access is a full FM core read through C-BUS.\nThe row address is given by the FM_ADDRESS register, the word and column addresses are driven by c_addr bus."]
        #[inline(always)]
        pub fn ecc_parity(
            self,
        ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, FmMemEcc_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,FmMemEcc_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FmMemEcc {
        #[inline(always)]
        fn default() -> FmMemEcc {
            <crate::RegValueT<FmMemEcc_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
