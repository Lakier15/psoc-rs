/*
(c) 2016-2026, Infineon Technologies AG or an affiliate of Infineon Technologies AG.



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
#[doc = r"Flash controller"]
unsafe impl ::core::marker::Send for super::Flashc {}
unsafe impl ::core::marker::Sync for super::Flashc {}
impl super::Flashc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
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

    #[doc = "Flash power control"]
    #[inline(always)]
    pub const fn flash_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::FlashPwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FlashPwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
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
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "ECC control"]
    #[inline(always)]
    pub const fn ecc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::EccCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(672usize),
            )
        }
    }

    #[doc = "eCT Flash SRAM ECC control 0"]
    #[inline(always)]
    pub const fn fm_sram_ecc_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::FmSramEccCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FmSramEccCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(688usize),
            )
        }
    }

    #[doc = "eCT Flash SRAM ECC control 1"]
    #[inline(always)]
    pub const fn fm_sram_ecc_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::FmSramEccCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FmSramEccCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(692usize),
            )
        }
    }

    #[doc = "eCT Flash SRAM ECC control 2"]
    #[inline(always)]
    pub const fn fm_sram_ecc_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::FmSramEccCtl2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FmSramEccCtl2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(696usize),
            )
        }
    }

    #[doc = "eCT Flash SRAM ECC control 3"]
    #[inline(always)]
    pub const fn fm_sram_ecc_ctl3(
        &self,
    ) -> &'static crate::common::Reg<self::FmSramEccCtl3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::FmSramEccCtl3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(700usize),
            )
        }
    }

    #[doc = "CM0+ cache control"]
    #[inline(always)]
    pub const fn cm0_ca_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0CaCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0CaCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1024usize),
            )
        }
    }

    #[doc = "CM0+ cache control"]
    #[inline(always)]
    pub const fn cm0_ca_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0CaCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0CaCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1028usize),
            )
        }
    }

    #[doc = "CM0+ cache control"]
    #[inline(always)]
    pub const fn cm0_ca_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0CaCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0CaCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1032usize),
            )
        }
    }

    #[doc = "CM0+ cache status 0"]
    #[inline(always)]
    pub const fn cm0_ca_status0(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0CaStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0CaStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1088usize),
            )
        }
    }

    #[doc = "CM0+ cache status 1"]
    #[inline(always)]
    pub const fn cm0_ca_status1(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0CaStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0CaStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1092usize),
            )
        }
    }

    #[doc = "CM0+ cache status 2"]
    #[inline(always)]
    pub const fn cm0_ca_status2(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0CaStatus2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0CaStatus2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1096usize),
            )
        }
    }

    #[doc = "CM0+ interface status"]
    #[inline(always)]
    pub const fn cm0_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Status_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0Status_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1120usize),
            )
        }
    }

    #[doc = "CM4 cache control"]
    #[inline(always)]
    pub const fn cm4_ca_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4CaCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4CaCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1152usize),
            )
        }
    }

    #[doc = "CM4 cache control"]
    #[inline(always)]
    pub const fn cm4_ca_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4CaCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4CaCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1156usize),
            )
        }
    }

    #[doc = "CM4 cache control"]
    #[inline(always)]
    pub const fn cm4_ca_ctl2(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4CaCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4CaCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1160usize),
            )
        }
    }

    #[doc = "CM4 cache status 0"]
    #[inline(always)]
    pub const fn cm4_ca_status0(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4CaStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4CaStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1216usize),
            )
        }
    }

    #[doc = "CM4 cache status 1"]
    #[inline(always)]
    pub const fn cm4_ca_status1(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4CaStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4CaStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1220usize),
            )
        }
    }

    #[doc = "CM4 cache status 2"]
    #[inline(always)]
    pub const fn cm4_ca_status2(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4CaStatus2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4CaStatus2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(1224usize),
            )
        }
    }

    #[doc = "CM4 interface status"]
    #[inline(always)]
    pub const fn cm4_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Status_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4Status_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1248usize),
            )
        }
    }

    #[doc = "Cryptography buffer control"]
    #[inline(always)]
    pub const fn crypto_buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::CryptoBuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CryptoBuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1280usize),
            )
        }
    }

    #[doc = "Datawire 0 buffer control"]
    #[inline(always)]
    pub const fn dw0_buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Dw0BuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Dw0BuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1408usize),
            )
        }
    }

    #[doc = "Datawire 1 buffer control"]
    #[inline(always)]
    pub const fn dw1_buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Dw1BuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Dw1BuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1536usize),
            )
        }
    }

    #[doc = "DMA controller buffer control"]
    #[inline(always)]
    pub const fn dmac_buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::DmacBuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DmacBuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1664usize),
            )
        }
    }

    #[doc = "External master 0 buffer control"]
    #[inline(always)]
    pub const fn ext_ms0_buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExtMs0BuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExtMs0BuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1792usize),
            )
        }
    }

    #[doc = "External master 1 buffer control"]
    #[inline(always)]
    pub const fn ext_ms1_buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExtMs1BuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExtMs1BuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(1920usize),
            )
        }
    }

    #[doc = "Flash Macro Registers"]
    #[inline(always)]
    pub const fn fm_ctl(self) -> crate::flashc::FmCtl {
        unsafe { crate::flashc::_FmCtl::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(61440usize)) }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FlashCtl_SPEC;
impl crate::sealed::RegSpec for FlashCtl_SPEC {
    type DataType = u32;
}

#[doc = "Control"]
pub type FlashCtl = crate::RegValueT<FlashCtl_SPEC>;

impl FlashCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn main_ws(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn main_map(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, FlashCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn work_map(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, FlashCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn main_bank_mode(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn work_bank_mode(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn main_ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn main_ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn main_err_silent(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn work_ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn work_ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn work_err_silent(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, FlashCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,FlashCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for FlashCtl {
    #[inline(always)]
    fn default() -> FlashCtl {
        <crate::RegValueT<FlashCtl_SPEC> as RegisterValue<_>>::new(1114112)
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
    #[doc = "Enables power to the flash memory"]
    #[inline(always)]
    pub fn enable(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FlashPwrCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,FlashPwrCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enables HV power to the flash memory"]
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
pub struct FlashCmd_SPEC;
impl crate::sealed::RegSpec for FlashCmd_SPEC {
    type DataType = u32;
}

#[doc = "Command"]
pub type FlashCmd = crate::RegValueT<FlashCmd_SPEC>;

impl FlashCmd {
    #[doc = "Invalidation of ALL caches (for CM0+ and CM4) and ALL buffers. SW writes a \'1\' to clear the caches. HW sets this field to \'0\' when the operation is completed. The operation takes a maximum of three clock cycles on the slowest of the clk_slow and clk_fast clocks. The caches\' LRU structures are also reset to their default state."]
    #[inline(always)]
    pub fn inv(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FlashCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, FlashCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Invalidation of ALL buffers (does not invalidate the caches). SW writes a \'1\' to clear the buffers. HW sets this field to \'0\' when the operation is completed. The operation takes a maximum of three clock cycles on the slowest of the clk_slow and clk_fast clocks.\n\nNote: the caches only capture FLASH macro main array data. Therefore, invalidating just the buffers (BUFF_INV) does not invalidate captures main array data in the caches."]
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
pub struct EccCtl_SPEC;
impl crate::sealed::RegSpec for EccCtl_SPEC {
    type DataType = u32;
}

#[doc = "ECC control"]
pub type EccCtl = crate::RegValueT<EccCtl_SPEC>;

impl EccCtl {
    #[doc = "Specifies the word address where an error will be injected.\n- For cache SRAM ECC, the word address WORD_ADDR\\[23:0\\] is device address A\\[25:2\\]. On a FLASH macro refill to this word address and when the corresponding CM0/4_CA_CTL.RAM_ECC_INJ_EN bit is \'1\', the parity (PARITY\\[6:0\\]) is injected and stored in the cache.\n- For FLASH main interface ECC, the word address WORD_ADDR\\[23:0\\] is device address A\\[26:3\\]. On a FLASH main interface read and when FLASH_CTL.MAIN_ECC_INJ_EN bit is \'1\', the parity (PARITY\\[7:0\\]) replaces the FLASH macro parity (FLASH main interface read path is manipulated).\n- For FLASH work interface ECC, the word address WORD_ADDR\\[23:0\\] is device address A\\[25:2\\]. On a FLASH work interface read and when FLASH_CTL.WORK_ECC_INJ_EN bit is \'1\', the parity (PARITY\\[6:0\\]) replaces the FLASH macro parity (FLASH work interface read path is manipulated)."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, EccCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECC parity to use for ECC error injection at address WORD_ADDR. \n- For cache SRAM ECC, the 7-bit parity PARITY\\[6:0\\] is for a 32-bit word.\n- For FLASH main interface ECC, the 8-bit parity PARITY\\[7:0\\] is for a 64-bit word.\n- For FLASH work interface ECC, the 7-bit parity PARITY\\[6:0\\] is for a 32-bit word."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccCtl {
    #[inline(always)]
    fn default() -> EccCtl {
        <crate::RegValueT<EccCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FmSramEccCtl0_SPEC;
impl crate::sealed::RegSpec for FmSramEccCtl0_SPEC {
    type DataType = u32;
}

#[doc = "eCT Flash SRAM ECC control 0"]
pub type FmSramEccCtl0 = crate::RegValueT<FmSramEccCtl0_SPEC>;

impl FmSramEccCtl0 {
    #[doc = "32-bit data for ECC error injection test of eCT Flash SRAM ECC logic."]
    #[inline(always)]
    pub fn ecc_inj_data(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FmSramEccCtl0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FmSramEccCtl0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FmSramEccCtl0 {
    #[inline(always)]
    fn default() -> FmSramEccCtl0 {
        <crate::RegValueT<FmSramEccCtl0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FmSramEccCtl1_SPEC;
impl crate::sealed::RegSpec for FmSramEccCtl1_SPEC {
    type DataType = u32;
}

#[doc = "eCT Flash SRAM ECC control 1"]
pub type FmSramEccCtl1 = crate::RegValueT<FmSramEccCtl1_SPEC>;

impl FmSramEccCtl1 {
    #[doc = "7-bit parity for ECC error injection test of eCT Flash SRAM ECC logic."]
    #[inline(always)]
    pub fn ecc_inj_parity(
        self,
    ) -> crate::common::RegisterField<0, 0x7f, 1, 0, u8, u8, FmSramEccCtl1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7f,1,0,u8,u8,FmSramEccCtl1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for FmSramEccCtl1 {
    #[inline(always)]
    fn default() -> FmSramEccCtl1 {
        <crate::RegValueT<FmSramEccCtl1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FmSramEccCtl2_SPEC;
impl crate::sealed::RegSpec for FmSramEccCtl2_SPEC {
    type DataType = u32;
}

#[doc = "eCT Flash SRAM ECC control 2"]
pub type FmSramEccCtl2 = crate::RegValueT<FmSramEccCtl2_SPEC>;

impl FmSramEccCtl2 {
    #[doc = "32-bit corrected data output of the ECC syndrome logic."]
    #[inline(always)]
    pub fn corrected_data(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FmSramEccCtl2_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FmSramEccCtl2_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FmSramEccCtl2 {
    #[inline(always)]
    fn default() -> FmSramEccCtl2 {
        <crate::RegValueT<FmSramEccCtl2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FmSramEccCtl3_SPEC;
impl crate::sealed::RegSpec for FmSramEccCtl3_SPEC {
    type DataType = u32;
}

#[doc = "eCT Flash SRAM ECC control 3"]
pub type FmSramEccCtl3 = crate::RegValueT<FmSramEccCtl3_SPEC>;

impl FmSramEccCtl3 {
    #[doc = "ECC generation/check enable for eCT Flash SRAM memory."]
    #[inline(always)]
    pub fn ecc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, FmSramEccCtl3_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,FmSramEccCtl3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "eCT Flash SRAM ECC error injection test enable. Follow the steps below for ECC logic test:\n1. Write corrupted or uncorrupted 39-bit data to FM_SRAM_ECC_CTL0/1 registers.\n2. Set the ECC_INJ_EN bit to \'1\'.\n3. Confirm that the bit ECC_TEST_FAIL is \'0\'. If this is not the case, start over at item 1 because the eCT Flash was not idle.\n4. Check the corrected data in FM_SRAM_ECC_CTL2.\n5. Confirm that fault was reported to fault structure, and check syndrome (only applicable if\ncorrupted data was written in step 1).\n6. If not finished, start over at 1 with different data."]
    #[inline(always)]
    pub fn ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, FmSramEccCtl3_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,FmSramEccCtl3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Status of ECC test.\n1 : ECC test failed because eCT Flash macro is busy and using the SRAM.\n0: ECC was performed."]
    #[inline(always)]
    pub fn ecc_test_fail(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, FmSramEccCtl3_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,FmSramEccCtl3_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for FmSramEccCtl3 {
    #[inline(always)]
    fn default() -> FmSramEccCtl3 {
        <crate::RegValueT<FmSramEccCtl3_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0CaCtl0_SPEC;
impl crate::sealed::RegSpec for Cm0CaCtl0_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ cache control"]
pub type Cm0CaCtl0 = crate::RegValueT<Cm0CaCtl0_SPEC>;

impl Cm0CaCtl0 {
    #[doc = "Enable ECC checking for cache accesses:\n0: Disabled.\n1: Enabled."]
    #[inline(always)]
    pub fn ram_ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm0CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Cm0CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable error injection for cache.\nWhen \'1\', the parity (ECC_CTL.PARITY\\[6:0\\]) is used when a refill is done from the FLASH macro to the ECC_CTL.WORD_ADDR\\[23:0\\] word address."]
    #[inline(always)]
    pub fn ram_ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm0CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Cm0CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the cache way for which cache information is provided in CM0_CA_STATUS0/1/2."]
    #[inline(always)]
    pub fn way(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Cm0CaCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,Cm0CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the cache set for which cache information is provided in CM0_CA_STATUS0/1/2."]
    #[inline(always)]
    pub fn set_addr(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Cm0CaCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,Cm0CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Prefetch enable:\n0: Disabled.\n1: Enabled.\n\nPrefetching requires the cache to be enabled; i.e. ENABLED is \'1\'."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, Cm0CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,Cm0CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Cache enable:\n0: Disabled. The cache tag valid bits are reset to \'0\'s and the cache LRU information is set to \'1\'s (making way 0 the LRU way and way 3 the MRU way).\n1: Enabled."]
    #[inline(always)]
    pub fn ca_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0CaCtl0 {
    #[inline(always)]
    fn default() -> Cm0CaCtl0 {
        <crate::RegValueT<Cm0CaCtl0_SPEC> as RegisterValue<_>>::new(3221225473)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0CaCtl1_SPEC;
impl crate::sealed::RegSpec for Cm0CaCtl1_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ cache control"]
pub type Cm0CaCtl1 = crate::RegValueT<Cm0CaCtl1_SPEC>;

impl Cm0CaCtl1 {
    #[doc = "Specifies power mode for CM0 cache.\nThe following sequnece should be followed for turning OFF/ON the cache SRAM.\nTurn OFF sequence:\na) Write CM0_CA_CTL0 to disable cache.\nb) Write CM0_CA_CTL1 to turn OFF cache SRAM.\nTurn ON sequence:\na) Write CM0_CA_CTL1 to turn ON cache SRAM.\nb) Delay to allow power up of cache SRAM. Delay should be at a minimum of CM0_CA_CTL2.PWRUP_DELAY CLK_SLOW clock cycles.\nc) Write CM0_CA_CTL0 to enable cache."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        cm0_ca_ctl1::PwrMode,
        cm0_ca_ctl1::PwrMode,
        Cm0CaCtl1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            cm0_ca_ctl1::PwrMode,
            cm0_ca_ctl1::PwrMode,
            Cm0CaCtl1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05.\n\nNote: Although the SW attribute for this field says \'\'R\', SW need to write the key 0x05fa in this field for this register write to happen. This is a built in protection provided to prevent accidental writes from SW."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cm0CaCtl1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cm0CaCtl1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0CaCtl1 {
    #[inline(always)]
    fn default() -> Cm0CaCtl1 {
        <crate::RegValueT<Cm0CaCtl1_SPEC> as RegisterValue<_>>::new(4194631683)
    }
}
pub mod cm0_ca_ctl1 {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "Power OFF the CM0 cache SRAM."]
        pub const OFF: Self = Self::new(0);

        #[doc = "Undefined"]
        pub const RSVD: Self = Self::new(1);

        #[doc = "Put CM0 cache SRAM in retained mode."]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "Enable/Turn ON the CM0 cache SRAM."]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0CaCtl2_SPEC;
impl crate::sealed::RegSpec for Cm0CaCtl2_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ cache control"]
pub type Cm0CaCtl2 = crate::RegValueT<Cm0CaCtl2_SPEC>;

impl Cm0CaCtl2 {
    #[doc = "Number clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn pwrup_delay(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0CaCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0CaCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0CaCtl2 {
    #[inline(always)]
    fn default() -> Cm0CaCtl2 {
        <crate::RegValueT<Cm0CaCtl2_SPEC> as RegisterValue<_>>::new(300)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0CaStatus0_SPEC;
impl crate::sealed::RegSpec for Cm0CaStatus0_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ cache status 0"]
pub type Cm0CaStatus0 = crate::RegValueT<Cm0CaStatus0_SPEC>;

impl Cm0CaStatus0 {
    #[doc = "Sixteen valid bits of the cache line specified by CM0_CA_CTL.WAY and CM0_CA_CTL.SET_ADDR."]
    #[inline(always)]
    pub fn valid32(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm0CaStatus0_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm0CaStatus0_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0CaStatus0 {
    #[inline(always)]
    fn default() -> Cm0CaStatus0 {
        <crate::RegValueT<Cm0CaStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0CaStatus1_SPEC;
impl crate::sealed::RegSpec for Cm0CaStatus1_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ cache status 1"]
pub type Cm0CaStatus1 = crate::RegValueT<Cm0CaStatus1_SPEC>;

impl Cm0CaStatus1 {
    #[doc = "Cache line address of the cache line specified by CM0_CA_CTL.WAY and CM0_CA_CTL.SET_ADDR."]
    #[inline(always)]
    pub fn tag(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm0CaStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm0CaStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0CaStatus1 {
    #[inline(always)]
    fn default() -> Cm0CaStatus1 {
        <crate::RegValueT<Cm0CaStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0CaStatus2_SPEC;
impl crate::sealed::RegSpec for Cm0CaStatus2_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ cache status 2"]
pub type Cm0CaStatus2 = crate::RegValueT<Cm0CaStatus2_SPEC>;

impl Cm0CaStatus2 {
    #[doc = "Six bit LRU representation of the cache set specified by CM0_CA_CTL.SET_ADDR. The encoding of the field is as follows (\'X_LRU_Y\' indicates that way X is Less Recently Used than way Y):\nBit 5: 0_LRU_1: way 0 less recently used than way 1.\nBit 4: 0_LRU_2.\nBit 3: 0_LRU_3.\nBit 2: 1_LRU_2.\nBit 1: 1_LRU_3.\nBit 0: 2_LRU_3."]
    #[inline(always)]
    pub fn lru(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Cm0CaStatus2_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Cm0CaStatus2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0CaStatus2 {
    #[inline(always)]
    fn default() -> Cm0CaStatus2 {
        <crate::RegValueT<Cm0CaStatus2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Status_SPEC;
impl crate::sealed::RegSpec for Cm0Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interface status"]
pub type Cm0Status = crate::RegValueT<Cm0Status_SPEC>;

impl Cm0Status {
    #[doc = "Specifies/registers the occurrence of a FLASH macro main interface internal error (typically the result of a read access while a program erase operation is ongoing) as a result of a CM0+ access (or debug access via SYS_AP/CM0_AP). \n\nSW clears this field to \'0\'. HW sets this field to \'1\' on a FLASH macro main interface internal error. Typically, SW reads this field after a code section to detect the occurrence of an error.\n\nNote: this field is independent of FLASH_CTL.MAIN_ERR_SILENT."]
    #[inline(always)]
    pub fn main_internal_err(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm0Status_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Cm0Status_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See CM0_STATUS.MAIN_INTERNAL_ERROR."]
    #[inline(always)]
    pub fn work_internal_err(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm0Status_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Cm0Status_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Status {
    #[inline(always)]
    fn default() -> Cm0Status {
        <crate::RegValueT<Cm0Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4CaCtl0_SPEC;
impl crate::sealed::RegSpec for Cm4CaCtl0_SPEC {
    type DataType = u32;
}

#[doc = "CM4 cache control"]
pub type Cm4CaCtl0 = crate::RegValueT<Cm4CaCtl0_SPEC>;

impl Cm4CaCtl0 {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn ram_ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm4CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Cm4CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ram_ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm4CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Cm4CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the cache way for which cache information is provided in CM4_CA_STATUS0/1/2."]
    #[inline(always)]
    pub fn way(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Cm4CaCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,Cm4CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the cache set for which cache information is provided in CM4_CA_STATUS0/1/2."]
    #[inline(always)]
    pub fn set_addr(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, Cm4CaCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,Cm4CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Prefetch enable:\n0: Disabled.\n1: Enabled.\n\nPrefetching requires the cache to be enabled; i.e. ENABLED is \'1\'."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, Cm4CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,Cm4CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Cache enable:\n0: Disabled. The cache tag valid bits are reset to \'0\'s and the cache LRU information is set to \'1\'s (making way 0 the LRU way and way 3 the MRU way).\n1: Enabled."]
    #[inline(always)]
    pub fn ca_en(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4CaCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4CaCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4CaCtl0 {
    #[inline(always)]
    fn default() -> Cm4CaCtl0 {
        <crate::RegValueT<Cm4CaCtl0_SPEC> as RegisterValue<_>>::new(3221225473)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4CaCtl1_SPEC;
impl crate::sealed::RegSpec for Cm4CaCtl1_SPEC {
    type DataType = u32;
}

#[doc = "CM4 cache control"]
pub type Cm4CaCtl1 = crate::RegValueT<Cm4CaCtl1_SPEC>;

impl Cm4CaCtl1 {
    #[doc = "Specifies power mode for CM4 cache.\nThe following sequnece should be followed for truning OFF/ON the cache SRAM.\nTurn OFF sequence:\na) Write CM4_CA_CTL0 to disable cache.\nb) Write CM4_CA_CTL1 to turn OFF cache SRAM.\nTurn ON sequence:\na) Write CM4_CA_CTL1 to turn ON cache SRAM.\nb) Delay to allow power up of cache SRAM. Delay should be at a minimum of CM4_CA_CTL2.PWRUP_DELAY CLK_SLOW clock cycles.\nc) Write CM4_CA_CTL0 to enable cache."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        cm4_ca_ctl1::PwrMode,
        cm4_ca_ctl1::PwrMode,
        Cm4CaCtl1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            cm4_ca_ctl1::PwrMode,
            cm4_ca_ctl1::PwrMode,
            Cm4CaCtl1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05.\n\nNote: Although the SW attribute for this field says \'\'R\', SW need to write the key 0x05fa in this field for this register write to happen. This is a built in protection provided to prevent accidental writes from SW."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cm4CaCtl1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cm4CaCtl1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4CaCtl1 {
    #[inline(always)]
    fn default() -> Cm4CaCtl1 {
        <crate::RegValueT<Cm4CaCtl1_SPEC> as RegisterValue<_>>::new(4194631683)
    }
}
pub mod cm4_ca_ctl1 {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "See CM0_CA_CTL1"]
        pub const OFF: Self = Self::new(0);

        #[doc = "Undefined"]
        pub const RSVD: Self = Self::new(1);

        #[doc = "See CM0_CA_CTL1"]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "See CM0_CA_CTL1"]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4CaCtl2_SPEC;
impl crate::sealed::RegSpec for Cm4CaCtl2_SPEC {
    type DataType = u32;
}

#[doc = "CM4 cache control"]
pub type Cm4CaCtl2 = crate::RegValueT<Cm4CaCtl2_SPEC>;

impl Cm4CaCtl2 {
    #[doc = "Number clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn pwrup_delay(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4CaCtl2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4CaCtl2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4CaCtl2 {
    #[inline(always)]
    fn default() -> Cm4CaCtl2 {
        <crate::RegValueT<Cm4CaCtl2_SPEC> as RegisterValue<_>>::new(300)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4CaStatus0_SPEC;
impl crate::sealed::RegSpec for Cm4CaStatus0_SPEC {
    type DataType = u32;
}

#[doc = "CM4 cache status 0"]
pub type Cm4CaStatus0 = crate::RegValueT<Cm4CaStatus0_SPEC>;

impl Cm4CaStatus0 {
    #[doc = "See CM0_CA_STATUS0."]
    #[inline(always)]
    pub fn valid32(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm4CaStatus0_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm4CaStatus0_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm4CaStatus0 {
    #[inline(always)]
    fn default() -> Cm4CaStatus0 {
        <crate::RegValueT<Cm4CaStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4CaStatus1_SPEC;
impl crate::sealed::RegSpec for Cm4CaStatus1_SPEC {
    type DataType = u32;
}

#[doc = "CM4 cache status 1"]
pub type Cm4CaStatus1 = crate::RegValueT<Cm4CaStatus1_SPEC>;

impl Cm4CaStatus1 {
    #[doc = "See CM0_CA_STATUS1."]
    #[inline(always)]
    pub fn tag(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        Cm4CaStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm4CaStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm4CaStatus1 {
    #[inline(always)]
    fn default() -> Cm4CaStatus1 {
        <crate::RegValueT<Cm4CaStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4CaStatus2_SPEC;
impl crate::sealed::RegSpec for Cm4CaStatus2_SPEC {
    type DataType = u32;
}

#[doc = "CM4 cache status 2"]
pub type Cm4CaStatus2 = crate::RegValueT<Cm4CaStatus2_SPEC>;

impl Cm4CaStatus2 {
    #[doc = "See CM0_CA_STATUS2."]
    #[inline(always)]
    pub fn lru(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Cm4CaStatus2_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Cm4CaStatus2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4CaStatus2 {
    #[inline(always)]
    fn default() -> Cm4CaStatus2 {
        <crate::RegValueT<Cm4CaStatus2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Status_SPEC;
impl crate::sealed::RegSpec for Cm4Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interface status"]
pub type Cm4Status = crate::RegValueT<Cm4Status_SPEC>;

impl Cm4Status {
    #[doc = "Specifies/registers the occurrence of a FLASH macro main interface internal error (typically the result of a read access while a program erase operation is ongoing) as a result of a CM4 access (or debug access via SYS_AP/CM4_AP). \n\nSW clears this field to \'0\'. HW sets this field to \'1\' on a FLASH macro main interface internal error. Typically, SW reads this field after a code section to detect the occurrence of an error.\n\nNote: this field is independent of FLASH_CTL.MAIN_ERR_SILENT."]
    #[inline(always)]
    pub fn main_internal_err(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm4Status_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Cm4Status_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See CM4_STATUS.MAIN_INTERNAL_ERROR."]
    #[inline(always)]
    pub fn work_internal_err(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm4Status_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Cm4Status_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Status {
    #[inline(always)]
    fn default() -> Cm4Status {
        <crate::RegValueT<Cm4Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CryptoBuffCtl_SPEC;
impl crate::sealed::RegSpec for CryptoBuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "Cryptography buffer control"]
pub type CryptoBuffCtl = crate::RegValueT<CryptoBuffCtl_SPEC>;

impl CryptoBuffCtl {
    #[doc = "Prefetch enable:\n0: Disabled.\n1: Enabled.\nA prefetch will be done when there is read \'hit\' on the last 32-bit word of the buffer.\nFor eCT work Flash, prefetch will not be done."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, CryptoBuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,CryptoBuffCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CryptoBuffCtl {
    #[inline(always)]
    fn default() -> CryptoBuffCtl {
        <crate::RegValueT<CryptoBuffCtl_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dw0BuffCtl_SPEC;
impl crate::sealed::RegSpec for Dw0BuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "Datawire 0 buffer control"]
pub type Dw0BuffCtl = crate::RegValueT<Dw0BuffCtl_SPEC>;

impl Dw0BuffCtl {
    #[doc = "See CRYPTO_BUFF_CTL."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, Dw0BuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,Dw0BuffCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Dw0BuffCtl {
    #[inline(always)]
    fn default() -> Dw0BuffCtl {
        <crate::RegValueT<Dw0BuffCtl_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dw1BuffCtl_SPEC;
impl crate::sealed::RegSpec for Dw1BuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "Datawire 1 buffer control"]
pub type Dw1BuffCtl = crate::RegValueT<Dw1BuffCtl_SPEC>;

impl Dw1BuffCtl {
    #[doc = "See CRYPTO_BUFF_CTL."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, Dw1BuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,Dw1BuffCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Dw1BuffCtl {
    #[inline(always)]
    fn default() -> Dw1BuffCtl {
        <crate::RegValueT<Dw1BuffCtl_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmacBuffCtl_SPEC;
impl crate::sealed::RegSpec for DmacBuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "DMA controller buffer control"]
pub type DmacBuffCtl = crate::RegValueT<DmacBuffCtl_SPEC>;

impl DmacBuffCtl {
    #[doc = "See CRYPTO_BUFF_CTL."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, DmacBuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,DmacBuffCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DmacBuffCtl {
    #[inline(always)]
    fn default() -> DmacBuffCtl {
        <crate::RegValueT<DmacBuffCtl_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExtMs0BuffCtl_SPEC;
impl crate::sealed::RegSpec for ExtMs0BuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "External master 0 buffer control"]
pub type ExtMs0BuffCtl = crate::RegValueT<ExtMs0BuffCtl_SPEC>;

impl ExtMs0BuffCtl {
    #[doc = "See CRYPTO_BUFF_CTL."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ExtMs0BuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ExtMs0BuffCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExtMs0BuffCtl {
    #[inline(always)]
    fn default() -> ExtMs0BuffCtl {
        <crate::RegValueT<ExtMs0BuffCtl_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExtMs1BuffCtl_SPEC;
impl crate::sealed::RegSpec for ExtMs1BuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "External master 1 buffer control"]
pub type ExtMs1BuffCtl = crate::RegValueT<ExtMs1BuffCtl_SPEC>;

impl ExtMs1BuffCtl {
    #[doc = "See CRYPTO_BUFF_CTL."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ExtMs1BuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,ExtMs1BuffCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExtMs1BuffCtl {
    #[inline(always)]
    fn default() -> ExtMs1BuffCtl {
        <crate::RegValueT<ExtMs1BuffCtl_SPEC> as RegisterValue<_>>::new(1073741824)
    }
}

#[doc = "Flash Macro Registers"]
#[non_exhaustive]
pub struct _FmCtl;

#[doc = "Flash Macro Registers"]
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

    #[doc = "Flash macro control"]
    #[inline(always)]
    pub const fn fm_ctl(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::FmCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::FmCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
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
                self._svd2pac_as_ptr().add(4usize),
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
                self._svd2pac_as_ptr().add(8usize),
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
                self._svd2pac_as_ptr().add(12usize),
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
                self._svd2pac_as_ptr().add(16usize),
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
                self._svd2pac_as_ptr().add(20usize),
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
                self._svd2pac_as_ptr().add(24usize),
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
                self._svd2pac_as_ptr().add(28usize),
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
                self._svd2pac_as_ptr().add(40usize),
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
                self._svd2pac_as_ptr().add(52usize),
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
                self._svd2pac_as_ptr().add(56usize),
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
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }

    #[doc = "Interrupt"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<fm_ctl::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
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
                self._svd2pac_as_ptr().add(68usize),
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
                self._svd2pac_as_ptr().add(72usize),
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
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "Cal control BG LO trim bits"]
    #[inline(always)]
    pub const fn cal_ctl0(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Cal control BG HI trim bits"]
    #[inline(always)]
    pub const fn cal_ctl1(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "Cal control BG LO&HI trim bits"]
    #[inline(always)]
    pub const fn cal_ctl2(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Cal control osc trim bits, idac, sdac, itim"]
    #[inline(always)]
    pub const fn cal_ctl3(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(92usize),
            )
        }
    }

    #[doc = "Cal Control Vlim, SA, fdiv, reg_act"]
    #[inline(always)]
    pub const fn cal_ctl4(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "Cal control"]
    #[inline(always)]
    pub const fn cal_ctl5(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "SA trim LP/ULP"]
    #[inline(always)]
    pub const fn cal_ctl6(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "Cal control"]
    #[inline(always)]
    pub const fn cal_ctl7(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::CalCtl7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::CalCtl7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "Redundancy Control normal sectors 0,1"]
    #[inline(always)]
    pub const fn red_ctl01(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RedCtl01_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RedCtl01_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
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
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Redundancy Control normal sectors 4,5"]
    #[inline(always)]
    pub const fn red_ctl45(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RedCtl45_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RedCtl45_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
            )
        }
    }

    #[doc = "Redundancy Control normal sectors 6,7"]
    #[inline(always)]
    pub const fn red_ctl67(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RedCtl67_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RedCtl67_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(140usize),
            )
        }
    }

    #[doc = "Redundancy Control special sectors 0,1"]
    #[inline(always)]
    pub const fn red_ctl_sm01(
        &self,
    ) -> &'static crate::common::Reg<fm_ctl::RedCtlSm01_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<fm_ctl::RedCtlSm01_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(144usize),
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
                self._svd2pac_as_ptr().add(152usize),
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
                self._svd2pac_as_ptr().add(160usize),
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
                self._svd2pac_as_ptr().add(164usize),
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
                self._svd2pac_as_ptr().add(168usize),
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
                self._svd2pac_as_ptr().add(172usize),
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
                self._svd2pac_as_ptr().add(2044usize),
            )
        }
    }

    #[doc = "Flash macro Page Latches data"]
    #[inline(always)]
    pub const fn fm_pl_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<fm_ctl::FmPlData_SPEC, crate::common::RW>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }

    #[doc = "Flash macro memory sense amplifier and column decoder data"]
    #[inline(always)]
    pub const fn fm_mem_data(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<fm_ctl::FmMemData_SPEC, crate::common::R>,
        256,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xc00usize))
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
    pub struct FmCtl_SPEC;
    impl crate::sealed::RegSpec for FmCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro control"]
    pub type FmCtl = crate::RegValueT<FmCtl_SPEC>;

    impl FmCtl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn fm_mode(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, FmCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,FmCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn fm_seq(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, FmCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,FmCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn daa_mux_sel(
            self,
        ) -> crate::common::RegisterField<16, 0x7f, 1, 0, u8, u8, FmCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7f,1,0,u8,u8,FmCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn if_sel(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, FmCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,FmCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: normal mode\n1: Fm Write Enable\nSet to enable flash writes. Note: IF_SEL and WR_EN cannot be changed at the same time"]
        #[inline(always)]
        pub fn wr_en(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, FmCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,FmCtl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for FmCtl {
        #[inline(always)]
        fn default() -> FmCtl {
            <crate::RegValueT<FmCtl_SPEC> as RegisterValue<_>>::new(0)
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
        pub fn timer_enabled(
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

        #[doc = "Indicates a bulk, sector erase, program has been requested when axa=1\n0: no error\n1: illegal HV operation error"]
        #[inline(always)]
        pub fn illegal_hvop(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "After FM power up indicates the analog blocks currents are boosted to faster reach their functional state.. \nUsed in the testchip boot only as an \'FM READY\' flag.  \n0: turbo mode \n1: normal mode"]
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
        pub fn timer_status(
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

        #[doc = "0\': FM not busy \n1: FM BUSY : R_GRANT is 0 as result of a busy request from FM ready, or from HV operations."]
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

        #[doc = "Internal memory core max data out size \n(number of data out bits per column):\n0: x128 bits\n1: x256 bits"]
        #[inline(always)]
        pub fn max_dout_width(
            self,
        ) -> crate::common::RegisterFieldBool<13, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<13,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "0:  Sector 0 does not contain special rows. The special rows are located in separate special sectors.\n1:  Sector 0 contains special rows"]
        #[inline(always)]
        pub fn sector0_sr(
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

        #[doc = "Auxiliary address field:\n0: regular flash memory.\n1: supervisory flash memory."]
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
        #[doc = "Number of rows (minus 1):\n0: 1 row\n1: 2 rows\n2: 3 rows\n...\n\'65535\': 65536 rows"]
        #[inline(always)]
        pub fn row_count(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of banks (minus 1):\n0: 1 bank\n1: 2 banks\n...\n\'255\': 256 banks"]
        #[inline(always)]
        pub fn bank_count(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of Bytes per word (log 2). A word is defined as the data that is read from the flash macro over the R interface with a single read access:\n0: 1 Byte\n1: 2 Bytes\n2: 4 Bytes\n...\n3: 128 Bytes\n\nThe currently planned flash macros have a word size of either 32-bit, 64-bit or 128-bit, resulting in WORD_SIZE_LOG2 settings of 2, 3 and 4 respectively."]
        #[inline(always)]
        pub fn word_size_log2(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, Geometry_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,Geometry_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Number of Bytes per page (log 2):\n0: 1 Byte\n1: 2 Bytes\n2: 4 Bytes\n...\n15: 32768 Bytes\n\nThe currently planned flash macros have a page size of either 256 Byte or 512 Byte, resulting in PAGE_SIZE_LOG2 settings of 8 and 9 respectively."]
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
            <crate::RegValueT<Geometry_SPEC> as RegisterValue<_>>::new(0)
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
            <crate::RegValueT<GeometrySupervisory_SPEC> as RegisterValue<_>>::new(0)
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
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trimming of common source line DAC."]
        #[inline(always)]
        pub fn csldac(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, AnaCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,AnaCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Flips amuxbusa and amuxbusb \n0: amuxbusa, amuxbusb\n1:  amuxbusb, amuxbusb"]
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
            <crate::RegValueT<AnaCtl0_SPEC> as RegisterValue<_>>::new(1024)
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

        #[doc = "Number of C interface wait cycles (on \'clk_c\') for a read from the high Voltage page latches.\nCommon for reading HV Page Latches and the DATA_COMP_RESULT bit"]
        #[inline(always)]
        pub fn wait_fm_hv_rd(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, WaitCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Number of C interface wait cycles (on \'clk_c\') for a write to the high Voltage page latches."]
        #[inline(always)]
        pub fn wait_fm_hv_wr(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, WaitCtl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00: Full CBUS MODE\n01: RWW\n10: RWW. R_GRANT is stalling r_bus for the whole program/erase duration"]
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

        #[doc = "0: Normal\n1: Test mode to enable Margin mode for 2 rows at a time"]
        #[inline(always)]
        pub fn drmm(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, WaitCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Normal\n1: Test mode to enable Master Bulk Access which allows both normal rows and redundant rows to be erased / programmed in one HV cycle (Bulk / Sector Erase and Sector Program)."]
        #[inline(always)]
        pub fn mba(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, WaitCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,WaitCtl_SPEC,crate::common::RW>::from_register(self,0)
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

        #[doc = "1\': Starts1 the HV automatic sequencing \nCleared by HW"]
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

        #[doc = "0: CSL lines driven by CSL_DAC\n1: CSL lines driven by VNEG_G"]
        #[inline(always)]
        pub fn pre_prog_csl(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, TimerCtl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,TimerCtl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Pump enable:\n0: disabled\n1: enabled (also requires FM_CTL.IF_SEL to be\'1\', this additional restriction is required to prevent non intentional clearing of the FM).\nSW sets this field to \'1\' to generate a single PE pulse. \nHW clears this field when timer is expired."]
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
        #[doc = "A write to this register generates the clock pulse for HV control registers (mpcon outputs)"]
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

    #[doc = "Cal control BG LO trim bits"]
    pub type CalCtl0 = crate::RegValueT<CalCtl0_SPEC>;

    impl CalCtl0 {
        #[doc = "LO Bandgap Voltage Temperature Compensation trim control."]
        #[inline(always)]
        pub fn vct_trim_lo_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LO Temperature compensated trim DAC. To control Vcstat slope for Vpos."]
        #[inline(always)]
        pub fn cdac_lo_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LO Bandgap Voltage trim control."]
        #[inline(always)]
        pub fn vbg_trim_lo_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LO Bandgap Voltage Temperature Compensation trim control"]
        #[inline(always)]
        pub fn vbg_tc_trim_lo_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x7, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x7,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LO Bandgap Current Temperature Compensation trim control"]
        #[inline(always)]
        pub fn icref_tc_trim_lo_hv(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, CalCtl0_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Adds 100-150nA boost on IPREF_LO"]
        #[inline(always)]
        pub fn ipref_trima_lo_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl0 {
        #[inline(always)]
        fn default() -> CalCtl0 {
            <crate::RegValueT<CalCtl0_SPEC> as RegisterValue<_>>::new(233359)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl1_SPEC;
    impl crate::sealed::RegSpec for CalCtl1_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control BG HI trim bits"]
    pub type CalCtl1 = crate::RegValueT<CalCtl1_SPEC>;

    impl CalCtl1 {
        #[doc = "HI Bandgap Voltage Temperature Compensation trim control."]
        #[inline(always)]
        pub fn vct_trim_hi_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HI Temperature compensated trim DAC. To control Vcstat slope for Vpos."]
        #[inline(always)]
        pub fn cdac_hi_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HI Bandgap Voltage trim control."]
        #[inline(always)]
        pub fn vbg_trim_hi_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HI Bandgap Voltage Temperature Compensation trim control."]
        #[inline(always)]
        pub fn vbg_tc_trim_hi_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x7, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x7,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HI Bandgap Current Temperature Compensation trim control."]
        #[inline(always)]
        pub fn icref_tc_trim_hi_hv(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, CalCtl1_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Adds 100-150nA boost on IPREF_HI"]
        #[inline(always)]
        pub fn ipref_trima_hi_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl1 {
        #[inline(always)]
        fn default() -> CalCtl1 {
            <crate::RegValueT<CalCtl1_SPEC> as RegisterValue<_>>::new(233359)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl2_SPEC;
    impl crate::sealed::RegSpec for CalCtl2_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control BG LO&HI trim bits"]
    pub type CalCtl2 = crate::RegValueT<CalCtl2_SPEC>;

    impl CalCtl2 {
        #[doc = "LO Bandgap Current  trim control."]
        #[inline(always)]
        pub fn icref_trim_lo_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, CalCtl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x1f,1,0,u8,u8,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HI Bandgap Current  trim control."]
        #[inline(always)]
        pub fn icref_trim_hi_hv(
            self,
        ) -> crate::common::RegisterField<5, 0x1f, 1, 0, u8, u8, CalCtl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x1f,1,0,u8,u8,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "LO Bandgap IPTAT trim control."]
        #[inline(always)]
        pub fn ipref_trim_lo_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x1f, 1, 0, u8, u8, CalCtl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x1f,1,0,u8,u8,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "HI  Bandgap IPTAT trim control."]
        #[inline(always)]
        pub fn ipref_trim_hi_hv(
            self,
        ) -> crate::common::RegisterField<15, 0x1f, 1, 0, u8, u8, CalCtl2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x1f,1,0,u8,u8,CalCtl2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl2 {
        #[inline(always)]
        fn default() -> CalCtl2 {
            <crate::RegValueT<CalCtl2_SPEC> as RegisterValue<_>>::new(507408)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl3_SPEC;
    impl crate::sealed::RegSpec for CalCtl3_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control osc trim bits, idac, sdac, itim"]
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

        #[doc = "0: Oscillator High Frequency Range\n1: Oscillator Low Frequency range"]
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

        #[doc = "0: Increases the IPREF Tempco by subtracting ICREF from IPREF - IPREF internal will be 0.5uA\n1: Reduces the IPREF Tempco without subtracting ICREF from IPREF - IPREF internal will be 1uA"]
        #[inline(always)]
        pub fn ipref_tc_hv(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Voltage reference:\n0: internal bandgap reference\n1: external voltage reference"]
        #[inline(always)]
        pub fn vref_sel_hv(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Current reference:\n0: internal current reference\n1: external current reference"]
        #[inline(always)]
        pub fn iref_sel_hv(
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

        #[doc = "FDIV_TRIM_HV\\[1:0\\]: Assuming oscillator frequency of 8MHz in standby.\nFollowing are the clock frequencies seen by doubler\n00: F = 1MHz \n01: F = 0.5MHz \n10: F = 2MHz\n11: F = 4MHz"]
        #[inline(always)]
        pub fn fdiv_trim_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, CalCtl3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: vdd < 2.3V \n1: vdd >= 2.3V\n\'0\' setting can used for vdd > 2.3V also, but with a current penalty."]
        #[inline(always)]
        pub fn vddhi_hv(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Turbo pulse width trim (Typical)\n00: 40 us\n01: 20 us\n10: 15 us \n11: 8 us"]
        #[inline(always)]
        pub fn turbo_pulsew_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x3, 1, 0, u8, u8, CalCtl3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x3,1,0,u8,u8,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Normal (Automatic change over from HI to LO)\n1: Force enable LO Bandgap"]
        #[inline(always)]
        pub fn bglo_en_hv(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: Normal (Automatic change over from HI to LO)\n1: Force enable HI Bandgap \nWhen both BGLO_EN_HV and BGHI_EN_HV are HIGH, only BGHI output is used and turbo_hv_n pulse is active"]
        #[inline(always)]
        pub fn bghi_en_hv(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: The internal logic controls the CL isolation\n1: Forces CL bypass"]
        #[inline(always)]
        pub fn cl_iso_dis_hv(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, CalCtl3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,CalCtl3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "0: r_grant handshake disabled, r_grant always 1.\n1: r_grand handshake  enabled"]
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
            <crate::RegValueT<CalCtl3_SPEC> as RegisterValue<_>>::new(8196)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl4_SPEC;
    impl crate::sealed::RegSpec for CalCtl4_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal Control Vlim, SA, fdiv, reg_act"]
    pub type CalCtl4 = crate::RegValueT<CalCtl4_SPEC>;

    impl CalCtl4 {
        #[doc = "VLIM_TRIM\\[1:0\\]: \n00: V2 = 650mV\n01: V2 = 600mV\n10: V2 = 750mV\n11: V2 = 700mV"]
        #[inline(always)]
        pub fn vlim_trim_ulp_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference offset value. Refer to trim tables for details."]
        #[inline(always)]
        pub fn idac_ulp_hv(
            self,
        ) -> crate::common::RegisterField<2, 0xf, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0xf,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference temp slope. Refer to trim tables for details."]
        #[inline(always)]
        pub fn sdac_ulp_hv(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trimming of timing current"]
        #[inline(always)]
        pub fn itim_ulp_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00: Default : delay 1ns\n01: Delayed by 1.5us\n10: Delayed by 2.0us\n11: Delayed by 2.5us"]
        #[inline(always)]
        pub fn fm_ready_del_ulp_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x3, 1, 0, u8, u8, CalCtl4_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x3,1,0,u8,u8,CalCtl4_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare451_ulp_hv(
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

        #[doc = "0: VBST_S voltage for each sector to allow VBST level to be dropped to VCC during Erase in the selected sector, reducing coupling to GBL. \n1: VBST_S voltage for each sector stays at VBST level during Erase in the selected sector."]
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
            <crate::RegValueT<CalCtl4_SPEC> as RegisterValue<_>>::new(76512)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl5_SPEC;
    impl crate::sealed::RegSpec for CalCtl5_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control"]
    pub type CalCtl5 = crate::RegValueT<CalCtl5_SPEC>;

    impl CalCtl5 {
        #[doc = "VLIM_TRIM\\[1:0\\]: \n00: V2 = 650mV\n01: V2 = 600mV\n10: V2 = 750mV\n11: V2 = 700mV"]
        #[inline(always)]
        pub fn vlim_trim_lp_hv(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference offset value. Refer to trim tables for details."]
        #[inline(always)]
        pub fn idac_lp_hv(
            self,
        ) -> crate::common::RegisterField<2, 0xf, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0xf,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the sense current reference temp slope. Refer to trim tables for details."]
        #[inline(always)]
        pub fn sdac_lp_hv(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Trimming of timing current"]
        #[inline(always)]
        pub fn itim_lp_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x1f,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "00: Delayed by 1us\n01: Delayed by 1.5us\n10: Delayed by 2.0us\n11: Delayed by 2.5us"]
        #[inline(always)]
        pub fn fm_ready_del_lp_hv(
            self,
        ) -> crate::common::RegisterField<13, 0x3, 1, 0, u8, u8, CalCtl5_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x3,1,0,u8,u8,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare451_lp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, CalCtl5_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15,1,0,CalCtl5_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare52_hv(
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
            <crate::RegValueT<CalCtl5_SPEC> as RegisterValue<_>>::new(10976)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl6_SPEC;
    impl crate::sealed::RegSpec for CalCtl6_SPEC {
        type DataType = u32;
    }

    #[doc = "SA trim LP/ULP"]
    pub type CalCtl6 = crate::RegValueT<CalCtl6_SPEC>;

    impl CalCtl6 {
        #[doc = "clk_trk delay"]
        #[inline(always)]
        pub fn sa_ctl_trim_t1_ulp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CalCtl6_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T4_ULP_HV<2>= eqi (eq current trim)\nSA_CTL_TRIM_T4_ULP_HV<1:0> = eqc (eq cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t4_ulp_hv(
            self,
        ) -> crate::common::RegisterField<1, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<1,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T5_ULP_HV<2>= evi (integration current trim)\nSA_CTL_TRIM_T5_ULP_HV<1:0> = evc (integration cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t5_ulp_hv(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T6_ULP_HV<1>= eni (enable current trim)\nSA_CTL_TRIM_T6_ULP_HV<0> = ecn (enable cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t6_ulp_hv(
            self,
        ) -> crate::common::RegisterField<7, 0x3, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<7,0x3,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "saen3 pulse width trim (Current trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t8_ulp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, CalCtl6_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "clk_trk delay"]
        #[inline(always)]
        pub fn sa_ctl_trim_t1_lp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, CalCtl6_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T4_LP_HV<2>= eqi (eq current trim)\nSA_CTL_TRIM_T4_LP_HV<1:0> = eqc (eq cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t4_lp_hv(
            self,
        ) -> crate::common::RegisterField<11, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<11,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T5_LP_HV<2>= evi (integration current trim)\nSA_CTL_TRIM_T5_LP_HV<1:0> = evc (integration cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t5_lp_hv(
            self,
        ) -> crate::common::RegisterField<14, 0x7, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x7,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "SA_CTL_TRIM_T6_LP_HV<1>= eni (enable current trim)\nSA_CTL_TRIM_T6_LP_HV<0> = ecn (enable cap trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t6_lp_hv(
            self,
        ) -> crate::common::RegisterField<17, 0x3, 1, 0, u8, u8, CalCtl6_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<17,0x3,1,0,u8,u8,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "saen3 pulse width trim (Current trim)"]
        #[inline(always)]
        pub fn sa_ctl_trim_t8_lp_hv(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, CalCtl6_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,CalCtl6_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl6 {
        #[inline(always)]
        fn default() -> CalCtl6 {
            <crate::RegValueT<CalCtl6_SPEC> as RegisterValue<_>>::new(225151)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct CalCtl7_SPEC;
    impl crate::sealed::RegSpec for CalCtl7_SPEC {
        type DataType = u32;
    }

    #[doc = "Cal control"]
    pub type CalCtl7 = crate::RegValueT<CalCtl7_SPEC>;

    impl CalCtl7 {
        #[doc = "Clock frequency into the ersx8 shift register block \n00: Oscillator clock\n01: Oscillator clock / 2\n10: Oscillator clock / 4\n11: Oscillator clock"]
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

        #[doc = "0\': fm ready is enabled \n1: fm ready is disabled (fm_ready is always \'1\')"]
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

        #[doc = "0: Load common HV params during API HV operations depends on the HV_PARAMS_LOADED bit in RGRANT_DELAY_PRG register.\n1: All HV params are loaded during every API HV operation irrespective of HV_PARAMS_LOADED bit in the RGRANT_DELAY_PRG register."]
        #[inline(always)]
        pub fn disable_load_once_hv(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, CalCtl7_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare7_hv(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare7_ulp_hv(
            self,
        ) -> crate::common::RegisterField<10, 0x1f, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x1f,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn spare7_lp_hv(
            self,
        ) -> crate::common::RegisterField<15, 0x1f, 1, 0, u8, u8, CalCtl7_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x1f,1,0,u8,u8,CalCtl7_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for CalCtl7 {
        #[inline(always)]
        fn default() -> CalCtl7 {
            <crate::RegValueT<CalCtl7_SPEC> as RegisterValue<_>>::new(0)
        }
    }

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

        #[doc = "1: Redundancy Enable for Sector 0"]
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

        #[doc = "1: Redundancy Enable for Sector 1"]
        #[inline(always)]
        pub fn red_en_1(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, RedCtl01_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,RedCtl01_SPEC,crate::common::RW>::from_register(self,0)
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

        #[doc = "1: Redundancy Enable for Sector 2"]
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

        #[doc = "1: Redundancy Enable for Sector 3"]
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
    pub struct RedCtl45_SPEC;
    impl crate::sealed::RegSpec for RedCtl45_SPEC {
        type DataType = u32;
    }

    #[doc = "Redundancy Control normal sectors 4,5"]
    pub type RedCtl45 = crate::RegValueT<RedCtl45_SPEC>;

    impl RedCtl45 {
        #[doc = "Bad Row Pair Address for Sector 4"]
        #[inline(always)]
        pub fn red_addr_4(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RedCtl45_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,RedCtl45_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1: Redundancy Enable for Sector 4"]
        #[inline(always)]
        pub fn red_en_4(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RedCtl45_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RedCtl45_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bad Row Pair Address for Sector 5"]
        #[inline(always)]
        pub fn red_addr_5(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RedCtl45_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,RedCtl45_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1: Redundancy Enable for Sector 5"]
        #[inline(always)]
        pub fn red_en_5(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, RedCtl45_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,RedCtl45_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RedCtl45 {
        #[inline(always)]
        fn default() -> RedCtl45 {
            <crate::RegValueT<RedCtl45_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RedCtl67_SPEC;
    impl crate::sealed::RegSpec for RedCtl67_SPEC {
        type DataType = u32;
    }

    #[doc = "Redundancy Control normal sectors 6,7"]
    pub type RedCtl67 = crate::RegValueT<RedCtl67_SPEC>;

    impl RedCtl67 {
        #[doc = "Bad Row Pair Address for Sector 6"]
        #[inline(always)]
        pub fn red_addr_6(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RedCtl67_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,RedCtl67_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1: Redundancy Enable for Sector 6"]
        #[inline(always)]
        pub fn red_en_6(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RedCtl67_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RedCtl67_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bad Row Pair Address for Sector 7"]
        #[inline(always)]
        pub fn red_addr_7(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RedCtl67_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,RedCtl67_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "1: Redundancy Enable for Sector 7"]
        #[inline(always)]
        pub fn red_en_7(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, RedCtl67_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,RedCtl67_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RedCtl67 {
        #[inline(always)]
        fn default() -> RedCtl67 {
            <crate::RegValueT<RedCtl67_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RedCtlSm01_SPEC;
    impl crate::sealed::RegSpec for RedCtlSm01_SPEC {
        type DataType = u32;
    }

    #[doc = "Redundancy Control special sectors 0,1"]
    pub type RedCtlSm01 = crate::RegValueT<RedCtlSm01_SPEC>;

    impl RedCtlSm01 {
        #[doc = "Bad Row Pair Address for Special Sector 0"]
        #[inline(always)]
        pub fn red_addr_sm0(
            self,
        ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RedCtlSm01_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xff,1,0,u8,u8,RedCtlSm01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Redundancy Enable for Special Sector 0"]
        #[inline(always)]
        pub fn red_en_sm0(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, RedCtlSm01_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,RedCtlSm01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Bad Row Pair Address for Special Sector 1"]
        #[inline(always)]
        pub fn red_addr_sm1(
            self,
        ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RedCtlSm01_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xff,1,0,u8,u8,RedCtlSm01_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Redundancy Enable for Special Sector 1"]
        #[inline(always)]
        pub fn red_en_sm1(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, RedCtlSm01_SPEC, crate::common::RW>
        {
            crate::common::RegisterFieldBool::<24,1,0,RedCtlSm01_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for RedCtlSm01 {
        #[inline(always)]
        fn default() -> RedCtlSm01 {
            <crate::RegValueT<RedCtlSm01_SPEC> as RegisterValue<_>>::new(0)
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

        #[doc = "Frequency divider from clk_t  to create the 8MHz reference clock for R_grant delay\nThe value of this field is the integer result of \'clk_t frequency / 8\'.\nExample: for clk_t=100 this field is INT(100/8) =12.\nThis field is updated at runtime with the  \'SW_RGRANT_DELAY_CLK \' value from the HV parameters table"]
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

        #[doc = "0: HV Pulse common params not loaded\n1: HV Pulse common params  loaded: r-grant delays, r-grant scale, prescaler, timer values for seq1,seq2_pre, seq2_post, seq3"]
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
            <crate::RegValueT<RgrantDelayPrg_SPEC> as RegisterValue<_>>::new(16777216)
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
    pub struct PwSeq23_SPEC;
    impl crate::sealed::RegSpec for PwSeq23_SPEC {
        type DataType = u32;
    }

    #[doc = "HV Pulse Delay for seq2 post & seq3"]
    pub type PwSeq23 = crate::RegValueT<PwSeq23_SPEC>;

    impl PwSeq23 {
        #[doc = "Seq2 post  delay"]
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
    pub struct RgrantScaleErs_SPEC;
    impl crate::sealed::RegSpec for RgrantScaleErs_SPEC {
        type DataType = u32;
    }

    #[doc = "R-grant delay scale for erase"]
    pub type RgrantScaleErs = crate::RegValueT<RgrantScaleErs_SPEC>;

    impl RgrantScaleErs {
        #[doc = "ERASE: Scale for R_GRANT_DELAY on seq0-seq1 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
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

        #[doc = "ERASE: Scale for R_GRANT_DELAY on seq1-seq2 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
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

        #[doc = "ERASE: Scale for R_GRANT_DELAY on seq2-seq3 transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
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

        #[doc = "ERASE: Scale for R_GRANT_DELAY on PE On transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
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

        #[doc = "ERASE: Scale for R_GRANT_DELAY on PE OFF transition:\n00: 0.125uS\n01: 1uS\n10: 10uS\n11: 100uS"]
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
    pub struct FmPlWrdataAll_SPEC;
    impl crate::sealed::RegSpec for FmPlWrdataAll_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro write page latches all"]
    pub type FmPlWrdataAll = crate::RegValueT<FmPlWrdataAll_SPEC>;

    impl FmPlWrdataAll {
        #[doc = "Write all high Voltage page latches with the same 32-bit data in a single write cycle\nRead always returns 0."]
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
    pub struct FmPlData_SPEC;
    impl crate::sealed::RegSpec for FmPlData_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro Page Latches data"]
    pub type FmPlData = crate::RegValueT<FmPlData_SPEC>;

    impl FmPlData {
        #[doc = "Four page latch Bytes \nWhen reading the page latches it requires FM_CTL.IF_SEL to be \'1\'\nNote: the high Voltage page latches are readable for test mode functionality."]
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
    pub struct FmMemData_SPEC;
    impl crate::sealed::RegSpec for FmMemData_SPEC {
        type DataType = u32;
    }

    #[doc = "Flash macro memory sense amplifier and column decoder data"]
    pub type FmMemData = crate::RegValueT<FmMemData_SPEC>;

    impl FmMemData {
        #[doc = "Sense amplifier and column multiplexer structure Bytes. The read data is dependent on FM_CTL.IF_SEL:\n- IF_SEL is 0: data as specified by the R interface address\n- IF_SEL is 1: data as specified by FM_MEM_ADDR and the offset of the accessed FM_MEM_DATA register."]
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
}
