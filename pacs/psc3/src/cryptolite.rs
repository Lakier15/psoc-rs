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
#[doc = r"N/A"]
unsafe impl ::core::marker::Send for super::Cryptolite {}
unsafe impl ::core::marker::Sync for super::Cryptolite {}
impl super::Cryptolite {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "AES descriptor pointer"]
    #[inline(always)]
    pub const fn aes_descr(
        &self,
    ) -> &'static crate::common::Reg<self::AesDescr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AesDescr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "VU descriptor pointer"]
    #[inline(always)]
    pub const fn vu_descr(
        &self,
    ) -> &'static crate::common::Reg<self::VuDescr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VuDescr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "SHA descriptor pointer"]
    #[inline(always)]
    pub const fn sha_descr(
        &self,
    ) -> &'static crate::common::Reg<self::ShaDescr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ShaDescr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(192usize),
            )
        }
    }

    #[doc = "Error interrupt"]
    #[inline(always)]
    pub const fn intr_error(
        &self,
    ) -> &'static crate::common::Reg<self::IntrError_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrError_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(240usize),
            )
        }
    }

    #[doc = "Error interrupt set"]
    #[inline(always)]
    pub const fn intr_error_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrErrorSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrErrorSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(244usize),
            )
        }
    }

    #[doc = "Error interrupt mask"]
    #[inline(always)]
    pub const fn intr_error_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrErrorMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrErrorMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(248usize),
            )
        }
    }

    #[doc = "Error interrupt masked"]
    #[inline(always)]
    pub const fn intr_error_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrErrorMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrErrorMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(252usize),
            )
        }
    }

    #[doc = "TRNG control 0"]
    #[inline(always)]
    pub const fn trng_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::TrngCtl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngCtl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "TRNG control 1"]
    #[inline(always)]
    pub const fn trng_ctl1(
        &self,
    ) -> &'static crate::common::Reg<self::TrngCtl1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngCtl1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "TRNG status"]
    #[inline(always)]
    pub const fn trng_status(
        &self,
    ) -> &'static crate::common::Reg<self::TrngStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrngStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "TRNG result"]
    #[inline(always)]
    pub const fn trng_result(
        &self,
    ) -> &'static crate::common::Reg<self::TrngResult_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrngResult_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "TRNG GARO control"]
    #[inline(always)]
    pub const fn trng_garo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrngGaroCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngGaroCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(288usize),
            )
        }
    }

    #[doc = "TRNG FIRO control"]
    #[inline(always)]
    pub const fn trng_firo_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrngFiroCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngFiroCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(292usize),
            )
        }
    }

    #[doc = "TRNG monitor control"]
    #[inline(always)]
    pub const fn trng_mon_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngMonCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(320usize),
            )
        }
    }

    #[doc = "TRNG monitor RC control"]
    #[inline(always)]
    pub const fn trng_mon_rc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonRcCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngMonRcCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(336usize),
            )
        }
    }

    #[doc = "TRNG monitor RC status 0"]
    #[inline(always)]
    pub const fn trng_mon_rc_status0(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonRcStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrngMonRcStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(344usize),
            )
        }
    }

    #[doc = "TRNG monitor RC status 1"]
    #[inline(always)]
    pub const fn trng_mon_rc_status1(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonRcStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrngMonRcStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(348usize),
            )
        }
    }

    #[doc = "TRNG monitor AP control"]
    #[inline(always)]
    pub const fn trng_mon_ap_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonApCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrngMonApCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(352usize),
            )
        }
    }

    #[doc = "TRNG monitor AP status 0"]
    #[inline(always)]
    pub const fn trng_mon_ap_status0(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonApStatus0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrngMonApStatus0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(360usize),
            )
        }
    }

    #[doc = "TRNG monitor AP status 1"]
    #[inline(always)]
    pub const fn trng_mon_ap_status1(
        &self,
    ) -> &'static crate::common::Reg<self::TrngMonApStatus1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TrngMonApStatus1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(364usize),
            )
        }
    }

    #[doc = "TRNG interrupt"]
    #[inline(always)]
    pub const fn intr_trng(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTrng_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrTrng_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(496usize),
            )
        }
    }

    #[doc = "TRNG Interrupt set"]
    #[inline(always)]
    pub const fn intr_trng_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTrngSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrTrngSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(500usize),
            )
        }
    }

    #[doc = "TRNG Interrupt mask"]
    #[inline(always)]
    pub const fn intr_trng_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTrngMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrTrngMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(504usize),
            )
        }
    }

    #[doc = "TRNG Interrupt masked"]
    #[inline(always)]
    pub const fn intr_trng_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTrngMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrTrngMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(508usize),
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

#[doc = "Control"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "User/privileged access control:\n\'0\': user mode.\n\'1\': privileged mode.\n\nThis field is set with the user/privileged access control of the transaction that writes any (including possible memory holes in the IP aperture) of the CRYPTO component registers; i.e. the access control is inherited from the write transaction and not specified by the transaction write data.\n\nAll CRYPTO component master transactions use the P field for the user/privileged access control (\'hprot\\[1\\]\')."]
    #[inline(always)]
    pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Secure/on-secure access control:\n\'0\': secure.\n\'1\': non-secure.\n\nThis field is set with the secure/non-secure access control of the transaction that writes  any (including possible memory holes in the IP aperture) of the CRYPTO component registers; i.e. the access control is inherited from the write transaction and not specified by the transaction write data.\n\nAll CRYPTO component master transactions use the NS field for the secure/non-secure access control (\'hprot\\[4\\]\')."]
    #[inline(always)]
    pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ctl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Ctl_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Protection context.\n\nThis field is set with the protection context of the transaction that writes any (including possible memory holes in the IP aperture) of the CRYPTO component registers; i.e. the context is inherited from the write transaction and not specified by the transaction write data.\n\nAll CRYPTO component master transactions use the PC field for the protection context."]
    #[inline(always)]
    pub fn pc(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Ctl_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Ctl_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Master identifier of the cryptography IP. This is a design time configurable parameter."]
    #[inline(always)]
    pub fn ms(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Ctl_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,Ctl_SPEC,crate::common::R>::from_register(self,0)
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
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Status"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Busy indication:\n\'0\': IP not busy.\n\'1\': IP busy (AES, SHA or VU functionality (TRNG functionality NOT included))."]
    #[inline(always)]
    pub fn busy(self) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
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
pub struct AesDescr_SPEC;
impl crate::sealed::RegSpec for AesDescr_SPEC {
    type DataType = u32;
}

#[doc = "AES descriptor pointer"]
pub type AesDescr = crate::RegValueT<AesDescr_SPEC>;

impl AesDescr {
    #[doc = "AES descriptor pointer. The descriptor points to a structure with 32-bit words:\nWord 0: Pointer to a 128-bit AES key.\nWord 1: Pointer to a 128-bit source/plaintext.\nWord 2: Pointer to a 128-bit destination/ciphertext.\n\nA write to this register automatically starts a 128-bit AES encryption in ECB mode. The write ONLY takes effect when the IP is NOT busy (STATUS.BUSY is \'0\'). The write will be made pending/blocked as long as the IP is busy.\n\nNote: the pointers must be 4B aligned.\n\nNote: HW updates this field when the AES engine is busy."]
    #[inline(always)]
    pub fn ptr(
        self,
    ) -> crate::common::RegisterField<2, 0x3fffffff, 1, 0, u32, u32, AesDescr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            AesDescr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for AesDescr {
    #[inline(always)]
    fn default() -> AesDescr {
        <crate::RegValueT<AesDescr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VuDescr_SPEC;
impl crate::sealed::RegSpec for VuDescr_SPEC {
    type DataType = u32;
}

#[doc = "VU descriptor pointer"]
pub type VuDescr = crate::RegValueT<VuDescr_SPEC>;

impl VuDescr {
    #[doc = "VU descriptor pointer. The descriptor points to a structure with 32-bit words:\nWord 0: Control word. Specifies operand size in 32-bit word multiples.\n- WORD\\[7:0\\]: Source operand 0 32-bit words (minus 1).\n- WORD\\[15:8\\]: Source operand 1 32-bit words (minus 1).\n- WORD\\[24:16\\]: Destination operand 32-bit words (minus 1).\n- WORD\\[31:28\\]: Opcode. \'0\': multiplication (MUL), \'1\': addition (ADD), \'2\': subtraction (SUB), \'3\': exclusive or (XOR), \'4\': binary multiplication (XMUL), \'5\': logical shift right by 1 (LSR1), \'6\': logical shift left by 1 (LSL1), \'7\': logical shift right (LSR), \'8\': conditional syubtraction (COND_SUB). \'9\': move (MOV).\nWord 1: Pointer to source 0.\nWord 2: Pointer to source 1.\nWord 3: Pointer to destination.\n\nA write to this register automatically starts a VU operation. The write ONLY takes effect when the IP is NOT busy (STATUS.BUSY is \'0\'). The write will be made pending/blocked as long as the IP is busy.\n\nNote: the pointers must be 4B aligned.\n\nNote: HW updates this field when the VU engine is busy."]
    #[inline(always)]
    pub fn ptr(
        self,
    ) -> crate::common::RegisterField<2, 0x3fffffff, 1, 0, u32, u32, VuDescr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x3fffffff,1,0,u32,u32,VuDescr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for VuDescr {
    #[inline(always)]
    fn default() -> VuDescr {
        <crate::RegValueT<VuDescr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ShaDescr_SPEC;
impl crate::sealed::RegSpec for ShaDescr_SPEC {
    type DataType = u32;
}

#[doc = "SHA descriptor pointer"]
pub type ShaDescr = crate::RegValueT<ShaDescr_SPEC>;

impl ShaDescr {
    #[doc = "SHA-256 descriptor pointer. The descriptor points to a structure with 32-bit words:\nFor message schedule function:\nWord 0: Control word.\n- WORD0\\[28\\]: \'0\' for message schedule function.\nWord 1: Pointer to 512 b message chunk (input).\nWord 2: Pointer to 64 * 32 b word message schedule array (output).\nFor process function:\nWord 0: Control word.\n- WORD0\\[28\\]: \'1\' for process function.\nWord 1: Pointer to 8 * 32 b word current hash value (input) and new hash value (output).\nWord 2: Pointer to 64 * 32 b word message schedule array (input).\n\nA write to this register automatically starts a SHA-256 operation. The write ONLY takes effect when the IP is NOT busy (STATUS.BUSY is \'0\'). The write will be made pending/blocked as long as the IP is busy.\n\nNote: the pointers must be 32-bit word aligned.\n\nNote: HW updates this field when the SHA-256 engine is busy."]
    #[inline(always)]
    pub fn ptr(
        self,
    ) -> crate::common::RegisterField<2, 0x3fffffff, 1, 0, u32, u32, ShaDescr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            ShaDescr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ShaDescr {
    #[inline(always)]
    fn default() -> ShaDescr {
        <crate::RegValueT<ShaDescr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrError_SPEC;
impl crate::sealed::RegSpec for IntrError_SPEC {
    type DataType = u32;
}

#[doc = "Error interrupt"]
pub type IntrError = crate::RegValueT<IntrError_SPEC>;

impl IntrError {
    #[doc = "AHB-Lite master interface bus error or ECC error. Note that the IP terminates its AES, SHA or VU functionality when it detects an error.\n\nNote: The error is sticky. This allows SW to check for an error after a series of operations, rather than checking after every individual operation."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrError_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrError_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrError {
    #[inline(always)]
    fn default() -> IntrError {
        <crate::RegValueT<IntrError_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrErrorSet_SPEC;
impl crate::sealed::RegSpec for IntrErrorSet_SPEC {
    type DataType = u32;
}

#[doc = "Error interrupt set"]
pub type IntrErrorSet = crate::RegValueT<IntrErrorSet_SPEC>;

impl IntrErrorSet {
    #[doc = "Write this field with \'1\' to set corresponding INTR_ERROR field to \'1\' (a write of \'0\' has no effect)."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrErrorSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrErrorSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrErrorSet {
    #[inline(always)]
    fn default() -> IntrErrorSet {
        <crate::RegValueT<IntrErrorSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrErrorMask_SPEC;
impl crate::sealed::RegSpec for IntrErrorMask_SPEC {
    type DataType = u32;
}

#[doc = "Error interrupt mask"]
pub type IntrErrorMask = crate::RegValueT<IntrErrorMask_SPEC>;

impl IntrErrorMask {
    #[doc = "Mask for corresponding field in INTR_ERROR register."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrErrorMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrErrorMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrErrorMask {
    #[inline(always)]
    fn default() -> IntrErrorMask {
        <crate::RegValueT<IntrErrorMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrErrorMasked_SPEC;
impl crate::sealed::RegSpec for IntrErrorMasked_SPEC {
    type DataType = u32;
}

#[doc = "Error interrupt masked"]
pub type IntrErrorMasked = crate::RegValueT<IntrErrorMasked_SPEC>;

impl IntrErrorMasked {
    #[doc = "Logical and of corresponding INTR_ERROR and INTR_ERROR_MASK fields."]
    #[inline(always)]
    pub fn bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrErrorMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrErrorMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrErrorMasked {
    #[inline(always)]
    fn default() -> IntrErrorMasked {
        <crate::RegValueT<IntrErrorMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngCtl0_SPEC;
impl crate::sealed::RegSpec for TrngCtl0_SPEC {
    type DataType = u32;
}

#[doc = "TRNG control 0"]
pub type TrngCtl0 = crate::RegValueT<TrngCtl0_SPEC>;

impl TrngCtl0 {
    #[doc = "Specifies the clock divider that is used to sample oscillator data. This clock divider is wrt. The IP clock.\n\'0\': sample clock is the IP clock.\n\'1\': sample clock is the IP clock divided by 2.\n...\n\'255\': sample clock is the IP clock divided by 256."]
    #[inline(always)]
    pub fn sample_clock_div(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrngCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the clock divider that is used to produce reduced bits.\n\'0\': 1 reduced bit is produced for each sample.\n\'1\': 1 reduced bit is produced for each 2 samples.\n...\n\'255\': 1 reduced bit is produced for each 256 samples.\n\nThe reduced bits are considered random bits and shifted into TRNG_RESULT.DATA."]
    #[inline(always)]
    pub fn red_clock_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TrngCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies an initialization delay: number of removed/dropped samples before reduced bits are generated. This field should be programmed in the range \\[1, 255\\]. After starting the oscillators, at least the first 2 samples should be removed/dropped to clear the state of internal synchronizers. In addition, it is advised to drop at least the second 2 samples from the oscillators (to circumvent the semi-predictable oscillator startup behavior). This result in the default field value of \'3\'. Field encoding is as follows:\n\'0\': 1 sample is dropped.\n\'1\': 2 samples are dropped.\n...\n\'255\': 256 samples are dropped.\n\nThe INTR.INITIALIZED interrupt cause is set to \'1\', when the initialization delay is passed."]
    #[inline(always)]
    pub fn init_delay(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TrngCtl0_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if the \'von Neumann corrector\' is disabled or enabled:\n\'0\': disabled.\n\'1\': enabled.\nThe \'von Neumann corrector\' post-processes the reduced bits to remove a \'0\' or \'1\' bias. The corrector operates on reduced bit pairs (\'oldest bit, newest bit\'):\n\'00\': no bit is produced.\n\'01\': \'0\' bit is produced (oldest bit).\n\'10\': \'1\' bit is produced (oldest bit).\n\'11\': no bit is produced.\nNote that the corrector produces bits at a random pace and at a frequency that is 1/4 of the reduced bit frequency (reduced bits are processed in pairs, and half of the pairs do NOT produce a bit)."]
    #[inline(always)]
    pub fn von_neumann_corr(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, TrngCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if the feedback of the reducution state is enabled:\n\'0\': Disabled.\n\'1\': Enabled.\n\nNote: This field is added in the \'mxcryptolite\' IP to address CDT#337111, in which it was observed that the reduction state feedback reduces  the effectiveness of the \'von Neumann corrector\'. The default value is \'1\' to provide backward compatibility."]
    #[inline(always)]
    pub fn feedback_en(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, TrngCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if TRNG functionality is stopped on an adaptive proportion test detection (when HW sets INTR_ERROR.TRNG_AP_DETECT to \'1\'):\n\'0\': Functionality is NOT stopped.\n\'1\': Functionality is stopped (TRNG_CTL1 fields are set to \'0\' by HW). The DAS bitstream is set to \'0\'."]
    #[inline(always)]
    pub fn stop_on_ap_detect(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, TrngCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if TRNG functionality is stopped on a repetition count test detection (when HW sets INTR_ERROR.TRNG_RC_DETECT to \'1\'):\n\'0\': Functionality is NOT stopped.\n\'1\': Functionality is stopped (TRNG_CTL1 fields are set to \'0\' by HW). The DAS bitstream is set to \'0\'."]
    #[inline(always)]
    pub fn stop_on_rc_detect(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, TrngCtl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,TrngCtl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngCtl0 {
    #[inline(always)]
    fn default() -> TrngCtl0 {
        <crate::RegValueT<TrngCtl0_SPEC> as RegisterValue<_>>::new(855834624)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngCtl1_SPEC;
impl crate::sealed::RegSpec for TrngCtl1_SPEC {
    type DataType = u32;
}

#[doc = "TRNG control 1"]
pub type TrngCtl1 = crate::RegValueT<TrngCtl1_SPEC>;

impl TrngCtl1 {
    #[doc = "FW sets this field to \'1\' to enable the ring oscillator with 11 inverters."]
    #[inline(always)]
    pub fn ro11_en(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrngCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, TrngCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the ring oscillator with 15 inverters."]
    #[inline(always)]
    pub fn ro15_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, TrngCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, TrngCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the fixed Galois ring oscillator with 15 inverters."]
    #[inline(always)]
    pub fn garo15_en(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, TrngCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, TrngCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the programmable Galois ring oscillator with up to 31 inverters. The TRNG_GARO_CTL register specifies the programmable polynomial."]
    #[inline(always)]
    pub fn garo31_en(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, TrngCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, TrngCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the fixed Fibonacci ring oscillator with 15 inverters."]
    #[inline(always)]
    pub fn firo15_en(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, TrngCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, TrngCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "FW sets this field to \'1\' to enable the programmable Fibonacci ring oscillator with up to 31 inverters. The TRNG_FIRO_CTL register specifies the programmable polynomial."]
    #[inline(always)]
    pub fn firo31_en(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, TrngCtl1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, TrngCtl1_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TrngCtl1 {
    #[inline(always)]
    fn default() -> TrngCtl1 {
        <crate::RegValueT<TrngCtl1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngStatus_SPEC;
impl crate::sealed::RegSpec for TrngStatus_SPEC {
    type DataType = u32;
}

#[doc = "TRNG status"]
pub type TrngStatus = crate::RegValueT<TrngStatus_SPEC>;

impl TrngStatus {
    #[doc = "Reflects the state of the true random number generator:\n\'0\': Not initialized (TRNG_CTL0.INIT_DELAY has NOT passed).\n\'1\': Initialized (TRNG_CTL0.INIT_DELAY has passed)."]
    #[inline(always)]
    pub fn initialized(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrngStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,TrngStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngStatus {
    #[inline(always)]
    fn default() -> TrngStatus {
        <crate::RegValueT<TrngStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngResult_SPEC;
impl crate::sealed::RegSpec for TrngResult_SPEC {
    type DataType = u32;
}

#[doc = "TRNG result"]
pub type TrngResult = crate::RegValueT<TrngResult_SPEC>;

impl TrngResult {
    #[doc = "Generated 32-bit true random number. The INTR.DATA_AVAILABLE interrupt cause is activated when the number is generated."]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TrngResult_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrngResult_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrngResult {
    #[inline(always)]
    fn default() -> TrngResult {
        <crate::RegValueT<TrngResult_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngGaroCtl_SPEC;
impl crate::sealed::RegSpec for TrngGaroCtl_SPEC {
    type DataType = u32;
}

#[doc = "TRNG GARO control"]
pub type TrngGaroCtl = crate::RegValueT<TrngGaroCtl_SPEC>;

impl TrngGaroCtl {
    #[doc = "Polynomial for programmable Galois ring oscillator. The polynomial is represented WITHOUT the high order bit (this bit is always assumed \'1\'). The polynomial should be aligned such that the more significant bits (bit 30 and down) contain the polynomial and the less significant bits (bit 0 and up) contain padding \'0\'s.\n\nNote: Default value per GESC#113."]
    #[inline(always)]
    pub fn polynomial(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7fffffff,
        1,
        0,
        u32,
        u32,
        TrngGaroCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7fffffff,
            1,
            0,
            u32,
            u32,
            TrngGaroCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrngGaroCtl {
    #[inline(always)]
    fn default() -> TrngGaroCtl {
        <crate::RegValueT<TrngGaroCtl_SPEC> as RegisterValue<_>>::new(569907472)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngFiroCtl_SPEC;
impl crate::sealed::RegSpec for TrngFiroCtl_SPEC {
    type DataType = u32;
}

#[doc = "TRNG FIRO control"]
pub type TrngFiroCtl = crate::RegValueT<TrngFiroCtl_SPEC>;

impl TrngFiroCtl {
    #[doc = "Polynomial for programmable Fibonacci ring oscillator. The polynomial is represented WITHOUT the high order bit (this bit is always assumed \'1\'). The polynomial should be aligned such that the more significant bits (bit 30 and down) contain the polynomial and the less significant bits (bit 0 and up) contain padding \'0\'s.\n\nNote: Default value per GESC#113."]
    #[inline(always)]
    pub fn polynomial(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7fffffff,
        1,
        0,
        u32,
        u32,
        TrngFiroCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7fffffff,
            1,
            0,
            u32,
            u32,
            TrngFiroCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrngFiroCtl {
    #[inline(always)]
    fn default() -> TrngFiroCtl {
        <crate::RegValueT<TrngFiroCtl_SPEC> as RegisterValue<_>>::new(1768882721)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonCtl_SPEC;
impl crate::sealed::RegSpec for TrngMonCtl_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor control"]
pub type TrngMonCtl = crate::RegValueT<TrngMonCtl_SPEC>;

impl TrngMonCtl {
    #[doc = "Selection of the bitstream:\n\'0\': DAS bitstream.\n\'1\': RED bitstream.\n\'2\': TR bitstream.\n\'3\': Undefined."]
    #[inline(always)]
    pub fn bitstream_sel(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, TrngMonCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,TrngMonCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Adaptive proportion (AP) test enable:\n\'0\': Disabled.\n\'1\': Enabled.\n\nOn a AP detection, HW sets this field to \'0\' and sets INTR_ERROR.TRNG_AP_DETECT to \'1."]
    #[inline(always)]
    pub fn ap(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, TrngMonCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,TrngMonCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Repetition count (RC) test enable:\n\'0\': Disabled.\n\'1\': Enabled.\n\nOn a RC detection, HW sets this field to \'0\' and sets INTR_ERROR.TRNG_RC_DETECT to \'1."]
    #[inline(always)]
    pub fn rc(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, TrngMonCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,TrngMonCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngMonCtl {
    #[inline(always)]
    fn default() -> TrngMonCtl {
        <crate::RegValueT<TrngMonCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonRcCtl_SPEC;
impl crate::sealed::RegSpec for TrngMonRcCtl_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor RC control"]
pub type TrngMonRcCtl = crate::RegValueT<TrngMonRcCtl_SPEC>;

impl TrngMonRcCtl {
    #[doc = "Cutoff count (legal range is \\[1, 255\\]):\n\'0\': Illegal.\n\'1\': 1 repetition.\n...\n\'255\': 255 repetitions."]
    #[inline(always)]
    pub fn cutoff_count8(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrngMonRcCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrngMonRcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngMonRcCtl {
    #[inline(always)]
    fn default() -> TrngMonRcCtl {
        <crate::RegValueT<TrngMonRcCtl_SPEC> as RegisterValue<_>>::new(255)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonRcStatus0_SPEC;
impl crate::sealed::RegSpec for TrngMonRcStatus0_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor RC status 0"]
pub type TrngMonRcStatus0 = crate::RegValueT<TrngMonRcStatus0_SPEC>;

impl TrngMonRcStatus0 {
    #[doc = "Current active bit value:\n\'0\': \'0\'.\n\'1\': \'1\'.\n\nThis field is only valid when TRNG_MON_RC_STATUS1.REP_COUNT is NOT equal to \'0\'."]
    #[inline(always)]
    pub fn bit(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrngMonRcStatus0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,TrngMonRcStatus0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngMonRcStatus0 {
    #[inline(always)]
    fn default() -> TrngMonRcStatus0 {
        <crate::RegValueT<TrngMonRcStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonRcStatus1_SPEC;
impl crate::sealed::RegSpec for TrngMonRcStatus1_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor RC status 1"]
pub type TrngMonRcStatus1 = crate::RegValueT<TrngMonRcStatus1_SPEC>;

impl TrngMonRcStatus1 {
    #[doc = "Number of repetitions of the current active bit counter:\n\'0\': 0 repetitions.\n...\n\'255\': 255 repetitions."]
    #[inline(always)]
    pub fn rep_count(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TrngMonRcStatus1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TrngMonRcStatus1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngMonRcStatus1 {
    #[inline(always)]
    fn default() -> TrngMonRcStatus1 {
        <crate::RegValueT<TrngMonRcStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonApCtl_SPEC;
impl crate::sealed::RegSpec for TrngMonApCtl_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor AP control"]
pub type TrngMonApCtl = crate::RegValueT<TrngMonApCtl_SPEC>;

impl TrngMonApCtl {
    #[doc = "Cutoff count (legal range is \\[1, 65535\\]).\n\'0\': Illegal.\n\'1\': 1 occurrence.\n...\n\'65535\': 65535 occurrences."]
    #[inline(always)]
    pub fn cutoff_count16(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TrngMonApCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TrngMonApCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Window size (minus 1) :\n\'0\': 1 bit.\n...\n\'65535\': 65536 bits."]
    #[inline(always)]
    pub fn window_size(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TrngMonApCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TrngMonApCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrngMonApCtl {
    #[inline(always)]
    fn default() -> TrngMonApCtl {
        <crate::RegValueT<TrngMonApCtl_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonApStatus0_SPEC;
impl crate::sealed::RegSpec for TrngMonApStatus0_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor AP status 0"]
pub type TrngMonApStatus0 = crate::RegValueT<TrngMonApStatus0_SPEC>;

impl TrngMonApStatus0 {
    #[doc = "Current active bit value:\n\'0\': \'0\'.\n\'1\': \'1\'.\n\nThis field is only valid when TRNG_MON_AP_STATUS1.OCC_COUNT is NOT equal to \'0\'."]
    #[inline(always)]
    pub fn bit(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TrngMonApStatus0_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,TrngMonApStatus0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TrngMonApStatus0 {
    #[inline(always)]
    fn default() -> TrngMonApStatus0 {
        <crate::RegValueT<TrngMonApStatus0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrngMonApStatus1_SPEC;
impl crate::sealed::RegSpec for TrngMonApStatus1_SPEC {
    type DataType = u32;
}

#[doc = "TRNG monitor AP status 1"]
pub type TrngMonApStatus1 = crate::RegValueT<TrngMonApStatus1_SPEC>;

impl TrngMonApStatus1 {
    #[doc = "Number of occurrences of the current active bit counter:\n\'0\': 0 occurrences\n...\n\'65535\': 65535 occurrences"]
    #[inline(always)]
    pub fn occ_count(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TrngMonApStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TrngMonApStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Counter to keep track of the current index in the window (counts from \'0\' to TRNG_MON_AP_CTL.WINDOW_SIZE to \'0\')."]
    #[inline(always)]
    pub fn window_index(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TrngMonApStatus1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TrngMonApStatus1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrngMonApStatus1 {
    #[inline(always)]
    fn default() -> TrngMonApStatus1 {
        <crate::RegValueT<TrngMonApStatus1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrTrng_SPEC;
impl crate::sealed::RegSpec for IntrTrng_SPEC {
    type DataType = u32;
}

#[doc = "TRNG interrupt"]
pub type IntrTrng = crate::RegValueT<IntrTrng_SPEC>;

impl IntrTrng {
    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the TRNG is initialized."]
    #[inline(always)]
    pub fn initialized(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTrng_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrTrng_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when 32 bits of TRNG data becomes available in TRNG_RESULT."]
    #[inline(always)]
    pub fn data_available(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTrng_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrTrng_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the TRNG monitor detects an \'adaptive proportion\' error."]
    #[inline(always)]
    pub fn ap_detect(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTrng_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrTrng_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This interrupt cause is activated (HW sets the field to \'1\') when the TRNG monitor detects an \'repetition count\' error."]
    #[inline(always)]
    pub fn rc_detect(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrTrng_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrTrng_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrTrng {
    #[inline(always)]
    fn default() -> IntrTrng {
        <crate::RegValueT<IntrTrng_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrTrngSet_SPEC;
impl crate::sealed::RegSpec for IntrTrngSet_SPEC {
    type DataType = u32;
}

#[doc = "TRNG Interrupt set"]
pub type IntrTrngSet = crate::RegValueT<IntrTrngSet_SPEC>;

impl IntrTrngSet {
    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn initialized(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTrngSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrTrngSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn data_available(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTrngSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrTrngSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn ap_detect(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTrngSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrTrngSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SW writes a \'1\' to this field to set the corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn rc_detect(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrTrngSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrTrngSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrTrngSet {
    #[inline(always)]
    fn default() -> IntrTrngSet {
        <crate::RegValueT<IntrTrngSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrTrngMask_SPEC;
impl crate::sealed::RegSpec for IntrTrngMask_SPEC {
    type DataType = u32;
}

#[doc = "TRNG Interrupt mask"]
pub type IntrTrngMask = crate::RegValueT<IntrTrngMask_SPEC>;

impl IntrTrngMask {
    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn initialized(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTrngMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrTrngMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn data_available(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTrngMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrTrngMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn ap_detect(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTrngMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrTrngMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding field in interrupt request register."]
    #[inline(always)]
    pub fn rc_detect(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrTrngMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrTrngMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrTrngMask {
    #[inline(always)]
    fn default() -> IntrTrngMask {
        <crate::RegValueT<IntrTrngMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrTrngMasked_SPEC;
impl crate::sealed::RegSpec for IntrTrngMasked_SPEC {
    type DataType = u32;
}

#[doc = "TRNG Interrupt masked"]
pub type IntrTrngMasked = crate::RegValueT<IntrTrngMasked_SPEC>;

impl IntrTrngMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn initialized(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTrngMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrTrngMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn data_available(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTrngMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrTrngMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ap_detect(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTrngMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrTrngMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn rc_detect(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrTrngMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrTrngMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrTrngMasked {
    #[inline(always)]
    fn default() -> IntrTrngMasked {
        <crate::RegValueT<IntrTrngMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}
