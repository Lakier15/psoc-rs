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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Tue, 12 May 2026 17:21:48 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"Peripheral interconnect, master interface"]
unsafe impl ::core::marker::Send for super::PeriMs {}
unsafe impl ::core::marker::Sync for super::PeriMs {}
impl super::PeriMs {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "Programmable protection structure pair"]
    #[inline(always)]
    pub fn ppu_pr(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::peri_ms::_PpuPr, 8, 0x40> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }

    #[doc = "Fixed protection structure pair"]
    #[inline(always)]
    pub fn ppu_fx(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::peri_ms::_PpuFx, 221, 0x40> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x800usize))
        }
    }
}

#[doc = "Programmable protection structure pair"]
#[non_exhaustive]
pub struct _PpuPr;

#[doc = "Programmable protection structure pair"]
pub type PpuPr = &'static _PpuPr;

unsafe impl ::core::marker::Sync for _PpuPr {}
impl _PpuPr {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Slave region, base address"]
    #[inline(always)]
    pub const fn sl_addr(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::SlAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::SlAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Slave region, size"]
    #[inline(always)]
    pub const fn sl_size(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::SlSize_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::SlSize_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Slave attributes 0"]
    #[inline(always)]
    pub const fn sl_att0(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::SlAtt0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::SlAtt0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Slave attributes 1"]
    #[inline(always)]
    pub const fn sl_att1(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::SlAtt1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::SlAtt1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Slave attributes 2"]
    #[inline(always)]
    pub const fn sl_att2(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::SlAtt2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::SlAtt2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Slave attributes 3"]
    #[inline(always)]
    pub const fn sl_att3(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::SlAtt3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::SlAtt3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Master region, base address"]
    #[inline(always)]
    pub const fn ms_addr(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::MsAddr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_pr::MsAddr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Master region, size"]
    #[inline(always)]
    pub const fn ms_size(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::MsSize_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_pr::MsSize_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Master attributes 0"]
    #[inline(always)]
    pub const fn ms_att0(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::MsAtt0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::MsAtt0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Master attributes 1"]
    #[inline(always)]
    pub const fn ms_att1(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::MsAtt1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::MsAtt1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Master attributes 2"]
    #[inline(always)]
    pub const fn ms_att2(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::MsAtt2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::MsAtt2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Master attributes 3"]
    #[inline(always)]
    pub const fn ms_att3(
        &self,
    ) -> &'static crate::common::Reg<ppu_pr::MsAtt3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_pr::MsAtt3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }
}

unsafe impl AsPtr for _PpuPr {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ppu_pr {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAddr_SPEC;
    impl crate::sealed::RegSpec for SlAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave region, base address"]
    pub type SlAddr = crate::RegValueT<SlAddr_SPEC>;

    impl SlAddr {
        #[doc = "This field specifies the base address of the slave region. The region size is defined by SL_SIZE.REGION_SIZE. A region of n Bytes must be n Byte aligned. Therefore, some of the lesser significant address bits of ADDR30 must be \'0\'s. E.g., a 64 KB address region (REGION_SIZE is \'15\') must be 64 KByte aligned, and ADDR30\\[13:0\\] must be \'0\'s."]
        #[inline(always)]
        pub fn addr30(
            self,
        ) -> crate::common::RegisterField<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            SlAddr_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                SlAddr_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SlAddr {
        #[inline(always)]
        fn default() -> SlAddr {
            <crate::RegValueT<SlAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlSize_SPEC;
    impl crate::sealed::RegSpec for SlSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave region, size"]
    pub type SlSize = crate::RegValueT<SlSize_SPEC>;

    impl SlSize {
        #[doc = "This field specifies the size of the slave region:\n\'0\': Undefined.\n\'1\': 4 B region (this is the smallest region size).\n\'2\': 8 B region\n\'3\': 16 B region\n\'4\': 32 B region\n\'5\': 64 B region\n\'6\': 128 B region\n\'7\': 256 B region\n\'8\': 512 B region\n\'9\': 1 KB region\n\'10\': 2 KB region\n\'11\': 4 KB region\n\'12\': 8 KB region\n\'13\': 16 KB region\n\'14\': 32 KB region\n\'15\': 64 KB region\n\'16\': 128 KB region\n\'17\': 256 KB region\n\'18\': 512 KB region\n\'19\': 1 MB region\n\'20\': 2 MB region\n\'21\': 4 MB region\n\'22\': 8 MB region\n\'23\': 16 MB region\n\'24\': 32 MB region\n\'25\': 64 MB region\n\'26\': 128 MB region\n\'27\': 256 MB region\n\'28\': 512 MB region\n\'29\': 1 GB region\n\'30\': 2 GB region\n\'31\': 4 GB region"]
        #[inline(always)]
        pub fn region_size(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, SlSize_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,SlSize_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slave region enable:\n\'0\': Disabled. A disabled region will never result in a match on the transfer address.\n\'1\': Enabled."]
        #[inline(always)]
        pub fn valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, SlSize_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31,1,0,SlSize_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlSize {
        #[inline(always)]
        fn default() -> SlSize {
            <crate::RegValueT<SlSize_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt0_SPEC;
    impl crate::sealed::RegSpec for SlAtt0_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 0"]
    pub type SlAtt0 = crate::RegValueT<SlAtt0_SPEC>;

    impl SlAtt0 {
        #[doc = "Protection context 0, user read enable:\n\'0\': Disabled (user, read accesses are NOT allowed).\n\'1\': Enabled (user, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, user write enable:\n\'0\': Disabled (user, write accesses are NOT allowed).\n\'1\': Enabled (user, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged read enable:\n\'0\': Disabled (privileged, read accesses are NOT allowed).\n\'1\': Enabled (privileged, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged write enable:\n\'0\': Disabled (privileged, write accesses are NOT allowed).\n\'1\': Enabled (privileged, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, non-secure:\n\'0\': Secure (secure accesses allowed, non-secure access NOT allowed).\n\'1\': Non-secure (both secure and non-secure accesses allowed)."]
        #[inline(always)]
        pub fn pc0_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, user read enable."]
        #[inline(always)]
        pub fn pc1_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, user write enable."]
        #[inline(always)]
        pub fn pc1_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged read enable."]
        #[inline(always)]
        pub fn pc1_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged write enable."]
        #[inline(always)]
        pub fn pc1_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, non-secure."]
        #[inline(always)]
        pub fn pc1_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, user read enable."]
        #[inline(always)]
        pub fn pc2_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, user write enable."]
        #[inline(always)]
        pub fn pc2_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged read enable."]
        #[inline(always)]
        pub fn pc2_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged write enable."]
        #[inline(always)]
        pub fn pc2_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, non-secure."]
        #[inline(always)]
        pub fn pc2_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, user read enable."]
        #[inline(always)]
        pub fn pc3_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, user write enable."]
        #[inline(always)]
        pub fn pc3_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged read enable."]
        #[inline(always)]
        pub fn pc3_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged write enable."]
        #[inline(always)]
        pub fn pc3_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, non-secure."]
        #[inline(always)]
        pub fn pc3_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt0 {
        #[inline(always)]
        fn default() -> SlAtt0 {
            <crate::RegValueT<SlAtt0_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt1_SPEC;
    impl crate::sealed::RegSpec for SlAtt1_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 1"]
    pub type SlAtt1 = crate::RegValueT<SlAtt1_SPEC>;

    impl SlAtt1 {
        #[doc = "Protection context 4, user read enable."]
        #[inline(always)]
        pub fn pc4_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, user write enable."]
        #[inline(always)]
        pub fn pc4_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged read enable."]
        #[inline(always)]
        pub fn pc4_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged write enable."]
        #[inline(always)]
        pub fn pc4_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, non-secure."]
        #[inline(always)]
        pub fn pc4_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, user read enable."]
        #[inline(always)]
        pub fn pc5_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, user write enable."]
        #[inline(always)]
        pub fn pc5_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged read enable."]
        #[inline(always)]
        pub fn pc5_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged write enable."]
        #[inline(always)]
        pub fn pc5_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, non-secure."]
        #[inline(always)]
        pub fn pc5_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, user read enable."]
        #[inline(always)]
        pub fn pc6_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, user write enable."]
        #[inline(always)]
        pub fn pc6_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged read enable."]
        #[inline(always)]
        pub fn pc6_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged write enable."]
        #[inline(always)]
        pub fn pc6_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, non-secure."]
        #[inline(always)]
        pub fn pc6_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, user read enable."]
        #[inline(always)]
        pub fn pc7_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, user write enable."]
        #[inline(always)]
        pub fn pc7_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged read enable."]
        #[inline(always)]
        pub fn pc7_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged write enable."]
        #[inline(always)]
        pub fn pc7_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, non-secure."]
        #[inline(always)]
        pub fn pc7_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt1 {
        #[inline(always)]
        fn default() -> SlAtt1 {
            <crate::RegValueT<SlAtt1_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt2_SPEC;
    impl crate::sealed::RegSpec for SlAtt2_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 2"]
    pub type SlAtt2 = crate::RegValueT<SlAtt2_SPEC>;

    impl SlAtt2 {
        #[doc = "Protection context 8, user read enable."]
        #[inline(always)]
        pub fn pc8_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, user write enable."]
        #[inline(always)]
        pub fn pc8_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged read enable."]
        #[inline(always)]
        pub fn pc8_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged write enable."]
        #[inline(always)]
        pub fn pc8_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, non-secure."]
        #[inline(always)]
        pub fn pc8_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, user read enable."]
        #[inline(always)]
        pub fn pc9_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, user write enable."]
        #[inline(always)]
        pub fn pc9_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged read enable."]
        #[inline(always)]
        pub fn pc9_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged write enable."]
        #[inline(always)]
        pub fn pc9_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, non-secure."]
        #[inline(always)]
        pub fn pc9_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, user read enable."]
        #[inline(always)]
        pub fn pc10_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, user write enable."]
        #[inline(always)]
        pub fn pc10_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged read enable."]
        #[inline(always)]
        pub fn pc10_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged write enable."]
        #[inline(always)]
        pub fn pc10_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, non-secure."]
        #[inline(always)]
        pub fn pc10_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, user read enable."]
        #[inline(always)]
        pub fn pc11_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, user write enable."]
        #[inline(always)]
        pub fn pc11_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged read enable."]
        #[inline(always)]
        pub fn pc11_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged write enable."]
        #[inline(always)]
        pub fn pc11_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, non-secure."]
        #[inline(always)]
        pub fn pc11_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt2 {
        #[inline(always)]
        fn default() -> SlAtt2 {
            <crate::RegValueT<SlAtt2_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt3_SPEC;
    impl crate::sealed::RegSpec for SlAtt3_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 3"]
    pub type SlAtt3 = crate::RegValueT<SlAtt3_SPEC>;

    impl SlAtt3 {
        #[doc = "Protection context 12, user read enable."]
        #[inline(always)]
        pub fn pc12_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, user write enable."]
        #[inline(always)]
        pub fn pc12_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged read enable."]
        #[inline(always)]
        pub fn pc12_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged write enable."]
        #[inline(always)]
        pub fn pc12_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, non-secure."]
        #[inline(always)]
        pub fn pc12_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, user read enable."]
        #[inline(always)]
        pub fn pc13_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, user write enable."]
        #[inline(always)]
        pub fn pc13_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged read enable."]
        #[inline(always)]
        pub fn pc13_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged write enable."]
        #[inline(always)]
        pub fn pc13_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, non-secure."]
        #[inline(always)]
        pub fn pc13_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, user read enable."]
        #[inline(always)]
        pub fn pc14_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, user write enable."]
        #[inline(always)]
        pub fn pc14_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged read enable."]
        #[inline(always)]
        pub fn pc14_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged write enable."]
        #[inline(always)]
        pub fn pc14_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, non-secure."]
        #[inline(always)]
        pub fn pc14_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, user read enable."]
        #[inline(always)]
        pub fn pc15_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, user write enable."]
        #[inline(always)]
        pub fn pc15_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged read enable."]
        #[inline(always)]
        pub fn pc15_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged write enable."]
        #[inline(always)]
        pub fn pc15_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, non-secure."]
        #[inline(always)]
        pub fn pc15_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt3 {
        #[inline(always)]
        fn default() -> SlAtt3 {
            <crate::RegValueT<SlAtt3_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAddr_SPEC;
    impl crate::sealed::RegSpec for MsAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Master region, base address"]
    pub type MsAddr = crate::RegValueT<MsAddr_SPEC>;

    impl MsAddr {
        #[doc = "This field specifies the base address of the master region. The base address of the region is the address of the SL_ADDR register."]
        #[inline(always)]
        pub fn addr26(
            self,
        ) -> crate::common::RegisterField<6, 0x3ffffff, 1, 0, u32, u32, MsAddr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                6,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                MsAddr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MsAddr {
        #[inline(always)]
        fn default() -> MsAddr {
            <crate::RegValueT<MsAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsSize_SPEC;
    impl crate::sealed::RegSpec for MsSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Master region, size"]
    pub type MsSize = crate::RegValueT<MsSize_SPEC>;

    impl MsSize {
        #[doc = "This field specifies the size of the master region:\n\'5\': 64 B region\n\nThe master region includes the SL_ADDR, SL_SIZE, SL_ATT0, ..., SL_ATT3, MS_ADDR, MS_SIZE, MS_ATT0, ..., MS_ATT3 registers. Therefore, the access privileges for all these registers is determined by MS_ATT0, ..., MS_ATT3."]
        #[inline(always)]
        pub fn region_size(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, MsSize_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,MsSize_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Master region enable:\n\'1\': Enabled."]
        #[inline(always)]
        pub fn valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, MsSize_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,MsSize_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsSize {
        #[inline(always)]
        fn default() -> MsSize {
            <crate::RegValueT<MsSize_SPEC> as RegisterValue<_>>::new(2231369728)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt0_SPEC;
    impl crate::sealed::RegSpec for MsAtt0_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 0"]
    pub type MsAtt0 = crate::RegValueT<MsAtt0_SPEC>;

    impl MsAtt0 {
        #[doc = "Protection context 0, user read enable:\n\'0\': Disabled (user, read accesses are NOT allowed).\n\'1\': Enabled (user, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, user write enable:\n\'0\': Disabled (user, write accesses are NOT allowed).\n\'1\': Enabled (user, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged read enable:\n\'0\': Disabled (privileged, read accesses are NOT allowed).\n\'1\': Enabled (privileged, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged write enable:\n\'0\': Disabled (privileged, write accesses are NOT allowed).\n\'1\': Enabled (privileged, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, non-secure:\n\'0\': Secure (secure accesses allowed, non-secure access NOT allowed).\n\'1\': Non-secure (both secure and non-secure accesses allowed)."]
        #[inline(always)]
        pub fn pc0_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, user read enable."]
        #[inline(always)]
        pub fn pc1_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, user write enable."]
        #[inline(always)]
        pub fn pc1_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged read enable."]
        #[inline(always)]
        pub fn pc1_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged write enable."]
        #[inline(always)]
        pub fn pc1_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, non-secure."]
        #[inline(always)]
        pub fn pc1_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, user read enable."]
        #[inline(always)]
        pub fn pc2_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 2, user write enable."]
        #[inline(always)]
        pub fn pc2_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged read enable."]
        #[inline(always)]
        pub fn pc2_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged write enable."]
        #[inline(always)]
        pub fn pc2_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, non-secure."]
        #[inline(always)]
        pub fn pc2_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, user read enable."]
        #[inline(always)]
        pub fn pc3_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 3, user write enable."]
        #[inline(always)]
        pub fn pc3_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged read enable."]
        #[inline(always)]
        pub fn pc3_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged write enable."]
        #[inline(always)]
        pub fn pc3_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, non-secure."]
        #[inline(always)]
        pub fn pc3_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt0 {
        #[inline(always)]
        fn default() -> MsAtt0 {
            <crate::RegValueT<MsAtt0_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt1_SPEC;
    impl crate::sealed::RegSpec for MsAtt1_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 1"]
    pub type MsAtt1 = crate::RegValueT<MsAtt1_SPEC>;

    impl MsAtt1 {
        #[doc = "Protection context 4, user read enable."]
        #[inline(always)]
        pub fn pc4_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 4, user write enable."]
        #[inline(always)]
        pub fn pc4_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged read enable."]
        #[inline(always)]
        pub fn pc4_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged write enable."]
        #[inline(always)]
        pub fn pc4_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, non-secure."]
        #[inline(always)]
        pub fn pc4_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, user read enable."]
        #[inline(always)]
        pub fn pc5_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 5, user write enable."]
        #[inline(always)]
        pub fn pc5_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged read enable."]
        #[inline(always)]
        pub fn pc5_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged write enable."]
        #[inline(always)]
        pub fn pc5_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, non-secure."]
        #[inline(always)]
        pub fn pc5_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, user read enable."]
        #[inline(always)]
        pub fn pc6_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 6, user write enable."]
        #[inline(always)]
        pub fn pc6_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged read enable."]
        #[inline(always)]
        pub fn pc6_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged write enable."]
        #[inline(always)]
        pub fn pc6_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, non-secure."]
        #[inline(always)]
        pub fn pc6_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, user read enable."]
        #[inline(always)]
        pub fn pc7_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 7, user write enable."]
        #[inline(always)]
        pub fn pc7_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged read enable."]
        #[inline(always)]
        pub fn pc7_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged write enable."]
        #[inline(always)]
        pub fn pc7_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, non-secure."]
        #[inline(always)]
        pub fn pc7_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt1 {
        #[inline(always)]
        fn default() -> MsAtt1 {
            <crate::RegValueT<MsAtt1_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt2_SPEC;
    impl crate::sealed::RegSpec for MsAtt2_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 2"]
    pub type MsAtt2 = crate::RegValueT<MsAtt2_SPEC>;

    impl MsAtt2 {
        #[doc = "Protection context 8, user read enable."]
        #[inline(always)]
        pub fn pc8_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 8, user write enable."]
        #[inline(always)]
        pub fn pc8_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged read enable."]
        #[inline(always)]
        pub fn pc8_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged write enable."]
        #[inline(always)]
        pub fn pc8_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, non-secure."]
        #[inline(always)]
        pub fn pc8_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, user read enable."]
        #[inline(always)]
        pub fn pc9_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 9, user write enable."]
        #[inline(always)]
        pub fn pc9_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged read enable."]
        #[inline(always)]
        pub fn pc9_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged write enable."]
        #[inline(always)]
        pub fn pc9_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, non-secure."]
        #[inline(always)]
        pub fn pc9_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, user read enable."]
        #[inline(always)]
        pub fn pc10_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 10, user write enable."]
        #[inline(always)]
        pub fn pc10_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged read enable."]
        #[inline(always)]
        pub fn pc10_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged write enable."]
        #[inline(always)]
        pub fn pc10_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, non-secure."]
        #[inline(always)]
        pub fn pc10_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, user read enable."]
        #[inline(always)]
        pub fn pc11_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 11, user write enable."]
        #[inline(always)]
        pub fn pc11_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged read enable."]
        #[inline(always)]
        pub fn pc11_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged write enable."]
        #[inline(always)]
        pub fn pc11_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, non-secure."]
        #[inline(always)]
        pub fn pc11_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt2 {
        #[inline(always)]
        fn default() -> MsAtt2 {
            <crate::RegValueT<MsAtt2_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt3_SPEC;
    impl crate::sealed::RegSpec for MsAtt3_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 3"]
    pub type MsAtt3 = crate::RegValueT<MsAtt3_SPEC>;

    impl MsAtt3 {
        #[doc = "Protection context 12, user read enable."]
        #[inline(always)]
        pub fn pc12_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 12, user write enable."]
        #[inline(always)]
        pub fn pc12_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged read enable."]
        #[inline(always)]
        pub fn pc12_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged write enable."]
        #[inline(always)]
        pub fn pc12_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, non-secure."]
        #[inline(always)]
        pub fn pc12_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, user read enable."]
        #[inline(always)]
        pub fn pc13_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 13, user write enable."]
        #[inline(always)]
        pub fn pc13_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged read enable."]
        #[inline(always)]
        pub fn pc13_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged write enable."]
        #[inline(always)]
        pub fn pc13_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, non-secure."]
        #[inline(always)]
        pub fn pc13_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, user read enable."]
        #[inline(always)]
        pub fn pc14_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 14, user write enable."]
        #[inline(always)]
        pub fn pc14_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged read enable."]
        #[inline(always)]
        pub fn pc14_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged write enable."]
        #[inline(always)]
        pub fn pc14_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, non-secure."]
        #[inline(always)]
        pub fn pc14_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, user read enable."]
        #[inline(always)]
        pub fn pc15_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 15, user write enable."]
        #[inline(always)]
        pub fn pc15_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged read enable."]
        #[inline(always)]
        pub fn pc15_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged write enable."]
        #[inline(always)]
        pub fn pc15_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, non-secure."]
        #[inline(always)]
        pub fn pc15_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt3 {
        #[inline(always)]
        fn default() -> MsAtt3 {
            <crate::RegValueT<MsAtt3_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }
}

#[doc = "Fixed protection structure pair"]
#[non_exhaustive]
pub struct _PpuFx;

#[doc = "Fixed protection structure pair"]
pub type PpuFx = &'static _PpuFx;

unsafe impl ::core::marker::Sync for _PpuFx {}
impl _PpuFx {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Slave region, base address"]
    #[inline(always)]
    pub const fn sl_addr(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::SlAddr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_fx::SlAddr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Slave region, size"]
    #[inline(always)]
    pub const fn sl_size(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::SlSize_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_fx::SlSize_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Slave attributes 0"]
    #[inline(always)]
    pub const fn sl_att0(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::SlAtt0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::SlAtt0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Slave attributes 1"]
    #[inline(always)]
    pub const fn sl_att1(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::SlAtt1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::SlAtt1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Slave attributes 2"]
    #[inline(always)]
    pub const fn sl_att2(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::SlAtt2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::SlAtt2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Slave attributes 3"]
    #[inline(always)]
    pub const fn sl_att3(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::SlAtt3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::SlAtt3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Master region, base address"]
    #[inline(always)]
    pub const fn ms_addr(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::MsAddr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_fx::MsAddr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Master region, size"]
    #[inline(always)]
    pub const fn ms_size(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::MsSize_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ppu_fx::MsSize_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "Master attributes 0"]
    #[inline(always)]
    pub const fn ms_att0(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::MsAtt0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::MsAtt0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(48usize),
            )
        }
    }

    #[doc = "Master attributes 1"]
    #[inline(always)]
    pub const fn ms_att1(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::MsAtt1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::MsAtt1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(52usize),
            )
        }
    }

    #[doc = "Master attributes 2"]
    #[inline(always)]
    pub const fn ms_att2(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::MsAtt2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::MsAtt2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(56usize),
            )
        }
    }

    #[doc = "Master attributes 3"]
    #[inline(always)]
    pub const fn ms_att3(
        &self,
    ) -> &'static crate::common::Reg<ppu_fx::MsAtt3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppu_fx::MsAtt3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(60usize),
            )
        }
    }
}

unsafe impl AsPtr for _PpuFx {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ppu_fx {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAddr_SPEC;
    impl crate::sealed::RegSpec for SlAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave region, base address"]
    pub type SlAddr = crate::RegValueT<SlAddr_SPEC>;

    impl SlAddr {
        #[doc = "This field specifies the base address of the slave region. The region size is defined by SL_SIZE.REGION_SIZE. A region of n Bytes must be n Byte aligned. Therefore, some of the lesser significant address bits of ADDR30 must be \'0\'s. E.g., a 64 KB address region (REGION_SIZE is \'15\') must be 64 KByte aligned, and ADDR30\\[13:0\\] must be \'0\'s."]
        #[inline(always)]
        pub fn addr30(
            self,
        ) -> crate::common::RegisterField<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            SlAddr_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                SlAddr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SlAddr {
        #[inline(always)]
        fn default() -> SlAddr {
            <crate::RegValueT<SlAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlSize_SPEC;
    impl crate::sealed::RegSpec for SlSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave region, size"]
    pub type SlSize = crate::RegValueT<SlSize_SPEC>;

    impl SlSize {
        #[doc = "This field specifies the size of the slave region:\n\'0\': Undefined.\n\'1\': 4 B region (this is the smallest region size).\n\'2\': 8 B region\n\'3\': 16 B region\n\'4\': 32 B region\n\'5\': 64 B region\n\'6\': 128 B region\n\'7\': 256 B region\n\'8\': 512 B region\n\'9\': 1 KB region\n\'10\': 2 KB region\n\'11\': 4 KB region\n\'12\': 8 KB region\n\'13\': 16 KB region\n\'14\': 32 KB region\n\'15\': 64 KB region\n\'16\': 128 KB region\n\'17\': 256 KB region\n\'18\': 512 KB region\n\'19\': 1 MB region\n\'20\': 2 MB region\n\'21\': 4 MB region\n\'22\': 8 MB region\n\'23\': 16 MB region\n\'24\': 32 MB region\n\'25\': 64 MB region\n\'26\': 128 MB region\n\'27\': 256 MB region\n\'28\': 512 MB region\n\'29\': 1 GB region\n\'30\': 2 GB region\n\'31\': 4 GB region"]
        #[inline(always)]
        pub fn region_size(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, SlSize_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,SlSize_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Slave region enable:\n\'0\': Disabled. A disabled region will never result in a match on the transfer address.\n\'1\': Enabled."]
        #[inline(always)]
        pub fn valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, SlSize_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,SlSize_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlSize {
        #[inline(always)]
        fn default() -> SlSize {
            <crate::RegValueT<SlSize_SPEC> as RegisterValue<_>>::new(2147483648)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt0_SPEC;
    impl crate::sealed::RegSpec for SlAtt0_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 0"]
    pub type SlAtt0 = crate::RegValueT<SlAtt0_SPEC>;

    impl SlAtt0 {
        #[doc = "Protection context 0, user read enable:\n\'0\': Disabled (user, read accesses are NOT allowed).\n\'1\': Enabled (user, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, user write enable:\n\'0\': Disabled (user, write accesses are NOT allowed).\n\'1\': Enabled (user, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged read enable:\n\'0\': Disabled (privileged, read accesses are NOT allowed).\n\'1\': Enabled (privileged, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged write enable:\n\'0\': Disabled (privileged, write accesses are NOT allowed).\n\'1\': Enabled (privileged, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, non-secure:\n\'0\': Secure (secure accesses allowed, non-secure access NOT allowed).\n\'1\': Non-secure (both secure and non-secure accesses allowed)."]
        #[inline(always)]
        pub fn pc0_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, user read enable."]
        #[inline(always)]
        pub fn pc1_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, user write enable."]
        #[inline(always)]
        pub fn pc1_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged read enable."]
        #[inline(always)]
        pub fn pc1_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged write enable."]
        #[inline(always)]
        pub fn pc1_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, non-secure."]
        #[inline(always)]
        pub fn pc1_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, user read enable."]
        #[inline(always)]
        pub fn pc2_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, user write enable."]
        #[inline(always)]
        pub fn pc2_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged read enable."]
        #[inline(always)]
        pub fn pc2_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged write enable."]
        #[inline(always)]
        pub fn pc2_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, non-secure."]
        #[inline(always)]
        pub fn pc2_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, user read enable."]
        #[inline(always)]
        pub fn pc3_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, user write enable."]
        #[inline(always)]
        pub fn pc3_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged read enable."]
        #[inline(always)]
        pub fn pc3_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged write enable."]
        #[inline(always)]
        pub fn pc3_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, non-secure."]
        #[inline(always)]
        pub fn pc3_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt0 {
        #[inline(always)]
        fn default() -> SlAtt0 {
            <crate::RegValueT<SlAtt0_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt1_SPEC;
    impl crate::sealed::RegSpec for SlAtt1_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 1"]
    pub type SlAtt1 = crate::RegValueT<SlAtt1_SPEC>;

    impl SlAtt1 {
        #[doc = "Protection context 4, user read enable."]
        #[inline(always)]
        pub fn pc4_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, user write enable."]
        #[inline(always)]
        pub fn pc4_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged read enable."]
        #[inline(always)]
        pub fn pc4_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged write enable."]
        #[inline(always)]
        pub fn pc4_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, non-secure."]
        #[inline(always)]
        pub fn pc4_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, user read enable."]
        #[inline(always)]
        pub fn pc5_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, user write enable."]
        #[inline(always)]
        pub fn pc5_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged read enable."]
        #[inline(always)]
        pub fn pc5_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged write enable."]
        #[inline(always)]
        pub fn pc5_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, non-secure."]
        #[inline(always)]
        pub fn pc5_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, user read enable."]
        #[inline(always)]
        pub fn pc6_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, user write enable."]
        #[inline(always)]
        pub fn pc6_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged read enable."]
        #[inline(always)]
        pub fn pc6_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged write enable."]
        #[inline(always)]
        pub fn pc6_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, non-secure."]
        #[inline(always)]
        pub fn pc6_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, user read enable."]
        #[inline(always)]
        pub fn pc7_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, user write enable."]
        #[inline(always)]
        pub fn pc7_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged read enable."]
        #[inline(always)]
        pub fn pc7_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged write enable."]
        #[inline(always)]
        pub fn pc7_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, non-secure."]
        #[inline(always)]
        pub fn pc7_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt1 {
        #[inline(always)]
        fn default() -> SlAtt1 {
            <crate::RegValueT<SlAtt1_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt2_SPEC;
    impl crate::sealed::RegSpec for SlAtt2_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 2"]
    pub type SlAtt2 = crate::RegValueT<SlAtt2_SPEC>;

    impl SlAtt2 {
        #[doc = "Protection context 8, user read enable."]
        #[inline(always)]
        pub fn pc8_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, user write enable."]
        #[inline(always)]
        pub fn pc8_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged read enable."]
        #[inline(always)]
        pub fn pc8_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged write enable."]
        #[inline(always)]
        pub fn pc8_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, non-secure."]
        #[inline(always)]
        pub fn pc8_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, user read enable."]
        #[inline(always)]
        pub fn pc9_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, user write enable."]
        #[inline(always)]
        pub fn pc9_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged read enable."]
        #[inline(always)]
        pub fn pc9_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged write enable."]
        #[inline(always)]
        pub fn pc9_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, non-secure."]
        #[inline(always)]
        pub fn pc9_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, user read enable."]
        #[inline(always)]
        pub fn pc10_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, user write enable."]
        #[inline(always)]
        pub fn pc10_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged read enable."]
        #[inline(always)]
        pub fn pc10_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged write enable."]
        #[inline(always)]
        pub fn pc10_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, non-secure."]
        #[inline(always)]
        pub fn pc10_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, user read enable."]
        #[inline(always)]
        pub fn pc11_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, user write enable."]
        #[inline(always)]
        pub fn pc11_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged read enable."]
        #[inline(always)]
        pub fn pc11_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged write enable."]
        #[inline(always)]
        pub fn pc11_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, non-secure."]
        #[inline(always)]
        pub fn pc11_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt2 {
        #[inline(always)]
        fn default() -> SlAtt2 {
            <crate::RegValueT<SlAtt2_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SlAtt3_SPEC;
    impl crate::sealed::RegSpec for SlAtt3_SPEC {
        type DataType = u32;
    }

    #[doc = "Slave attributes 3"]
    pub type SlAtt3 = crate::RegValueT<SlAtt3_SPEC>;

    impl SlAtt3 {
        #[doc = "Protection context 12, user read enable."]
        #[inline(always)]
        pub fn pc12_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, user write enable."]
        #[inline(always)]
        pub fn pc12_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged read enable."]
        #[inline(always)]
        pub fn pc12_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged write enable."]
        #[inline(always)]
        pub fn pc12_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, non-secure."]
        #[inline(always)]
        pub fn pc12_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, user read enable."]
        #[inline(always)]
        pub fn pc13_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, user write enable."]
        #[inline(always)]
        pub fn pc13_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged read enable."]
        #[inline(always)]
        pub fn pc13_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged write enable."]
        #[inline(always)]
        pub fn pc13_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, non-secure."]
        #[inline(always)]
        pub fn pc13_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, user read enable."]
        #[inline(always)]
        pub fn pc14_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, user write enable."]
        #[inline(always)]
        pub fn pc14_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged read enable."]
        #[inline(always)]
        pub fn pc14_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged write enable."]
        #[inline(always)]
        pub fn pc14_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, non-secure."]
        #[inline(always)]
        pub fn pc14_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, user read enable."]
        #[inline(always)]
        pub fn pc15_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, user write enable."]
        #[inline(always)]
        pub fn pc15_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged read enable."]
        #[inline(always)]
        pub fn pc15_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged write enable."]
        #[inline(always)]
        pub fn pc15_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, non-secure."]
        #[inline(always)]
        pub fn pc15_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, SlAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,SlAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for SlAtt3 {
        #[inline(always)]
        fn default() -> SlAtt3 {
            <crate::RegValueT<SlAtt3_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAddr_SPEC;
    impl crate::sealed::RegSpec for MsAddr_SPEC {
        type DataType = u32;
    }

    #[doc = "Master region, base address"]
    pub type MsAddr = crate::RegValueT<MsAddr_SPEC>;

    impl MsAddr {
        #[doc = "This field specifies the base address of the master region. The base address of the region is the address of the SL_ADDR register."]
        #[inline(always)]
        pub fn addr26(
            self,
        ) -> crate::common::RegisterField<6, 0x3ffffff, 1, 0, u32, u32, MsAddr_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<
                6,
                0x3ffffff,
                1,
                0,
                u32,
                u32,
                MsAddr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for MsAddr {
        #[inline(always)]
        fn default() -> MsAddr {
            <crate::RegValueT<MsAddr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsSize_SPEC;
    impl crate::sealed::RegSpec for MsSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Master region, size"]
    pub type MsSize = crate::RegValueT<MsSize_SPEC>;

    impl MsSize {
        #[doc = "This field specifies the size of the master region:\n\'5\': 64 B region\n\nThe master region includes the SL_ADDR, SL_SIZE, SL_ATT0, ..., SL_ATT3, MS_ADDR, MS_SIZE, MS_ATT0, ..., MS_ATT3 registers. Therefore, the access privileges for all these registers is determined by MS_ATT0, ..., MS_ATT3."]
        #[inline(always)]
        pub fn region_size(
            self,
        ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, MsSize_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<24,0x1f,1,0,u8,u8,MsSize_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Master region enable:\n\'1\': Enabled."]
        #[inline(always)]
        pub fn valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, MsSize_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,MsSize_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsSize {
        #[inline(always)]
        fn default() -> MsSize {
            <crate::RegValueT<MsSize_SPEC> as RegisterValue<_>>::new(2231369728)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt0_SPEC;
    impl crate::sealed::RegSpec for MsAtt0_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 0"]
    pub type MsAtt0 = crate::RegValueT<MsAtt0_SPEC>;

    impl MsAtt0 {
        #[doc = "Protection context 0, user read enable:\n\'0\': Disabled (user, read accesses are NOT allowed).\n\'1\': Enabled (user, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, user write enable:\n\'0\': Disabled (user, write accesses are NOT allowed).\n\'1\': Enabled (user, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged read enable:\n\'0\': Disabled (privileged, read accesses are NOT allowed).\n\'1\': Enabled (privileged, read accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, privileged write enable:\n\'0\': Disabled (privileged, write accesses are NOT allowed).\n\'1\': Enabled (privileged, write accesses are allowed)."]
        #[inline(always)]
        pub fn pc0_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 0, non-secure:\n\'0\': Secure (secure accesses allowed, non-secure access NOT allowed).\n\'1\': Non-secure (both secure and non-secure accesses allowed)."]
        #[inline(always)]
        pub fn pc0_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, user read enable."]
        #[inline(always)]
        pub fn pc1_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, user write enable."]
        #[inline(always)]
        pub fn pc1_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged read enable."]
        #[inline(always)]
        pub fn pc1_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 1, privileged write enable."]
        #[inline(always)]
        pub fn pc1_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 1, non-secure."]
        #[inline(always)]
        pub fn pc1_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, user read enable."]
        #[inline(always)]
        pub fn pc2_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 2, user write enable."]
        #[inline(always)]
        pub fn pc2_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged read enable."]
        #[inline(always)]
        pub fn pc2_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 2, privileged write enable."]
        #[inline(always)]
        pub fn pc2_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 2, non-secure."]
        #[inline(always)]
        pub fn pc2_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, user read enable."]
        #[inline(always)]
        pub fn pc3_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 3, user write enable."]
        #[inline(always)]
        pub fn pc3_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged read enable."]
        #[inline(always)]
        pub fn pc3_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt0_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt0_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 3, privileged write enable."]
        #[inline(always)]
        pub fn pc3_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 3, non-secure."]
        #[inline(always)]
        pub fn pc3_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt0_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt0_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt0 {
        #[inline(always)]
        fn default() -> MsAtt0 {
            <crate::RegValueT<MsAtt0_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt1_SPEC;
    impl crate::sealed::RegSpec for MsAtt1_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 1"]
    pub type MsAtt1 = crate::RegValueT<MsAtt1_SPEC>;

    impl MsAtt1 {
        #[doc = "Protection context 4, user read enable."]
        #[inline(always)]
        pub fn pc4_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 4, user write enable."]
        #[inline(always)]
        pub fn pc4_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged read enable."]
        #[inline(always)]
        pub fn pc4_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 4, privileged write enable."]
        #[inline(always)]
        pub fn pc4_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 4, non-secure."]
        #[inline(always)]
        pub fn pc4_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, user read enable."]
        #[inline(always)]
        pub fn pc5_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 5, user write enable."]
        #[inline(always)]
        pub fn pc5_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged read enable."]
        #[inline(always)]
        pub fn pc5_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 5, privileged write enable."]
        #[inline(always)]
        pub fn pc5_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 5, non-secure."]
        #[inline(always)]
        pub fn pc5_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, user read enable."]
        #[inline(always)]
        pub fn pc6_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 6, user write enable."]
        #[inline(always)]
        pub fn pc6_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged read enable."]
        #[inline(always)]
        pub fn pc6_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 6, privileged write enable."]
        #[inline(always)]
        pub fn pc6_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 6, non-secure."]
        #[inline(always)]
        pub fn pc6_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, user read enable."]
        #[inline(always)]
        pub fn pc7_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 7, user write enable."]
        #[inline(always)]
        pub fn pc7_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged read enable."]
        #[inline(always)]
        pub fn pc7_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt1_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt1_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 7, privileged write enable."]
        #[inline(always)]
        pub fn pc7_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 7, non-secure."]
        #[inline(always)]
        pub fn pc7_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt1_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt1_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt1 {
        #[inline(always)]
        fn default() -> MsAtt1 {
            <crate::RegValueT<MsAtt1_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt2_SPEC;
    impl crate::sealed::RegSpec for MsAtt2_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 2"]
    pub type MsAtt2 = crate::RegValueT<MsAtt2_SPEC>;

    impl MsAtt2 {
        #[doc = "Protection context 8, user read enable."]
        #[inline(always)]
        pub fn pc8_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 8, user write enable."]
        #[inline(always)]
        pub fn pc8_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged read enable."]
        #[inline(always)]
        pub fn pc8_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 8, privileged write enable."]
        #[inline(always)]
        pub fn pc8_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 8, non-secure."]
        #[inline(always)]
        pub fn pc8_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, user read enable."]
        #[inline(always)]
        pub fn pc9_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 9, user write enable."]
        #[inline(always)]
        pub fn pc9_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged read enable."]
        #[inline(always)]
        pub fn pc9_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 9, privileged write enable."]
        #[inline(always)]
        pub fn pc9_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 9, non-secure."]
        #[inline(always)]
        pub fn pc9_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, user read enable."]
        #[inline(always)]
        pub fn pc10_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 10, user write enable."]
        #[inline(always)]
        pub fn pc10_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged read enable."]
        #[inline(always)]
        pub fn pc10_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 10, privileged write enable."]
        #[inline(always)]
        pub fn pc10_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 10, non-secure."]
        #[inline(always)]
        pub fn pc10_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, user read enable."]
        #[inline(always)]
        pub fn pc11_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 11, user write enable."]
        #[inline(always)]
        pub fn pc11_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged read enable."]
        #[inline(always)]
        pub fn pc11_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt2_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt2_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 11, privileged write enable."]
        #[inline(always)]
        pub fn pc11_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 11, non-secure."]
        #[inline(always)]
        pub fn pc11_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt2_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt2_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt2 {
        #[inline(always)]
        fn default() -> MsAtt2 {
            <crate::RegValueT<MsAtt2_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MsAtt3_SPEC;
    impl crate::sealed::RegSpec for MsAtt3_SPEC {
        type DataType = u32;
    }

    #[doc = "Master attributes 3"]
    pub type MsAtt3 = crate::RegValueT<MsAtt3_SPEC>;

    impl MsAtt3 {
        #[doc = "Protection context 12, user read enable."]
        #[inline(always)]
        pub fn pc12_ur(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 12, user write enable."]
        #[inline(always)]
        pub fn pc12_uw(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged read enable."]
        #[inline(always)]
        pub fn pc12_pr(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 12, privileged write enable."]
        #[inline(always)]
        pub fn pc12_pw(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 12, non-secure."]
        #[inline(always)]
        pub fn pc12_ns(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, user read enable."]
        #[inline(always)]
        pub fn pc13_ur(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 13, user write enable."]
        #[inline(always)]
        pub fn pc13_uw(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged read enable."]
        #[inline(always)]
        pub fn pc13_pr(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<10,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 13, privileged write enable."]
        #[inline(always)]
        pub fn pc13_pw(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 13, non-secure."]
        #[inline(always)]
        pub fn pc13_ns(
            self,
        ) -> crate::common::RegisterFieldBool<12, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<12,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, user read enable."]
        #[inline(always)]
        pub fn pc14_ur(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 14, user write enable."]
        #[inline(always)]
        pub fn pc14_uw(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged read enable."]
        #[inline(always)]
        pub fn pc14_pr(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 14, privileged write enable."]
        #[inline(always)]
        pub fn pc14_pw(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 14, non-secure."]
        #[inline(always)]
        pub fn pc14_ns(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<20,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, user read enable."]
        #[inline(always)]
        pub fn pc15_ur(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 15, user write enable."]
        #[inline(always)]
        pub fn pc15_uw(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged read enable."]
        #[inline(always)]
        pub fn pc15_pr(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, MsAtt3_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,MsAtt3_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Protection context 15, privileged write enable."]
        #[inline(always)]
        pub fn pc15_pw(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Protection context 15, non-secure."]
        #[inline(always)]
        pub fn pc15_ns(
            self,
        ) -> crate::common::RegisterFieldBool<28, 1, 0, MsAtt3_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<28,1,0,MsAtt3_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MsAtt3 {
        #[inline(always)]
        fn default() -> MsAtt3 {
            <crate::RegValueT<MsAtt3_SPEC> as RegisterValue<_>>::new(522133279)
        }
    }
}
