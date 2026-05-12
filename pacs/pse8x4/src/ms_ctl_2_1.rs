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
#[doc = r"Master control registers"]
unsafe impl ::core::marker::Send for super::MsCtl21 {}
unsafe impl ::core::marker::Sync for super::MsCtl21 {}
impl super::MsCtl21 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "CODE_MS0 master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn code_ms0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::CodeMs0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CodeMs0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "SYS_MS0  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn sys_ms0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::SysMs0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SysMs0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8208usize),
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
                self._svd2pac_as_ptr().add(8212usize),
            )
        }
    }

    #[doc = "EXP_MS  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn exp_ms_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::ExpMsMscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ExpMsMscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8224usize),
            )
        }
    }

    #[doc = "DMAC-0  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn dmac0_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Dmac0MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Dmac0MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8240usize),
            )
        }
    }

    #[doc = "DMAC-1  master security Controller & ACG configuration"]
    #[inline(always)]
    pub const fn dmac1_msc_acg_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Dmac1MscAcgCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Dmac1MscAcgCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8256usize),
            )
        }
    }

    #[doc = "Master protection context control"]
    #[inline(always)]
    pub fn ms(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::ms_ctl_2_1::_Ms, 32, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x0usize))
        }
    }

    #[doc = "Master protection context value"]
    #[inline(always)]
    pub fn ms_pc(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::ms_ctl_2_1::_MsPc, 32, 0x10> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1000usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CodeMs0MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for CodeMs0MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "CODE_MS0 master security Controller & ACG configuration"]
pub type CodeMs0MscAcgCtl = crate::RegValueT<CodeMs0MscAcgCtl_SPEC>;

impl CodeMs0MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, CodeMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,CodeMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, CodeMs0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,CodeMs0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CodeMs0MscAcgCtl {
    #[inline(always)]
    fn default() -> CodeMs0MscAcgCtl {
        <crate::RegValueT<CodeMs0MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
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
pub struct ExpMsMscAcgCtl_SPEC;
impl crate::sealed::RegSpec for ExpMsMscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "EXP_MS  master security Controller & ACG configuration"]
pub type ExpMsMscAcgCtl = crate::RegValueT<ExpMsMscAcgCtl_SPEC>;

impl ExpMsMscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ExpMsMscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ExpMsMscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ExpMsMscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ExpMsMscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ExpMsMscAcgCtl {
    #[inline(always)]
    fn default() -> ExpMsMscAcgCtl {
        <crate::RegValueT<ExpMsMscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dmac0MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for Dmac0MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "DMAC-0  master security Controller & ACG configuration"]
pub type Dmac0MscAcgCtl = crate::RegValueT<Dmac0MscAcgCtl_SPEC>;

impl Dmac0MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Dmac0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Dmac0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Dmac0MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Dmac0MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Dmac0MscAcgCtl {
    #[inline(always)]
    fn default() -> Dmac0MscAcgCtl {
        <crate::RegValueT<Dmac0MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dmac1MscAcgCtl_SPEC;
impl crate::sealed::RegSpec for Dmac1MscAcgCtl_SPEC {
    type DataType = u32;
}

#[doc = "DMAC-1  master security Controller & ACG configuration"]
pub type Dmac1MscAcgCtl = crate::RegValueT<Dmac1MscAcgCtl_SPEC>;

impl Dmac1MscAcgCtl {
    #[doc = "Response type when the ACG is blocking the incoming transfers:\n0: Waited transfer \n1: Error response"]
    #[inline(always)]
    pub fn cfg_gate_resp(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Dmac1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,Dmac1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Reseponse type when transfers are not allowed by MSC.\n0: Read as zero, write ignore.\n1: Error response."]
    #[inline(always)]
    pub fn sec_resp(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Dmac1MscAcgCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,Dmac1MscAcgCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Dmac1MscAcgCtl {
    #[inline(always)]
    fn default() -> Dmac1MscAcgCtl {
        <crate::RegValueT<Dmac1MscAcgCtl_SPEC> as RegisterValue<_>>::new(2)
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
        #[doc = "Active protection context (PC). Modifications to this field are constrained by the associated  MS_CTL_STRUCT\\[x\\].CTL.PC_MASK value. PC\\[3:0\\] can be set to \'i\' only if the corresponding mask bit (PC_MASK\\[i\\]) is \'1\'.\n\nThe CM33_0 PC register is special: the PC field is modifiable by BOTH HW and SW (for all other masters, the PC field is modifiable by SW ONLY. For CM33_0 PC field HW modifications, the following holds:\n* On entry of a CM33_PC0/1/2/3_HANDLER exception/interrupt handler:\n   IF (the new PC is the same as MS_PC_STRUCT\\[0\\].PC)\n       PC is not affected; PC_SAVED is not affected.\n   ELSE IF (CM33_PC_CTL.VALID\\[MS_PC_STRUCT\\[0\\].PC\\])\n       An AHB5 bus error is generated for the exception handler fetch;\n       PC is not affected; PC_SAVED is not affected.\n   ELSE\n       PC = \'new PC\'; PC_SAVED = PC (push operation).\n* On entry of any other exception/interrupt handler:\n   PC = PC_SAVED; PC_SAVED is not affected (pop operation).\n\n\nNote: this field is NOT used by the DW controllers, DMA controllers as they inherit the protection context from master that configures the corresponding channel."]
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
