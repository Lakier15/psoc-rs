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
#[doc = r"Master control registers"]
unsafe impl ::core::marker::Send for super::MsCtl {}
unsafe impl ::core::marker::Sync for super::MsCtl {}
impl super::MsCtl {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "SYS_MS0  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn sys_ms0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::SysMs0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SysMs0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "SYS_MS1  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn sys_ms1_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::SysMs1MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SysMs1MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8196usize),
            )
        }
    }

    #[doc = "AXI DMAC0 MSC and ACG configuration"]
    #[inline(always)]
    pub const fn axidmac0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Axidmac0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Axidmac0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8208usize),
            )
        }
    }

    #[doc = "AXI DMAC1 MSC and ACG configuration"]
    #[inline(always)]
    pub const fn axidmac1_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Axidmac1MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Axidmac1MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8212usize),
            )
        }
    }

    #[doc = "AXI_MS0  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn axi_ms0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::AxiMs0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AxiMs0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8240usize),
            )
        }
    }

    #[doc = "AXI_MS1  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn axi_ms1_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::AxiMs1MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AxiMs1MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8244usize),
            )
        }
    }

    #[doc = "AXI_MS2  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn axi_ms2_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::AxiMs2MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AxiMs2MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8248usize),
            )
        }
    }

    #[doc = "AXI_MS3  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn axi_ms3_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::AxiMs3MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AxiMs3MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8252usize),
            )
        }
    }

    #[doc = "EXP_MS0  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn exp_ms0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExpMs0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExpMs0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8256usize),
            )
        }
    }

    #[doc = "EXP_MS1  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn exp_ms1_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExpMs1MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExpMs1MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8260usize),
            )
        }
    }

    #[doc = "EXP_MS2  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn exp_ms2_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExpMs2MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExpMs2MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8264usize),
            )
        }
    }

    #[doc = "EXP_MS3  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn exp_ms3_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExpMs3MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExpMs3MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8268usize),
            )
        }
    }

    #[doc = "Master protection context control"]
    #[inline(always)]
    pub fn ms(self) -> &'static crate::common::ClusterRegisterArray<crate::ms_ctl::_Ms, 29, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }

    #[doc = "Master protection context value"]
    #[inline(always)]
    pub fn ms_pc(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::ms_ctl::_MsPc, 29, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1000usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SysMs0MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for SysMs0MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "SYS_MS0  master security Controller & ACG configuration"]
pub type SysMs0MscAcgCtl = crate::RegValueT<SysMs0MscAcgCtl_SPEC>;

impl SysMs0MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SysMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SysMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SysMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SysMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SysMs0MscAcgCtl {
    #[inline(always)]
    fn default() -> SysMs0MscAcgCtl {
        <crate::RegValueT<SysMs0MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SysMs1MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for SysMs1MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "SYS_MS1  master security Controller & ACG configuration"]
pub type SysMs1MscAcgCtl = crate::RegValueT<SysMs1MscAcgCtl_SPEC>;

impl SysMs1MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SysMs1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,SysMs1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SysMs1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,SysMs1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SysMs1MscAcgCtl {
    #[inline(always)]
    fn default() -> SysMs1MscAcgCtl {
        <crate::RegValueT<SysMs1MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Axidmac0MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for Axidmac0MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "AXI DMAC0 MSC and ACG configuration"]
pub type Axidmac0MscAcgCtl = crate::RegValueT<Axidmac0MscAcgCtl_SPEC>;

impl Axidmac0MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Axidmac0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Axidmac0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Axidmac0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Axidmac0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Axidmac0MscAcgCtl {
    #[inline(always)]
    fn default() -> Axidmac0MscAcgCtl {
        <crate::RegValueT<Axidmac0MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Axidmac1MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for Axidmac1MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "AXI DMAC1 MSC and ACG configuration"]
pub type Axidmac1MscAcgCtl = crate::RegValueT<Axidmac1MscAcgCtl_SPEC>;

impl Axidmac1MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Axidmac1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Axidmac1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Axidmac1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Axidmac1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Axidmac1MscAcgCtl {
    #[inline(always)]
    fn default() -> Axidmac1MscAcgCtl {
        <crate::RegValueT<Axidmac1MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AxiMs0MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for AxiMs0MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "AXI_MS0  master security Controller & ACG configuration"]
pub type AxiMs0MscAcgCtl = crate::RegValueT<AxiMs0MscAcgCtl_SPEC>;

impl AxiMs0MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, AxiMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,AxiMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, AxiMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,AxiMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for AxiMs0MscAcgCtl {
    #[inline(always)]
    fn default() -> AxiMs0MscAcgCtl {
        <crate::RegValueT<AxiMs0MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AxiMs1MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for AxiMs1MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "AXI_MS1  master security Controller & ACG configuration"]
pub type AxiMs1MscAcgCtl = crate::RegValueT<AxiMs1MscAcgCtl_SPEC>;

impl AxiMs1MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, AxiMs1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,AxiMs1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, AxiMs1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,AxiMs1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for AxiMs1MscAcgCtl {
    #[inline(always)]
    fn default() -> AxiMs1MscAcgCtl {
        <crate::RegValueT<AxiMs1MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AxiMs2MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for AxiMs2MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "AXI_MS2  master security Controller & ACG configuration"]
pub type AxiMs2MscAcgCtl = crate::RegValueT<AxiMs2MscAcgCtl_SPEC>;

impl AxiMs2MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, AxiMs2MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,AxiMs2MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, AxiMs2MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,AxiMs2MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for AxiMs2MscAcgCtl {
    #[inline(always)]
    fn default() -> AxiMs2MscAcgCtl {
        <crate::RegValueT<AxiMs2MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AxiMs3MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for AxiMs3MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "AXI_MS3  master security Controller & ACG configuration"]
pub type AxiMs3MscAcgCtl = crate::RegValueT<AxiMs3MscAcgCtl_SPEC>;

impl AxiMs3MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, AxiMs3MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,AxiMs3MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, AxiMs3MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,AxiMs3MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for AxiMs3MscAcgCtl {
    #[inline(always)]
    fn default() -> AxiMs3MscAcgCtl {
        <crate::RegValueT<AxiMs3MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExpMs0MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for ExpMs0MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "EXP_MS0  master security Controller & ACG configuration"]
pub type ExpMs0MscAcgCtl = crate::RegValueT<ExpMs0MscAcgCtl_SPEC>;

impl ExpMs0MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ExpMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ExpMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ExpMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ExpMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExpMs0MscAcgCtl {
    #[inline(always)]
    fn default() -> ExpMs0MscAcgCtl {
        <crate::RegValueT<ExpMs0MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExpMs1MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for ExpMs1MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "EXP_MS1  master security Controller & ACG configuration"]
pub type ExpMs1MscAcgCtl = crate::RegValueT<ExpMs1MscAcgCtl_SPEC>;

impl ExpMs1MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ExpMs1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ExpMs1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ExpMs1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ExpMs1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExpMs1MscAcgCtl {
    #[inline(always)]
    fn default() -> ExpMs1MscAcgCtl {
        <crate::RegValueT<ExpMs1MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExpMs2MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for ExpMs2MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "EXP_MS2  master security Controller & ACG configuration"]
pub type ExpMs2MscAcgCtl = crate::RegValueT<ExpMs2MscAcgCtl_SPEC>;

impl ExpMs2MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ExpMs2MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ExpMs2MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ExpMs2MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ExpMs2MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExpMs2MscAcgCtl {
    #[inline(always)]
    fn default() -> ExpMs2MscAcgCtl {
        <crate::RegValueT<ExpMs2MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExpMs3MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for ExpMs3MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "EXP_MS3  master security Controller & ACG configuration"]
pub type ExpMs3MscAcgCtl = crate::RegValueT<ExpMs3MscAcgCtl_SPEC>;

impl ExpMs3MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ExpMs3MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ExpMs3MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ExpMs3MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ExpMs3MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExpMs3MscAcgCtl {
    #[inline(always)]
    fn default() -> ExpMs3MscAcgCtl {
        <crate::RegValueT<ExpMs3MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc = "Master protection context control"]
#[non_exhaustive]
pub struct _Ms;

#[doc = "Master protection context control"]
pub type Ms = &'static _Ms;

unsafe impl ::core::marker::Sync for _Ms {}
impl _Ms {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Master \'x\' protection context control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<ms::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ms::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }
}

unsafe impl AsPtr for _Ms {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ms {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctl_SPEC;
    impl crate::sealed::RegSpec for Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Master \'x\' protection context control"]
    pub type Ctl = crate::RegValueT<Ctl_SPEC>;

    impl Ctl {
        #[doc = "Privileged setting (\'0\': user mode; \'1\': privileged mode).\n\nNotes:\nThis field is ONLY used for masters that do NOT provide their own user/privileged access control attribute.\nThe default/reset field value provides privileged mode access capabilities."]
        #[inline(always)]
        pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Master security controller configuration.\n0: Bus master is secure. Master can send both secure and non-secure transfers. Accesses to secure addresses are not blocked and the security flag, HNONSEC, is set accordingly. \n1: Bus master is non-secure. Master can send only non-secure\ntransfers. Access to secure addresses, that is, outside the\nUncheck regions, are blocked."]
        #[inline(always)]
        pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Protection context mask for protection contexts \'15\' down to \'0\'. Bit PC_MASK\\[i\\] indicates if the MS_PC_STRUCT\\[x\\].PC\\[3:0\\] protection context field can be set to the value \'i\':\n- PC_MASK\\[i\\] is \'0\': MS_PC_STRUCT\\[x\\].PC\\[3:0\\] can NOT be set to \'i\'; and PC\\[3:0\\] is not changed.\n- PC_MASK\\[i\\] is \'1\': MS_PC_STRUCT\\[x\\].PC\\[3:0\\] can be set to \'i\'.\n\nNote: When CM33_0 CM33_PC_CTL.VALID\\[i\\] is \'1\' (the associated protection context handler is valid), write transfers to PC_MASK\\[i\\] always write \'0\', regardless of data written. This ensures that when valid protection context handlers are used to enter protection contexts 0, 1, 2 or 3 through HW (HW modifies MS_PC_STRUCT\\[x\\].PC\\[3:0\\] on entry of the handler), it is NOT possible for SW to enter those protection contexts."]
        #[inline(always)]
        pub fn pc_mask(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Ctl {
        #[inline(always)]
        fn default() -> Ctl {
            <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}

#[doc = "Master protection context value"]
#[non_exhaustive]
pub struct _MsPc;

#[doc = "Master protection context value"]
pub type MsPc = &'static _MsPc;

unsafe impl ::core::marker::Sync for _MsPc {}
impl _MsPc {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Master \'x\' protection context value"]
    #[inline(always)]
    pub const fn pc(&self) -> &'static crate::common::Reg<ms_pc::Pc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ms_pc::Pc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Master \'x\' protection context value read mirror register"]
    #[inline(always)]
    pub const fn pc_read_mir(
        &self,
    ) -> &'static crate::common::Reg<ms_pc::PcReadMir_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ms_pc::PcReadMir_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }
}

unsafe impl AsPtr for _MsPc {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ms_pc {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pc_SPEC;
    impl crate::sealed::RegSpec for Pc_SPEC {
        type DataType = u32;
    }

    #[doc = "Master \'x\' protection context value"]
    pub type Pc = crate::RegValueT<Pc_SPEC>;

    impl Pc {
        #[doc = "Active protection context (PC). Modifications to this field are constrained by the associated  MS_CTL_STRUCT\\[x\\].CTL.PC_MASK value. PC\\[3:0\\] can be set to \'i\' only if the corresponding mask bit (PC_MASK\\[i\\]) is \'1\'.\n\nNote: When the APPCPUSS works with the M33SYSCPUSS, PCx_HANDLER is NOT implemented as CM33_0_PC_CTL.VALID\\[3:0\\] is exported to the APPCPUSS to clear PC_MASK\\[i\\] of the APPCPUSS masters."]
        #[inline(always)]
        pub fn pc(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Pc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,Pc_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn pc_saved(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, Pc_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,Pc_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Pc {
        #[inline(always)]
        fn default() -> Pc {
            <crate::RegValueT<Pc_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PcReadMir_SPEC;
    impl crate::sealed::RegSpec for PcReadMir_SPEC {
        type DataType = u32;
    }

    #[doc = "Master \'x\' protection context value read mirror register"]
    pub type PcReadMir = crate::RegValueT<PcReadMir_SPEC>;

    impl PcReadMir {
        #[doc = "Read-only mirror of PC.PC"]
        #[inline(always)]
        pub fn pc(
            self,
        ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, PcReadMir_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xf,1,0,u8,u8,PcReadMir_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Read-only mirror of PC.PC_SAVED"]
        #[inline(always)]
        pub fn pc_saved(
            self,
        ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, PcReadMir_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xf,1,0,u8,u8,PcReadMir_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for PcReadMir {
        #[inline(always)]
        fn default() -> PcReadMir {
            <crate::RegValueT<PcReadMir_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
