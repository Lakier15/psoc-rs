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
#[doc = r"IO port control/configuration"]
unsafe impl ::core::marker::Send for super::Gpio {}
unsafe impl ::core::marker::Sync for super::Gpio {}
impl super::Gpio {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Secure Interrupt port cause register 0"]
    #[inline(always)]
    pub const fn sec_intr_cause0(
        &self,
    ) -> &'static crate::common::Reg<self::SecIntrCause0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SecIntrCause0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28672usize),
            )
        }
    }

    #[doc = "Secure Interrupt port cause register 1"]
    #[inline(always)]
    pub const fn sec_intr_cause1(
        &self,
    ) -> &'static crate::common::Reg<self::SecIntrCause1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SecIntrCause1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28676usize),
            )
        }
    }

    #[doc = "Secure Interrupt port cause register 2"]
    #[inline(always)]
    pub const fn sec_intr_cause2(
        &self,
    ) -> &'static crate::common::Reg<self::SecIntrCause2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SecIntrCause2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28680usize),
            )
        }
    }

    #[doc = "Secure Interrupt port cause register 3"]
    #[inline(always)]
    pub const fn sec_intr_cause3(
        &self,
    ) -> &'static crate::common::Reg<self::SecIntrCause3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SecIntrCause3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28684usize),
            )
        }
    }

    #[doc = "Interrupt port cause register 0"]
    #[inline(always)]
    pub const fn intr_cause0(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause0_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause0_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32768usize),
            )
        }
    }

    #[doc = "Interrupt port cause register 1"]
    #[inline(always)]
    pub const fn intr_cause1(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32772usize),
            )
        }
    }

    #[doc = "Interrupt port cause register 2"]
    #[inline(always)]
    pub const fn intr_cause2(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32776usize),
            )
        }
    }

    #[doc = "Interrupt port cause register 3"]
    #[inline(always)]
    pub const fn intr_cause3(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32780usize),
            )
        }
    }

    #[doc = "Extern power supply detection register"]
    #[inline(always)]
    pub const fn vdd_active(
        &self,
    ) -> &'static crate::common::Reg<self::VddActive_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::VddActive_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32784usize),
            )
        }
    }

    #[doc = "Supply detection interrupt register"]
    #[inline(always)]
    pub const fn vdd_intr(
        &self,
    ) -> &'static crate::common::Reg<self::VddIntr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VddIntr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32788usize),
            )
        }
    }

    #[doc = "Supply detection interrupt mask register"]
    #[inline(always)]
    pub const fn vdd_intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::VddIntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VddIntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32792usize),
            )
        }
    }

    #[doc = "Supply detection interrupt masked register"]
    #[inline(always)]
    pub const fn vdd_intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::VddIntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::VddIntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(32796usize),
            )
        }
    }

    #[doc = "Supply detection interrupt set register"]
    #[inline(always)]
    pub const fn vdd_intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::VddIntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VddIntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32800usize),
            )
        }
    }

    #[doc = "Supply mode select for 3.3V domains"]
    #[inline(always)]
    pub const fn vdd_mode_sel(
        &self,
    ) -> &'static crate::common::Reg<self::VddModeSel_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::VddModeSel_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32804usize),
            )
        }
    }

    #[doc = "GPIO port registers"]
    #[inline(always)]
    pub fn prt(self) -> &'static crate::common::ClusterRegisterArray<crate::gpio::_Prt, 22, 0x80> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }
}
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
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, VddActive_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,VddActive_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
    #[inline(always)]
    pub fn vdda_active(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, VddActive_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,VddActive_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This bit indicates presence of the VDDD supply.  This bit will always read-back 1.  The VDDD supply has robust brown-out protection monitoring and it is not possible to read back this register without a valid supply. (This bit is used in certain test-modes to observe the brown-out detector status.)"]
    #[inline(always)]
    pub fn vddd_active(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, VddActive_SPEC, crate::common::R> {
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
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, VddIntr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,VddIntr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
    #[inline(always)]
    pub fn vdda_active(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, VddIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "The VDDD supply is always present during operation so a supply transition can not occur. This bit will always read back \'1\'."]
    #[inline(always)]
    pub fn vddd_active(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, VddIntr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, VddIntrMask_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,VddIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
    #[inline(always)]
    pub fn vdda_active(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,VddIntrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the digital supply VDDD."]
    #[inline(always)]
    pub fn vddd_active(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntrMask_SPEC, crate::common::RW> {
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
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, VddIntrMasked_SPEC, crate::common::R>
    {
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
    ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,VddIntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the digital supply VDDD."]
    #[inline(always)]
    pub fn vddd_active(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntrMasked_SPEC, crate::common::R> {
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
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, VddIntrSet_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,VddIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the analog supply VDDA."]
    #[inline(always)]
    pub fn vdda_active(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, VddIntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,VddIntrSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Same as VDDIO_ACTIVE for the digital supply VDDD."]
    #[inline(always)]
    pub fn vddd_active(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, VddIntrSet_SPEC, crate::common::RW> {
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
pub struct VddModeSel_SPEC;
impl crate::sealed::RegSpec for VddModeSel_SPEC {
    type DataType = u32;
}

#[doc = "Supply mode select for 3.3V domains"]
pub type VddModeSel = crate::RegValueT<VddModeSel_SPEC>;

impl VddModeSel {
    #[doc = "Applicable if domain is 3.3V only, no impact to 1.8V domains\nThis bit will be used to turn-off PGND bias circuit to save power.\n1 - Corresponding 3.3V IO domain is in 3.3V mode\n0 - Corresponding 3.3V IO domain is in 1.8V mode"]
    #[inline(always)]
    pub fn mode_sel(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, VddModeSel_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,VddModeSel_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for VddModeSel {
    #[inline(always)]
    fn default() -> VddModeSel {
        <crate::RegValueT<VddModeSel_SPEC> as RegisterValue<_>>::new(65535)
    }
}

#[doc = "GPIO port registers"]
#[non_exhaustive]
pub struct _Prt;

#[doc = "GPIO port registers"]
pub type Prt = &'static _Prt;

unsafe impl ::core::marker::Sync for _Prt {}
impl _Prt {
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
    pub const fn out(&self) -> &'static crate::common::Reg<prt::Out_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::Out_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Port output data clear register"]
    #[inline(always)]
    pub const fn out_clr(
        &self,
    ) -> &'static crate::common::Reg<prt::OutClr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::OutClr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Port output data set register"]
    #[inline(always)]
    pub const fn out_set(
        &self,
    ) -> &'static crate::common::Reg<prt::OutSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::OutSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Port output data invert register"]
    #[inline(always)]
    pub const fn out_inv(
        &self,
    ) -> &'static crate::common::Reg<prt::OutInv_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::OutInv_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "Port input state register"]
    #[inline(always)]
    pub const fn r#in(&self) -> &'static crate::common::Reg<prt::In_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<prt::In_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Port interrupt status register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<prt::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Port interrupt mask register"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<prt::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Port interrupt masked status register"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<prt::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<prt::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Port interrupt set register"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<prt::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Port interrupt configuration register"]
    #[inline(always)]
    pub const fn intr_cfg(
        &self,
    ) -> &'static crate::common::Reg<prt::IntrCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::IntrCfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Port configuration register"]
    #[inline(always)]
    pub const fn cfg(&self) -> &'static crate::common::Reg<prt::Cfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::Cfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "Port input buffer configuration register"]
    #[inline(always)]
    pub const fn cfg_in(&self) -> &'static crate::common::Reg<prt::CfgIn_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgIn_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "Port output buffer configuration register"]
    #[inline(always)]
    pub const fn cfg_out(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgOut_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgOut_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "Port SIO configuration register"]
    #[inline(always)]
    pub const fn cfg_sio(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgSio_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgSio_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Port input buffer AUTOLVL configuration register for S40E GPIO"]
    #[inline(always)]
    pub const fn cfg_in_autolvl(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgInAutolvl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgInAutolvl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Port output buffer configuration register 2"]
    #[inline(always)]
    pub const fn cfg_out2(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgOut2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgOut2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "Port output buffer slew extension configuration register"]
    #[inline(always)]
    pub const fn cfg_slew_ext(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgSlewExt_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgSlewExt_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "Port output buffer drive sel extension configuration register"]
    #[inline(always)]
    pub const fn cfg_drive_ext0(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgDriveExt0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgDriveExt0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "Port output buffer drive sel extension configuration register"]
    #[inline(always)]
    pub const fn cfg_drive_ext1(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgDriveExt1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgDriveExt1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "Port output buffer configuration register 3"]
    #[inline(always)]
    pub const fn cfg_out3(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgOut3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgOut3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "Port resistor configuration register 3"]
    #[inline(always)]
    pub const fn cfg_res(
        &self,
    ) -> &'static crate::common::Reg<prt::CfgRes_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::CfgRes_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(116usize),
            )
        }
    }

    #[doc = "Port MSCv3 AMUX enable"]
    #[inline(always)]
    pub const fn msc_ana(
        &self,
    ) -> &'static crate::common::Reg<prt::MscAna_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<prt::MscAna_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(120usize),
            )
        }
    }
}

unsafe impl AsPtr for _Prt {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod prt {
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 1"]
        #[inline(always)]
        pub fn out1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 2"]
        #[inline(always)]
        pub fn out2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 3"]
        #[inline(always)]
        pub fn out3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 4"]
        #[inline(always)]
        pub fn out4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 5"]
        #[inline(always)]
        pub fn out5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 6"]
        #[inline(always)]
        pub fn out6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO output data for pin 7"]
        #[inline(always)]
        pub fn out7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Out_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7, 1, 0, Out_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 1"]
        #[inline(always)]
        pub fn out1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 2"]
        #[inline(always)]
        pub fn out2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 3"]
        #[inline(always)]
        pub fn out3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 4"]
        #[inline(always)]
        pub fn out4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 5"]
        #[inline(always)]
        pub fn out5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 6"]
        #[inline(always)]
        pub fn out6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, OutClr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,OutClr_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO clear output for pin 7"]
        #[inline(always)]
        pub fn out7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, OutClr_SPEC, crate::common::RW> {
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 1"]
        #[inline(always)]
        pub fn out1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 2"]
        #[inline(always)]
        pub fn out2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 3"]
        #[inline(always)]
        pub fn out3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 4"]
        #[inline(always)]
        pub fn out4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 5"]
        #[inline(always)]
        pub fn out5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 6"]
        #[inline(always)]
        pub fn out6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, OutSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,OutSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO set output for pin 7"]
        #[inline(always)]
        pub fn out7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, OutSet_SPEC, crate::common::RW> {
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 1"]
        #[inline(always)]
        pub fn out1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 2"]
        #[inline(always)]
        pub fn out2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 3"]
        #[inline(always)]
        pub fn out3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 4"]
        #[inline(always)]
        pub fn out4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 5"]
        #[inline(always)]
        pub fn out5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 6"]
        #[inline(always)]
        pub fn out6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, OutInv_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,OutInv_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO invert output for pin 7"]
        #[inline(always)]
        pub fn out7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, OutInv_SPEC, crate::common::RW> {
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
        pub fn in0(self) -> crate::common::RegisterFieldBool<0, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 1"]
        #[inline(always)]
        pub fn in1(self) -> crate::common::RegisterFieldBool<1, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 2"]
        #[inline(always)]
        pub fn in2(self) -> crate::common::RegisterFieldBool<2, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 3"]
        #[inline(always)]
        pub fn in3(self) -> crate::common::RegisterFieldBool<3, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 4"]
        #[inline(always)]
        pub fn in4(self) -> crate::common::RegisterFieldBool<4, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 5"]
        #[inline(always)]
        pub fn in5(self) -> crate::common::RegisterFieldBool<5, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 6"]
        #[inline(always)]
        pub fn in6(self) -> crate::common::RegisterFieldBool<6, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 7"]
        #[inline(always)]
        pub fn in7(self) -> crate::common::RegisterFieldBool<7, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<7, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Reads of this register return the logical state of the filtered pin as selected in the INTR_CFG.FLT_SEL register."]
        #[inline(always)]
        pub fn flt_in(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, In_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8, 1, 0, In_SPEC, crate::common::R>::from_register(
                self, 0,
            )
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 1"]
        #[inline(always)]
        pub fn edge1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 2"]
        #[inline(always)]
        pub fn edge2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 3"]
        #[inline(always)]
        pub fn edge3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 4"]
        #[inline(always)]
        pub fn edge4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 5"]
        #[inline(always)]
        pub fn edge5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 6"]
        #[inline(always)]
        pub fn edge6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detect for IO pin 7"]
        #[inline(always)]
        pub fn edge7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Edge detected on filtered pin selected by INTR_CFG.FLT_SEL"]
        #[inline(always)]
        pub fn flt_edge(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 0"]
        #[inline(always)]
        pub fn in_in0(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<16, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 1"]
        #[inline(always)]
        pub fn in_in1(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<17, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 2"]
        #[inline(always)]
        pub fn in_in2(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<18, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 3"]
        #[inline(always)]
        pub fn in_in3(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<19, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 4"]
        #[inline(always)]
        pub fn in_in4(
            self,
        ) -> crate::common::RegisterFieldBool<20, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<20, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 5"]
        #[inline(always)]
        pub fn in_in5(
            self,
        ) -> crate::common::RegisterFieldBool<21, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<21, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 6"]
        #[inline(always)]
        pub fn in_in6(
            self,
        ) -> crate::common::RegisterFieldBool<22, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<22, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "IO pin state for pin 7"]
        #[inline(always)]
        pub fn in_in7(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<23, 1, 0, Intr_SPEC, crate::common::R>::from_register(
                self, 0,
            )
        }

        #[doc = "Filtered pin state for pin selected by INTR_CFG.FLT_SEL"]
        #[inline(always)]
        pub fn flt_in_in(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, Intr_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24, 1, 0, Intr_SPEC, crate::common::R>::from_register(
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 1"]
        #[inline(always)]
        pub fn edge1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 2"]
        #[inline(always)]
        pub fn edge2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 3"]
        #[inline(always)]
        pub fn edge3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 4"]
        #[inline(always)]
        pub fn edge4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 5"]
        #[inline(always)]
        pub fn edge5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 6"]
        #[inline(always)]
        pub fn edge6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on IO pin 7"]
        #[inline(always)]
        pub fn edge7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Masks edge interrupt on filtered pin selected by INTR_CFG.FLT_SEL"]
        #[inline(always)]
        pub fn flt_edge(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMask_SPEC, crate::common::RW> {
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 1"]
        #[inline(always)]
        pub fn edge1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 2"]
        #[inline(always)]
        pub fn edge2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 3"]
        #[inline(always)]
        pub fn edge3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 4"]
        #[inline(always)]
        pub fn edge4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 5"]
        #[inline(always)]
        pub fn edge5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 6"]
        #[inline(always)]
        pub fn edge6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on IO pin 7"]
        #[inline(always)]
        pub fn edge7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<7,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Edge detected and masked on filtered pin selected by INTR_CFG.FLT_SEL"]
        #[inline(always)]
        pub fn flt_edge(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMasked_SPEC, crate::common::R> {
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 1"]
        #[inline(always)]
        pub fn edge1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 2"]
        #[inline(always)]
        pub fn edge2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 3"]
        #[inline(always)]
        pub fn edge3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 4"]
        #[inline(always)]
        pub fn edge4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 5"]
        #[inline(always)]
        pub fn edge5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 6"]
        #[inline(always)]
        pub fn edge6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for IO pin 7"]
        #[inline(always)]
        pub fn edge7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets edge detect interrupt for filtered pin selected by INTR_CFG.FLT_SEL"]
        #[inline(always)]
        pub fn flt_edge(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSet_SPEC, crate::common::RW> {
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
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets which edge will trigger an IRQ for IO pin 2"]
        #[inline(always)]
        pub fn edge2_sel(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets which edge will trigger an IRQ for IO pin 3"]
        #[inline(always)]
        pub fn edge3_sel(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets which edge will trigger an IRQ for IO pin 4"]
        #[inline(always)]
        pub fn edge4_sel(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets which edge will trigger an IRQ for IO pin 5"]
        #[inline(always)]
        pub fn edge5_sel(
            self,
        ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<10,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets which edge will trigger an IRQ for IO pin 6"]
        #[inline(always)]
        pub fn edge6_sel(
            self,
        ) -> crate::common::RegisterField<12, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets which edge will trigger an IRQ for IO pin 7"]
        #[inline(always)]
        pub fn edge7_sel(
            self,
        ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<14,0x3,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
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
        ) -> crate::common::RegisterField<18, 0x7, 1, 0, u8, u8, IntrCfg_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x7,1,0,u8,u8,IntrCfg_SPEC,crate::common::RW>::from_register(self,0)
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
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin 1"]
        #[inline(always)]
        pub fn drive_mode1(
            self,
        ) -> crate::common::RegisterField<
            4,
            0x7,
            1,
            0,
            cfg::DriveMode1,
            cfg::DriveMode1,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                4,
                0x7,
                1,
                0,
                cfg::DriveMode1,
                cfg::DriveMode1,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 1"]
        #[inline(always)]
        pub fn in_en1(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin 2"]
        #[inline(always)]
        pub fn drive_mode2(
            self,
        ) -> crate::common::RegisterField<
            8,
            0x7,
            1,
            0,
            cfg::DriveMode2,
            cfg::DriveMode2,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                8,
                0x7,
                1,
                0,
                cfg::DriveMode2,
                cfg::DriveMode2,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 2"]
        #[inline(always)]
        pub fn in_en2(
            self,
        ) -> crate::common::RegisterFieldBool<11, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<11, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin 3"]
        #[inline(always)]
        pub fn drive_mode3(
            self,
        ) -> crate::common::RegisterField<
            12,
            0x7,
            1,
            0,
            cfg::DriveMode3,
            cfg::DriveMode3,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                12,
                0x7,
                1,
                0,
                cfg::DriveMode3,
                cfg::DriveMode3,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 3"]
        #[inline(always)]
        pub fn in_en3(
            self,
        ) -> crate::common::RegisterFieldBool<15, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<15, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin4"]
        #[inline(always)]
        pub fn drive_mode4(
            self,
        ) -> crate::common::RegisterField<
            16,
            0x7,
            1,
            0,
            cfg::DriveMode4,
            cfg::DriveMode4,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                16,
                0x7,
                1,
                0,
                cfg::DriveMode4,
                cfg::DriveMode4,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 4"]
        #[inline(always)]
        pub fn in_en4(
            self,
        ) -> crate::common::RegisterFieldBool<19, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<19, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin 5"]
        #[inline(always)]
        pub fn drive_mode5(
            self,
        ) -> crate::common::RegisterField<
            20,
            0x7,
            1,
            0,
            cfg::DriveMode5,
            cfg::DriveMode5,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                20,
                0x7,
                1,
                0,
                cfg::DriveMode5,
                cfg::DriveMode5,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 5"]
        #[inline(always)]
        pub fn in_en5(
            self,
        ) -> crate::common::RegisterFieldBool<23, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<23, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin 6"]
        #[inline(always)]
        pub fn drive_mode6(
            self,
        ) -> crate::common::RegisterField<
            24,
            0x7,
            1,
            0,
            cfg::DriveMode6,
            cfg::DriveMode6,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                24,
                0x7,
                1,
                0,
                cfg::DriveMode6,
                cfg::DriveMode6,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 6"]
        #[inline(always)]
        pub fn in_en6(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<27, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "The GPIO drive mode for IO pin 7"]
        #[inline(always)]
        pub fn drive_mode7(
            self,
        ) -> crate::common::RegisterField<
            28,
            0x7,
            1,
            0,
            cfg::DriveMode7,
            cfg::DriveMode7,
            Cfg_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                28,
                0x7,
                1,
                0,
                cfg::DriveMode7,
                cfg::DriveMode7,
                Cfg_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Enables the input buffer for IO pin 7"]
        #[inline(always)]
        pub fn in_en7(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Cfg_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<31, 1, 0, Cfg_SPEC, crate::common::RW>::from_register(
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
    pub mod cfg {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode0_SPEC;
        pub type DriveMode0 = crate::EnumBitfieldStruct<u8, DriveMode0_SPEC>;
        impl DriveMode0 {
            #[doc = "Enables  CFG_OUT3.bit\\[3:0\\] to control Port Pin 0 drive mode configuration."]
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
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode1_SPEC;
        pub type DriveMode1 = crate::EnumBitfieldStruct<u8, DriveMode1_SPEC>;
        impl DriveMode1 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
            pub const PULLUP_DOWN: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode2_SPEC;
        pub type DriveMode2 = crate::EnumBitfieldStruct<u8, DriveMode2_SPEC>;
        impl DriveMode2 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
            pub const PULLUP_DOWN: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode3_SPEC;
        pub type DriveMode3 = crate::EnumBitfieldStruct<u8, DriveMode3_SPEC>;
        impl DriveMode3 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
            pub const PULLUP_DOWN: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode4_SPEC;
        pub type DriveMode4 = crate::EnumBitfieldStruct<u8, DriveMode4_SPEC>;
        impl DriveMode4 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
            pub const PULLUP_DOWN: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode5_SPEC;
        pub type DriveMode5 = crate::EnumBitfieldStruct<u8, DriveMode5_SPEC>;
        impl DriveMode5 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
            pub const PULLUP_DOWN: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode6_SPEC;
        pub type DriveMode6 = crate::EnumBitfieldStruct<u8, DriveMode6_SPEC>;
        impl DriveMode6 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
            pub const PULLUP_DOWN: Self = Self::new(7);
        }
        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveMode7_SPEC;
        pub type DriveMode7 = crate::EnumBitfieldStruct<u8, DriveMode7_SPEC>;
        impl DriveMode7 {
            #[doc = "N/A"]
            pub const CFG_3_EN: Self = Self::new(0);

            #[doc = "N/A"]
            pub const RSVD: Self = Self::new(1);

            #[doc = "N/A"]
            pub const PULLUP: Self = Self::new(2);

            #[doc = "N/A"]
            pub const PULLDOWN: Self = Self::new(3);

            #[doc = "N/A"]
            pub const OD_DRIVESLOW: Self = Self::new(4);

            #[doc = "N/A"]
            pub const OD_DRIVESHIGH: Self = Self::new(5);

            #[doc = "N/A"]
            pub const STRONG: Self = Self::new(6);

            #[doc = "N/A"]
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
        ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgIn_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Configures the pin 2 input buffer mode (trip points and hysteresis)"]
        #[inline(always)]
        pub fn vtrip_sel2_0(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgIn_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Configures the pin 3 input buffer mode (trip points and hysteresis)"]
        #[inline(always)]
        pub fn vtrip_sel3_0(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, CfgIn_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Configures the pin 4 input buffer mode (trip points and hysteresis)"]
        #[inline(always)]
        pub fn vtrip_sel4_0(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, CfgIn_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Configures the pin 5 input buffer mode (trip points and hysteresis)"]
        #[inline(always)]
        pub fn vtrip_sel5_0(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, CfgIn_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Configures the pin 6 input buffer mode (trip points and hysteresis)"]
        #[inline(always)]
        pub fn vtrip_sel6_0(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, CfgIn_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,CfgIn_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Configures the pin 7 input buffer mode (trip points and hysteresis)"]
        #[inline(always)]
        pub fn vtrip_sel7_0(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, CfgIn_SPEC, crate::common::RW> {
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
        #[doc = "Slow represents speed of operation. \nSlow = 0. Normal operation with 10 to 50 MHz.\nCFG_SLEW_EXT register is used for slew settings when slow = 0.\n\nSlow =1. I2C fast mode operation"]
        #[inline(always)]
        pub fn slow0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 1"]
        #[inline(always)]
        pub fn slow1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 2"]
        #[inline(always)]
        pub fn slow2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 3"]
        #[inline(always)]
        pub fn slow3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 4"]
        #[inline(always)]
        pub fn slow4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 5"]
        #[inline(always)]
        pub fn slow5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 6"]
        #[inline(always)]
        pub fn slow6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Enables slow slew rate for IO pin 7"]
        #[inline(always)]
        pub fn slow7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, CfgOut_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 0 (Not using these register for PSoC Edge devices. CFG_DRIVE_EXT0 & CFG_DRIVE_EXT1 are used for drive strength settings)"]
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
        ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 2"]
        #[inline(always)]
        pub fn drive_sel2(
            self,
        ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 3"]
        #[inline(always)]
        pub fn drive_sel3(
            self,
        ) -> crate::common::RegisterField<22, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<22,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 4"]
        #[inline(always)]
        pub fn drive_sel4(
            self,
        ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 5"]
        #[inline(always)]
        pub fn drive_sel5(
            self,
        ) -> crate::common::RegisterField<26, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<26,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 6"]
        #[inline(always)]
        pub fn drive_sel6(
            self,
        ) -> crate::common::RegisterField<28, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 7"]
        #[inline(always)]
        pub fn drive_sel7(
            self,
        ) -> crate::common::RegisterField<30, 0x3, 1, 0, u8, u8, CfgOut_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<30,0x3,1,0,u8,u8,CfgOut_SPEC,crate::common::RW>::from_register(self,0)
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
        ) -> crate::common::RegisterFieldBool<0, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibuf_sel01(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vtrip_sel01(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_sel01(
            self,
        ) -> crate::common::RegisterField<3, 0x3, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x3,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Selects trip-point of input buffer. In single ended input buffer mode (IBUF01_SEL = \'0\'):\n0: input buffer functions as a CMOS input buffer.\n1: input buffer functions as a LVTTL input buffer.\nIn differential input buffer mode (IBUF01_SEL = \'1\'):                                                                  VTRIP_SEL=0:                                                                                                                                a) VREF_SEL=00, VOH_SEL=X -> Trip point=50 percent of vddio\nb) VREF_SEL=01, VOH_SEL=000 -> Trip point=Vohref (buffered)\nc) VREF_SEL=01, VOH_SEL=\\[1-7\\] -> Input buffer functions as CMOS input buffer.                                                                                                                                             \nd) VREF_SEL=10/11, VOH_SEL=000 -> Trip point=Amuxbus_a/b (buffered)\ne) VREF_SEL=10/11, VOH_SEL=\\[1-7\\]  ->  Input buffer functions as CMOS input buffer.                                                                                                                                             VTRIP_SEL=1:                                                                                                                                a) VREF_SEL=00, VOH_SEL=X -> Trip point=40 percent of vddio\nb) VREF_SEL=01, VOH_SEL=000 -> Trip point=0.5*Vohref\nc) VREF_SEL=01, VOH_SEL=\\[1-7\\] -> Input buffer functions as LVTTL input buffer.                                                                                                                                            d) VREF_SEL=10/11, VOH_SEL=000 -> Trip point=0.5*Amuxbus_a/b (buffered)\ne) VREF_SEL=10/11, VOH_SEL=\\[1-7\\]  -> Input buffer functions as LVTTL input buffer."]
        #[inline(always)]
        pub fn voh_sel01(
            self,
        ) -> crate::common::RegisterField<5, 0x7, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<5,0x7,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vreg_en23(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<8,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibuf_sel23(
            self,
        ) -> crate::common::RegisterFieldBool<9, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<9,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vtrip_sel23(
            self,
        ) -> crate::common::RegisterFieldBool<10, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<10,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_sel23(
            self,
        ) -> crate::common::RegisterField<11, 0x3, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<11,0x3,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn voh_sel23(
            self,
        ) -> crate::common::RegisterField<13, 0x7, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<13,0x7,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vreg_en45(
            self,
        ) -> crate::common::RegisterFieldBool<16, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<16,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibuf_sel45(
            self,
        ) -> crate::common::RegisterFieldBool<17, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<17,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vtrip_sel45(
            self,
        ) -> crate::common::RegisterFieldBool<18, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<18,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_sel45(
            self,
        ) -> crate::common::RegisterField<19, 0x3, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<19,0x3,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn voh_sel45(
            self,
        ) -> crate::common::RegisterField<21, 0x7, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<21,0x7,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vreg_en67(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<24,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ibuf_sel67(
            self,
        ) -> crate::common::RegisterFieldBool<25, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<25,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vtrip_sel67(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, CfgSio_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<26,1,0,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn vref_sel67(
            self,
        ) -> crate::common::RegisterField<27, 0x3, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<27,0x3,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn voh_sel67(
            self,
        ) -> crate::common::RegisterField<29, 0x7, 1, 0, u8, u8, CfgSio_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<29,0x7,1,0,u8,u8,CfgSio_SPEC,crate::common::RW>::from_register(self,0)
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
        ) -> crate::common::RegisterField<3, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<3,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive Select Trim for IO pin 2"]
        #[inline(always)]
        pub fn ds_trim2(
            self,
        ) -> crate::common::RegisterField<6, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<6,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive Select Trim for IO pin 3"]
        #[inline(always)]
        pub fn ds_trim3(
            self,
        ) -> crate::common::RegisterField<9, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<9,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive Select Trim for IO pin 4"]
        #[inline(always)]
        pub fn ds_trim4(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive Select Trim for IO pin 5"]
        #[inline(always)]
        pub fn ds_trim5(
            self,
        ) -> crate::common::RegisterField<15, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<15,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive Select Trim for IO pin 6"]
        #[inline(always)]
        pub fn ds_trim6(
            self,
        ) -> crate::common::RegisterField<18, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<18,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive Select Trim for IO pin 7"]
        #[inline(always)]
        pub fn ds_trim7(
            self,
        ) -> crate::common::RegisterField<21, 0x7, 1, 0, u8, u8, CfgOut2_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<21,0x7,1,0,u8,u8,CfgOut2_SPEC,crate::common::RW>::from_register(self,0)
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
        #[doc = "Enables slow slew rate for IO pin 0\n\'0\': Fast slew rate\n\'1\': Slow slew rate  \nCFG_SLEW_EXT register is used for slew settings when CFG.SLOWx = 0."]
        #[inline(always)]
        pub fn slew0(
            self,
        ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 1"]
        #[inline(always)]
        pub fn slew1(
            self,
        ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 2"]
        #[inline(always)]
        pub fn slew2(
            self,
        ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 3"]
        #[inline(always)]
        pub fn slew3(
            self,
        ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 4"]
        #[inline(always)]
        pub fn slew4(
            self,
        ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 5"]
        #[inline(always)]
        pub fn slew5(
            self,
        ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 6"]
        #[inline(always)]
        pub fn slew6(
            self,
        ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Slew rate for IO pin 7"]
        #[inline(always)]
        pub fn slew7(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, CfgSlewExt_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,CfgSlewExt_SPEC,crate::common::RW>::from_register(self,0)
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
        #[doc = "N/A"]
        #[inline(always)]
        pub fn drive_sel_ext0(
            self,
        ) -> crate::common::RegisterField<
            0,
            0x1f,
            1,
            0,
            cfg_drive_ext0::DriveSelExt0,
            cfg_drive_ext0::DriveSelExt0,
            CfgDriveExt0_SPEC,
            crate::common::RW,
        > {
            crate::common::RegisterField::<
                0,
                0x1f,
                1,
                0,
                cfg_drive_ext0::DriveSelExt0,
                cfg_drive_ext0::DriveSelExt0,
                CfgDriveExt0_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }

        #[doc = "Sets the GPIO drive strength for IO pin 1"]
        #[inline(always)]
        pub fn drive_sel_ext1(
            self,
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, CfgDriveExt0_SPEC, crate::common::RW>
        {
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
    pub mod cfg_drive_ext0 {

        #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
        pub struct DriveSelExt0_SPEC;
        pub type DriveSelExt0 = crate::EnumBitfieldStruct<u8, DriveSelExt0_SPEC>;
        impl DriveSelExt0 {
            #[doc = "low drive strength (Ex: 1mA)"]
            pub const DRIVE_SEL_ZERO: Self = Self::new(0);

            #[doc = "drive strength (Ex: 2mA)"]
            pub const DRIVE_SEL_ONE: Self = Self::new(1);

            #[doc = "drive strength (Ex: 3mA)"]
            pub const DRIVE_SEL_TWO: Self = Self::new(2);

            #[doc = "drive strength (Ex: 4mA)"]
            pub const DRIVE_SEL_THREE: Self = Self::new(3);

            #[doc = "drive strength (Ex: 5mA)"]
            pub const DRIVE_SEL_FOUR: Self = Self::new(4);

            #[doc = "drive strength (Ex: 6mA)"]
            pub const DRIVE_SEL_FIVE: Self = Self::new(5);

            #[doc = "drive strength (Ex: 7mA)"]
            pub const DRIVE_SEL_SIX: Self = Self::new(6);

            #[doc = "High Drive strength (Ex: 8mA)"]
            pub const DRIVE_SEL_SEVEN: Self = Self::new(7);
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
        ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, CfgDriveExt1_SPEC, crate::common::RW>
        {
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
        ) -> crate::common::RegisterField<8, 0x1f, 1, 0, u8, u8, CfgDriveExt1_SPEC, crate::common::RW>
        {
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
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive mode for pin 2."]
        #[inline(always)]
        pub fn drivemode_ext2(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive mode for pin 3."]
        #[inline(always)]
        pub fn drivemode_ext3(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive mode for pin 4."]
        #[inline(always)]
        pub fn drivemode_ext4(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive mode for pin 5."]
        #[inline(always)]
        pub fn drivemode_ext5(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive mode for pin 6."]
        #[inline(always)]
        pub fn drivemode_ext6(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets the Drive mode for pin 7."]
        #[inline(always)]
        pub fn drivemode_ext7(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, CfgOut3_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,CfgOut3_SPEC,crate::common::RW>::from_register(self,0)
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
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets resistor value in IO cell for pin 1."]
        #[inline(always)]
        pub fn resistor_cfg2(
            self,
        ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets resistor value in IO cell for pin 1."]
        #[inline(always)]
        pub fn resistor_cfg3(
            self,
        ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<12,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets resistor value in IO cell for pin 1."]
        #[inline(always)]
        pub fn resistor_cfg4(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets resistor value in IO cell for pin 1."]
        #[inline(always)]
        pub fn resistor_cfg5(
            self,
        ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<20,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets resistor value in IO cell for pin 1."]
        #[inline(always)]
        pub fn resistor_cfg6(
            self,
        ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<24,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Sets resistor value in IO cell for pin 1."]
        #[inline(always)]
        pub fn resistor_cfg7(
            self,
        ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, CfgRes_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<28,0xf,1,0,u8,u8,CfgRes_SPEC,crate::common::RW>::from_register(self,0)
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

            #[doc = "Pull-up 940 Ohms"]
            pub const I_3_C_PU_940: Self = Self::new(6);

            #[doc = "Pull-up 980 Ohms"]
            pub const I_3_C_PU_980: Self = Self::new(5);

            #[doc = "Pull-up 1150 Ohms"]
            pub const I_3_C_PU_1150: Self = Self::new(3);

            #[doc = "Pull-up 1650 Ohms"]
            pub const I_3_C_PU_1650: Self = Self::new(4);

            #[doc = "Pull-up 2190 Ohms"]
            pub const I_3_C_PU_2190: Self = Self::new(2);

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
        #[doc = "IO pad 0 MSC_ANA_EN (Not using currently for PSOC edge devices, Future use)"]
        #[inline(always)]
        pub fn data0(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 1  MSC_ANA_EN."]
        #[inline(always)]
        pub fn data1(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 2  MSC_ANA_EN"]
        #[inline(always)]
        pub fn data2(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 3  MSC_ANA_EN"]
        #[inline(always)]
        pub fn data3(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 4  MSC_ANA_EN"]
        #[inline(always)]
        pub fn data4(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 5  MSC_ANA_EN"]
        #[inline(always)]
        pub fn data5(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 6  MSC_ANA_EN."]
        #[inline(always)]
        pub fn data6(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, MscAna_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,MscAna_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "IO pad 7  MSC_ANA_EN"]
        #[inline(always)]
        pub fn data7(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, MscAna_SPEC, crate::common::RW> {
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
