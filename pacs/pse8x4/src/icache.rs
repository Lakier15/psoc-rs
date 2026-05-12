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
#[doc = r"CM33_0/1 CA APB interface"]
unsafe impl ::core::marker::Send for super::Icache {}
unsafe impl ::core::marker::Sync for super::Icache {}
impl super::Icache {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Cache control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Cache command"]
    #[inline(always)]
    pub const fn cmd(&self) -> &'static crate::common::Reg<self::Cmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Cache status 0"]
    #[inline(always)]
    pub const fn status0(
        &self,
    ) -> &'static crate::common::Reg<self::Status0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Cache status 1"]
    #[inline(always)]
    pub const fn status1(
        &self,
    ) -> &'static crate::common::Reg<self::Status1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Cache status 2"]
    #[inline(always)]
    pub const fn status2(
        &self,
    ) -> &'static crate::common::Reg<self::Status2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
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
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl_SPEC;
impl crate::sealed::RegSpec for Ctl_SPEC {
    type DataType = u32;
}

#[doc = "Cache control"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "Enable ECC checking for cache accesses:\n0: Disabled.\n1: Enabled."]
    #[inline(always)]
    pub fn ecc_en(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable error injection for cache.\nWhen \'1\', the parity (ECC_CTL.PARITY\\[6:0\\]) is used when a cache refill is done to the ECC_CTL.WORD_ADDR\\[23:0\\] word address."]
    #[inline(always)]
    pub fn ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies the cache way for which cache information is provided in STATUS0/1/2."]
    #[inline(always)]
    pub fn way(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the cache set for which cache information is provided in STATUS0/1/2."]
    #[inline(always)]
    pub fn set_addr(
        self,
    ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0x1f,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Prefetch enable:\n0: Disabled.\n1: Enabled.\n\nPrefetching requires the cache to be enabled; i.e. ENABLED is \'1\'."]
    #[inline(always)]
    pub fn pref_en(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Cache enable:\n0: Disabled. The cache tag valid bits are reset to \'0\'s and the cache LRU information is set to \'1\'s (making way 0 the LRU way and way 3 the MRU way).\n1: Enabled."]
    #[inline(always)]
    pub fn ca_en(self) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(3221225473)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd_SPEC;
impl crate::sealed::RegSpec for Cmd_SPEC {
    type DataType = u32;
}

#[doc = "Cache command"]
pub type Cmd = crate::RegValueT<Cmd_SPEC>;

impl Cmd {
    #[doc = "Invalidation of cahce and buffer. SW writes a \'1\' to clear the caches. HW sets this field to \'0\' when the operation is completed. The caches\' LRU structures are also reset to their default state."]
    #[inline(always)]
    pub fn inv(self) -> crate::common::RegisterFieldBool<0, 1, 0, Cmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Invalidation of  buffers (does not invalidate the caches). SW writes a \'1\' to clear the buffers. HW sets this field to \'0\' when the operation is completed."]
    #[inline(always)]
    pub fn buff_inv(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cmd {
    #[inline(always)]
    fn default() -> Cmd {
        <crate::RegValueT<Cmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status0_SPEC;
impl crate::sealed::RegSpec for Status0_SPEC {
    type DataType = u32;
}

#[doc = "Cache status 0"]
pub type Status0 = crate::RegValueT<Status0_SPEC>;

impl Status0 {
    #[doc = "Sixteen valid bits of the cache line specified by CTL.WAY and CTL.SET_ADDR."]
    #[inline(always)]
    pub fn valid32(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Status0_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Status0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Status0 {
    #[inline(always)]
    fn default() -> Status0 {
        <crate::RegValueT<Status0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status1_SPEC;
impl crate::sealed::RegSpec for Status1_SPEC {
    type DataType = u32;
}

#[doc = "Cache status 1"]
pub type Status1 = crate::RegValueT<Status1_SPEC>;

impl Status1 {
    #[doc = "Cache line address of the cache line specified by CTL.WAY and CTL.SET_ADDR."]
    #[inline(always)]
    pub fn tag(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Status1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Status1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Status1 {
    #[inline(always)]
    fn default() -> Status1 {
        <crate::RegValueT<Status1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status2_SPEC;
impl crate::sealed::RegSpec for Status2_SPEC {
    type DataType = u32;
}

#[doc = "Cache status 2"]
pub type Status2 = crate::RegValueT<Status2_SPEC>;

impl Status2 {
    #[doc = "Six bit LRU representation of the cache set specified by CTL.SET_ADDR. The encoding of the field is as follows (\'X_LRU_Y\' indicates that way X is Less Recently Used than way Y):\nBit 5: 0_LRU_1: way 0 less recently used than way 1.\nBit 4: 0_LRU_2.\nBit 3: 0_LRU_3.\nBit 2: 1_LRU_2.\nBit 1: 1_LRU_3.\nBit 0: 2_LRU_3."]
    #[inline(always)]
    pub fn lru(
        self,
    ) -> crate::common::RegisterField<0, 0x3f, 1, 0, u8, u8, Status2_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0x3f,1,0,u8,u8,Status2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Status2 {
    #[inline(always)]
    fn default() -> Status2 {
        <crate::RegValueT<Status2_SPEC> as RegisterValue<_>>::new(63)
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
    #[doc = "Specifies the word address where an error will be injected.\n- On a write transfer to this SRAM address and when the CTL.ECC_INJ_EN bit is \'1\', the parity (PARITY) is injected."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, EccCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECC parity to use for ECC error injection at address WORD_ADDR.\n- For cache SRAM ECC, the 7-bit parity PARITY\\[6:0\\] is for a 32-bit word."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<24, 0x7f, 1, 0, u8, u8, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<24,0x7f,1,0,u8,u8,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccCtl {
    #[inline(always)]
    fn default() -> EccCtl {
        <crate::RegValueT<EccCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
