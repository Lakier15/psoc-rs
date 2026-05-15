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
unsafe impl ::core::marker::Send for super::Mxcordic10 {}
unsafe impl ::core::marker::Sync for super::Mxcordic10 {}
impl super::Mxcordic10 {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Module Identification Register"]
    #[inline(always)]
    pub const fn id(&self) -> &'static crate::common::Reg<self::Id_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Id_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Interrupt Cause Register"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<self::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Interrupt Set Register"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Interrupt Mask Register"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Interrupt Masked Register"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "CORDIC Keep Register"]
    #[inline(always)]
    pub const fn keep(&self) -> &'static crate::common::Reg<self::Keep_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Keep_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "CORDIC Control Register"]
    #[inline(always)]
    pub const fn con(&self) -> &'static crate::common::Reg<self::Con_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Con_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "CORDIC X Data Register"]
    #[inline(always)]
    pub const fn cordx(&self) -> &'static crate::common::Reg<self::Cordx_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cordx_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "CORDIC Y Data Register"]
    #[inline(always)]
    pub const fn cordy(&self) -> &'static crate::common::Reg<self::Cordy_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cordy_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "CORDIC Z Data Register"]
    #[inline(always)]
    pub const fn cordz(&self) -> &'static crate::common::Reg<self::Cordz_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cordz_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "CORDIC X Result Register"]
    #[inline(always)]
    pub const fn corrx(&self) -> &'static crate::common::Reg<self::Corrx_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Corrx_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "CORDIC Y Result Register"]
    #[inline(always)]
    pub const fn corry(&self) -> &'static crate::common::Reg<self::Corry_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Corry_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "CORDIC Z Result Register"]
    #[inline(always)]
    pub const fn corrz(&self) -> &'static crate::common::Reg<self::Corrz_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Corrz_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(92usize),
            )
        }
    }

    #[doc = "CORDIC Status Register"]
    #[inline(always)]
    pub const fn stat(&self) -> &'static crate::common::Reg<self::Stat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Stat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "CORDIC Start Command Register"]
    #[inline(always)]
    pub const fn start_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::StartCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::StartCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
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

#[doc = "N/A"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "Enables/Disables IP"]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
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
pub struct Id_SPEC;
impl crate::sealed::RegSpec for Id_SPEC {
    type DataType = u32;
}

#[doc = "Module Identification Register"]
pub type Id = crate::RegValueT<Id_SPEC>;

impl Id {
    #[doc = "Module Revision Number - MOD_REV"]
    #[inline(always)]
    pub fn mod_rev(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Id_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Module Type - MOD_TYPE"]
    #[inline(always)]
    pub fn mod_type(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Id_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Id_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Module Number Value - MOD_NUMBER"]
    #[inline(always)]
    pub fn mod_number(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Id_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Id_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Id {
    #[inline(always)]
    fn default() -> Id {
        <crate::RegValueT<Id_SPEC> as RegisterValue<_>>::new(3702702081)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intr_SPEC;
impl crate::sealed::RegSpec for Intr_SPEC {
    type DataType = u32;
}

#[doc = "Interrupt Cause Register"]
pub type Intr = crate::RegValueT<Intr_SPEC>;

impl Intr {
    #[doc = "CORDIC End of Calculation Event Flag - CDEOC"]
    #[inline(always)]
    pub fn cdeoc(self) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CORDIC Error Event Flag - CDERR"]
    #[inline(always)]
    pub fn cderr(self) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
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

#[doc = "Interrupt Set Register"]
pub type IntrSet = crate::RegValueT<IntrSet_SPEC>;

impl IntrSet {
    #[doc = "CORDIC Event Flag Set - CDEOC"]
    #[inline(always)]
    pub fn cdeoc(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CORDIC Error Event Flag Set - CDERR"]
    #[inline(always)]
    pub fn cderr(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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

#[doc = "Interrupt Mask Register"]
pub type IntrMask = crate::RegValueT<IntrMask_SPEC>;

impl IntrMask {
    #[doc = "CORDIC End of Calculation Interrupt Mask- CDEOC"]
    #[inline(always)]
    pub fn cdeoc(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CORDIC Error Interrupt Mask - CDERR"]
    #[inline(always)]
    pub fn cderr(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrMask_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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

#[doc = "Interrupt Masked Register"]
pub type IntrMasked = crate::RegValueT<IntrMasked_SPEC>;

impl IntrMasked {
    #[doc = "CORDIC End of Calculation Interrupt Masked- CDEOC"]
    #[inline(always)]
    pub fn cdeoc(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "CORDIC Error Interrupt Masked - CDERR"]
    #[inline(always)]
    pub fn cderr(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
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
pub struct Keep_SPEC;
impl crate::sealed::RegSpec for Keep_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Keep Register"]
pub type Keep = crate::RegValueT<Keep_SPEC>;

impl Keep {
    #[doc = "Last X Result as Initial Data for New Calculation - KEEPX"]
    #[inline(always)]
    pub fn keepx(self) -> crate::common::RegisterFieldBool<5, 1, 0, Keep_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, Keep_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Last Y Result as Initial Data for New Calculation - KEEPY"]
    #[inline(always)]
    pub fn keepy(self) -> crate::common::RegisterFieldBool<6, 1, 0, Keep_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, Keep_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Last Z Result as Initial Data for New Calculation - KEEPZ"]
    #[inline(always)]
    pub fn keepz(self) -> crate::common::RegisterFieldBool<7, 1, 0, Keep_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, Keep_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Keep {
    #[inline(always)]
    fn default() -> Keep {
        <crate::RegValueT<Keep_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Con_SPEC;
impl crate::sealed::RegSpec for Con_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Control Register"]
pub type Con = crate::RegValueT<Con_SPEC>;

impl Con {
    #[doc = "Operating Mode - MODE"]
    #[inline(always)]
    pub fn mode(
        self,
    ) -> crate::common::RegisterField<1, 0x3, 1, 0, con::Mode, con::Mode, Con_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            1,
            0x3,
            1,
            0,
            con::Mode,
            con::Mode,
            Con_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Rotation Vectoring Selection - ROTVEC"]
    #[inline(always)]
    pub fn rotvec(
        self,
    ) -> crate::common::RegisterField<
        3,
        0x1,
        1,
        0,
        con::Rotvec,
        con::Rotvec,
        Con_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            3,
            0x1,
            1,
            0,
            con::Rotvec,
            con::Rotvec,
            Con_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Start Method - ST_MODE"]
    #[inline(always)]
    pub fn st_mode(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x1,
        1,
        0,
        con::StMode,
        con::StMode,
        Con_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x1,
            1,
            0,
            con::StMode,
            con::StMode,
            Con_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Result Data Format for X in Circular Vectoring Mode - X_USIGN"]
    #[inline(always)]
    pub fn x_usign(
        self,
    ) -> crate::common::RegisterField<
        5,
        0x1,
        1,
        0,
        con::XUsign,
        con::XUsign,
        Con_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            5,
            0x1,
            1,
            0,
            con::XUsign,
            con::XUsign,
            Con_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "X and Y Magnitude Prescaler - MPS"]
    #[inline(always)]
    pub fn mps(
        self,
    ) -> crate::common::RegisterField<6, 0x3, 1, 0, con::Mps, con::Mps, Con_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<6,0x3,1,0,con::Mps,con::Mps,Con_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of CORDIC iterations divided by 4"]
    #[inline(always)]
    pub fn n_iter(
        self,
    ) -> crate::common::RegisterField<
        8,
        0x7,
        1,
        0,
        con::NIter,
        con::NIter,
        Con_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0x7,
            1,
            0,
            con::NIter,
            con::NIter,
            Con_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Con {
    #[inline(always)]
    fn default() -> Con {
        <crate::RegValueT<Con_SPEC> as RegisterValue<_>>::new(98)
    }
}
pub mod con {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mode_SPEC;
    pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
    impl Mode {
        #[doc = "N/A"]
        pub const LINEAR: Self = Self::new(0);

        #[doc = "N/A"]
        pub const CIRCULAR: Self = Self::new(1);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(2);

        #[doc = "N/A"]
        pub const HYPERBOLIC: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Rotvec_SPEC;
    pub type Rotvec = crate::EnumBitfieldStruct<u8, Rotvec_SPEC>;
    impl Rotvec {
        #[doc = "N/A"]
        pub const VECTORING: Self = Self::new(0);

        #[doc = "N/A"]
        pub const ROTATION: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct StMode_SPEC;
    pub type StMode = crate::EnumBitfieldStruct<u8, StMode_SPEC>;
    impl StMode {
        #[doc = "Operation starts with write into CORDZ register"]
        pub const AUTO: Self = Self::new(0);

        #[doc = "Operation starts with write into START_CMD register"]
        pub const ST: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct XUsign_SPEC;
    pub type XUsign = crate::EnumBitfieldStruct<u8, XUsign_SPEC>;
    impl XUsign {
        #[doc = "N/A"]
        pub const SIGNED: Self = Self::new(0);

        #[doc = "N/A"]
        pub const UNSIGNED: Self = Self::new(1);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mps_SPEC;
    pub type Mps = crate::EnumBitfieldStruct<u8, Mps_SPEC>;
    impl Mps {
        #[doc = "N/A"]
        pub const DIVIDE_BY_1: Self = Self::new(0);

        #[doc = "N/A"]
        pub const DIVIDE_BY_2: Self = Self::new(1);

        #[doc = "N/A"]
        pub const DIVIDE_BY_4: Self = Self::new(2);

        #[doc = "N/A"]
        pub const NO_CHANGE: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct NIter_SPEC;
    pub type NIter = crate::EnumBitfieldStruct<u8, NIter_SPEC>;
    impl NIter {
        #[doc = "N/A"]
        pub const N_ITER_4: Self = Self::new(1);

        #[doc = "N/A"]
        pub const N_ITER_8: Self = Self::new(2);

        #[doc = "N/A"]
        pub const N_ITER_12: Self = Self::new(3);

        #[doc = "N/A"]
        pub const N_ITER_16: Self = Self::new(4);

        #[doc = "N/A"]
        pub const N_ITER_20: Self = Self::new(5);

        #[doc = "N/A"]
        pub const N_ITER_24: Self = Self::new(6);

        #[doc = "N/A"]
        pub const N_ITER_28: Self = Self::new(7);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cordx_SPEC;
impl crate::sealed::RegSpec for Cordx_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC X Data Register"]
pub type Cordx = crate::RegValueT<Cordx_SPEC>;

impl Cordx {
    #[doc = "Initial X Parameter Data - DATA"]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Cordx_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Cordx_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cordx {
    #[inline(always)]
    fn default() -> Cordx {
        <crate::RegValueT<Cordx_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cordy_SPEC;
impl crate::sealed::RegSpec for Cordy_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Y Data Register"]
pub type Cordy = crate::RegValueT<Cordy_SPEC>;

impl Cordy {
    #[doc = "Initial Y Parameter Data - DATA"]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Cordy_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Cordy_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cordy {
    #[inline(always)]
    fn default() -> Cordy {
        <crate::RegValueT<Cordy_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cordz_SPEC;
impl crate::sealed::RegSpec for Cordz_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Z Data Register"]
pub type Cordz = crate::RegValueT<Cordz_SPEC>;

impl Cordz {
    #[doc = "Initial Z Parameter Data - DATA"]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Cordz_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Cordz_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cordz {
    #[inline(always)]
    fn default() -> Cordz {
        <crate::RegValueT<Cordz_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Corrx_SPEC;
impl crate::sealed::RegSpec for Corrx_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC X Result Register"]
pub type Corrx = crate::RegValueT<Corrx_SPEC>;

impl Corrx {
    #[doc = "X Calculation Result - RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Corrx_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Corrx_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Corrx {
    #[inline(always)]
    fn default() -> Corrx {
        <crate::RegValueT<Corrx_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Corry_SPEC;
impl crate::sealed::RegSpec for Corry_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Y Result Register"]
pub type Corry = crate::RegValueT<Corry_SPEC>;

impl Corry {
    #[doc = "Y Calculation Result - RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Corry_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Corry_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Corry {
    #[inline(always)]
    fn default() -> Corry {
        <crate::RegValueT<Corry_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Corrz_SPEC;
impl crate::sealed::RegSpec for Corrz_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Z Result Register"]
pub type Corrz = crate::RegValueT<Corrz_SPEC>;

impl Corrz {
    #[doc = "Z Calculation Result - RESULT"]
    #[inline(always)]
    pub fn result(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, Corrz_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xffffff,1,0,u32,u32,Corrz_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Corrz {
    #[inline(always)]
    fn default() -> Corrz {
        <crate::RegValueT<Corrz_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat_SPEC;
impl crate::sealed::RegSpec for Stat_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Status Register"]
pub type Stat = crate::RegValueT<Stat_SPEC>;

impl Stat {
    #[doc = "Busy Indication - BSY"]
    #[inline(always)]
    pub fn bsy(self) -> crate::common::RegisterFieldBool<0, 1, 0, Stat_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Stat_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Stat {
    #[inline(always)]
    fn default() -> Stat {
        <crate::RegValueT<Stat_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StartCmd_SPEC;
impl crate::sealed::RegSpec for StartCmd_SPEC {
    type DataType = u32;
}

#[doc = "CORDIC Start Command Register"]
pub type StartCmd = crate::RegValueT<StartCmd_SPEC>;

impl StartCmd {
    #[doc = "Start Calculation Set - ST"]
    #[inline(always)]
    pub fn st(self) -> crate::common::RegisterFieldBool<0, 1, 0, StartCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, StartCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for StartCmd {
    #[inline(always)]
    fn default() -> StartCmd {
        <crate::RegValueT<StartCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}
