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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:50 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"Peripheral Protection Controller"]
unsafe impl ::core::marker::Send for super::Ppc {}
unsafe impl ::core::marker::Sync for super::Ppc {}
impl super::Ppc {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "Peripheral Protection Controller"]
    #[inline(always)]
    pub const fn ppc(self) -> crate::ppc::Ppc {
        unsafe { crate::ppc::_Ppc::_svd2pac_from_ptr(self._svd2pac_as_ptr().add(0usize)) }
    }
}

#[doc = "Peripheral Protection Controller"]
#[non_exhaustive]
pub struct _Ppc;

#[doc = "Peripheral Protection Controller"]
pub type Ppc = &'static _Ppc;

unsafe impl ::core::marker::Sync for _Ppc {}
impl _Ppc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "PPC Control Registers"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<ppc::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppc::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Locked Mask"]
    #[inline(always)]
    pub const fn lock_mask(
        &self,
    ) -> &'static crate::common::Reg<ppc::LockMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ppc::LockMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Protection Context Mask"]
    #[inline(always)]
    pub const fn pc_mask(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<ppc::PcMask_SPEC, crate::common::RW>,
        1024,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1000usize))
        }
    }

    #[doc = "Non-secure attribute"]
    #[inline(always)]
    pub const fn ns_att(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<ppc::NsAtt_SPEC, crate::common::RW>,
        32,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x2000usize))
        }
    }

    #[doc = "Secure Privilege Attribute"]
    #[inline(always)]
    pub const fn s_p_att(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<ppc::SPAtt_SPEC, crate::common::RW>,
        32,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x2400usize))
        }
    }

    #[doc = "Non-secure Privilege Attribute"]
    #[inline(always)]
    pub const fn ns_p_att(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<ppc::NsPAtt_SPEC, crate::common::RW>,
        32,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x4000usize))
        }
    }

    #[doc = "Region Address"]
    #[inline(always)]
    pub fn r_addr(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::ppc::ppc::_RAddr, 222, 0x4> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x5000usize))
        }
    }

    #[doc = "Region Attribute"]
    #[inline(always)]
    pub fn r_att(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::ppc::ppc::_RAtt, 222, 0x4> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x6000usize))
        }
    }
}

unsafe impl AsPtr for _Ppc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ppc {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctl_SPEC;
    impl crate::sealed::RegSpec for Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "PPC Control Registers"]
    pub type Ctl = crate::RegValueT<Ctl_SPEC>;

    impl Ctl {
        #[doc = "Response Configuration. This field configures the security violation response.\n0 - Read-Zero Write Ignore (RZWI)\n1 - Bus Error"]
        #[inline(always)]
        pub fn resp_cfg(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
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

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct LockMask_SPEC;
    impl crate::sealed::RegSpec for LockMask_SPEC {
        type DataType = u32;
    }

    #[doc = "Locked Mask"]
    pub type LockMask = crate::RegValueT<LockMask_SPEC>;

    impl LockMask {
        #[doc = "A mask that indicates which protection contexts are \'locked\'.  Once locked, a protection context cannot be unlocked until the next reset or power cycle. Bit i specifies the locked status for protection context i.\n0: The protection context is unlocked.\n1: The protection context is locked.\n\nWhen a PC is locked, the PPC_PC_MASK, PPC_NS_ATT and PPC_S_P_ATT register bits for peripheral regions to which this PC has access can no longer be modified (PPC_NS_P_ATT is not subject to these restrictions).  The one exception to this is that PPC_PC_MASK bits associated with other protection contexts that are not themselves locked can still be cleared (but not set)."]
        #[inline(always)]
        pub fn lock_mask(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            LockMask_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                LockMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for LockMask {
        #[inline(always)]
        fn default() -> LockMask {
            <crate::RegValueT<LockMask_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PcMask_SPEC;
    impl crate::sealed::RegSpec for PcMask_SPEC {
        type DataType = u32;
    }

    #[doc = "Protection Context Mask"]
    pub type PcMask = crate::RegValueT<PcMask_SPEC>;

    impl PcMask {
        #[doc = "A mask that indicates which protection contexts have access to a peripheral region.  Bit i specifies the access for protection context i.\n0: The protection context has no access to this region.\n1: The protection context has access to this region, subject to secure and privilege attribute constraints setup in PPC_NS_ATT, PPC_S_P_ATT, PPC_NS_P_ATT registers)"]
        #[inline(always)]
        pub fn pc_mask(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcMask_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                PcMask_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for PcMask {
        #[inline(always)]
        fn default() -> PcMask {
            <crate::RegValueT<PcMask_SPEC> as RegisterValue<_>>::new(4294967295)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NsAtt_SPEC;
    impl crate::sealed::RegSpec for NsAtt_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure attribute"]
    pub type NsAtt = crate::RegValueT<NsAtt_SPEC>;

    impl NsAtt {
        #[doc = "Non-Secure. Each bit indicates whether access to a peripheral region must be secure or non-secure:\nIF SECURITY_AWARE=0\n0 - allow only secure access to respective peripheral region.\n1 - allow only non-secure access to respective peripheral region.\nIF SECURITY_AWARE=1\n0 - allow only secure access to respective peripheral region.\n1 - allows both secure and non-secure access to respective peripheral region.\n(Note that, depending on this setting the privilege access requirement for this region is specified in the corresponding PPC_S_P_ATT or PPC_NS_P_ATT register)"]
        #[inline(always)]
        pub fn ns(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            NsAtt_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                NsAtt_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for NsAtt {
        #[inline(always)]
        fn default() -> NsAtt {
            <crate::RegValueT<NsAtt_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SPAtt_SPEC;
    impl crate::sealed::RegSpec for SPAtt_SPEC {
        type DataType = u32;
    }

    #[doc = "Secure Privilege Attribute"]
    pub type SPAtt = crate::RegValueT<SPAtt_SPEC>;

    impl SPAtt {
        #[doc = "Secure Privilege. Each bit indicates whether access to a secure peripheral region requires privilege:\n0 - allow only secure privileged access to respective peripheral region.\n1 - allow only secure unprivileged or privileged access to respective peripheral region."]
        #[inline(always)]
        pub fn s_p(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SPAtt_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                SPAtt_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for SPAtt {
        #[inline(always)]
        fn default() -> SPAtt {
            <crate::RegValueT<SPAtt_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NsPAtt_SPEC;
    impl crate::sealed::RegSpec for NsPAtt_SPEC {
        type DataType = u32;
    }

    #[doc = "Non-secure Privilege Attribute"]
    pub type NsPAtt = crate::RegValueT<NsPAtt_SPEC>;

    impl NsPAtt {
        #[doc = "Non-Secure Privilege. Each bit indicates whether access to a non-secure peripheral region requires privilege:\n0 - allow only non-secure privileged access to respective peripheral region.\n1 - allow only non-secure unprivileged or privileged access to respective peripheral region."]
        #[inline(always)]
        pub fn ns_p(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            NsPAtt_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                NsPAtt_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for NsPAtt {
        #[inline(always)]
        fn default() -> NsPAtt {
            <crate::RegValueT<NsPAtt_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc = "Region Address"]
    #[non_exhaustive]
    pub struct _RAddr;

    #[doc = "Region Address"]
    pub type RAddr = &'static _RAddr;

    unsafe impl ::core::marker::Sync for _RAddr {}
    impl _RAddr {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Region Address"]
        #[inline(always)]
        pub const fn r_addr(
            &self,
        ) -> &'static crate::common::Reg<r_addr::RAddr_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<r_addr::RAddr_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _RAddr {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod r_addr {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RAddr_SPEC;
        impl crate::sealed::RegSpec for RAddr_SPEC {
            type DataType = u32;
        }

        #[doc = "Region Address"]
        pub type RAddr = crate::RegValueT<RAddr_SPEC>;

        impl RAddr {
            #[doc = "This field specifies the base address of the peripheral region. The region size is defined by R_ATTR.R_SIZE. A region of n Bytes mus be n Byte aligned. Therefore, some of the lesser significant address bits of ADDR must be \'0\'s. E.g., a 64KB address region (R_SIZE is \'15\') must be 64 KByte aligned, and R_ADDR\\[13:0\\] must be \'0\'s."]
            #[inline(always)]
            pub fn r_addr(
                self,
            ) -> crate::common::RegisterField<
                2,
                0x3fffffff,
                1,
                0,
                u32,
                u32,
                RAddr_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    2,
                    0x3fffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RAddr_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RAddr {
            #[inline(always)]
            fn default() -> RAddr {
                <crate::RegValueT<RAddr_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "Region Attribute"]
    #[non_exhaustive]
    pub struct _RAtt;

    #[doc = "Region Attribute"]
    pub type RAtt = &'static _RAtt;

    unsafe impl ::core::marker::Sync for _RAtt {}
    impl _RAtt {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "Region Attribute"]
        #[inline(always)]
        pub const fn r_att(
            &self,
        ) -> &'static crate::common::Reg<r_att::RAtt_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<r_att::RAtt_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _RAtt {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod r_att {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RAtt_SPEC;
        impl crate::sealed::RegSpec for RAtt_SPEC {
            type DataType = u32;
        }

        #[doc = "Region Attribute"]
        pub type RAtt = crate::RegValueT<RAtt_SPEC>;

        impl RAtt {
            #[doc = "This field specifies the size of the peripheral region:\n\'0\': Undefined.\n\'1\': 4 B region (this is the smallest region size).\n\'2\': 8 B region\n\'3\': 16 B region\n\'4\': 32 B region\n\'5\': 64 B region\n\'6\': 128 B region\n\'7\': 256 B region\n\'8\': 512 B region\n\'9\': 1 KB region\n\'10\': 2 KB region\n\'11\': 4 KB region\n\'12\': 8 KB region\n\'13\': 16 KB region\n\'14\': 32 KB region\n\'15\': 64 KB region\n\'16\': 128 KB region\n\'17\': 256 KB region\n\'18\': 512 KB region\n\'19\': 1 MB region\n\'20\': 2 MB region\n\'21\': 4 MB region\n\'22\': 8 MB region\n\'23\': 16 MB region\n\'24\': 32 MB region\n\'25\': 64 MB region\n\'26\': 128 MB region\n\'27\': 256 MB region\n\'28\': 512 MB region\n\'29\': 1 GB region\n\'30\': 2 GB region\n\'31\': 4 GB region"]
            #[inline(always)]
            pub fn r_size(
                self,
            ) -> crate::common::RegisterField<24, 0x1f, 1, 0, u8, u8, RAtt_SPEC, crate::common::R>
            {
                crate::common::RegisterField::<24,0x1f,1,0,u8,u8,RAtt_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RAtt {
            #[inline(always)]
            fn default() -> RAtt {
                <crate::RegValueT<RAtt_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}
