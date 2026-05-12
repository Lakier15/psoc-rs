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
#[doc = r"AXI DMAC"]
unsafe impl ::core::marker::Send for super::SaxiDmac {}
unsafe impl ::core::marker::Sync for super::SaxiDmac {}
impl super::SaxiDmac {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Enabled channels"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Active channels"]
    #[inline(always)]
    pub const fn active(&self) -> &'static crate::common::Reg<self::Active_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Active_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "AXI DMA controller channel"]
    #[inline(always)]
    pub fn ch(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::saxi_dmac::_Ch, 4, 0x100> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1000usize))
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
    #[doc = "IP enable:\n\'0\': Disabled. Clearing this field to \'0\' by software shuts down all channels by clearing their CH_CTL.ENABLED fields, unless all CH_STATUS.ENABLED fields are \'0\'. After all channels have completed their AXI transactions, all non-retention registers (command and status registers) are reset to their default value, and all retention registers retain their value.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterField<
        31,
        0x1,
        1,
        0,
        ctl::Enabled,
        ctl::Enabled,
        Ctl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            31,
            0x1,
            1,
            0,
            ctl::Enabled,
            ctl::Enabled,
            Ctl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}
pub mod ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Enabled_SPEC;
    pub type Enabled = crate::EnumBitfieldStruct<u8, Enabled_SPEC>;
    impl Enabled {
        #[doc = "N/A"]
        pub const DISABLED: Self = Self::new(0);

        #[doc = "N/A"]
        pub const ENABLED: Self = Self::new(1);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Enabled channels"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Specifies channels whose CH_STATUS.ENABLED = \'1\',  i.e. channels that are either enabled, or are still completing their AXI transactions after being disabled."]
    #[inline(always)]
    pub fn ch_en(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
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
pub struct Active_SPEC;
impl crate::sealed::RegSpec for Active_SPEC {
    type DataType = u32;
}

#[doc = "Active channels"]
pub type Active = crate::RegValueT<Active_SPEC>;

impl Active {
    #[doc = "Specifies active channels; i.e. enabled channels whose trigger got activated."]
    #[inline(always)]
    pub fn active(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, Active_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,Active_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Active {
    #[inline(always)]
    fn default() -> Active {
        <crate::RegValueT<Active_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc = "AXI DMA controller channel"]
#[non_exhaustive]
pub struct _Ch;

#[doc = "AXI DMA controller channel"]
pub type Ch = &'static _Ch;

unsafe impl ::core::marker::Sync for _Ch {}
impl _Ch {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "Channel control"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<ch::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Channel status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<ch::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Channel current X and Y indices"]
    #[inline(always)]
    pub const fn idx(&self) -> &'static crate::common::Reg<ch::Idx_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Idx_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(16usize),
            )
        }
    }

    #[doc = "Channel current source address"]
    #[inline(always)]
    pub const fn src(&self) -> &'static crate::common::Reg<ch::Src_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Src_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(20usize),
            )
        }
    }

    #[doc = "Channel current destination address"]
    #[inline(always)]
    pub const fn dst(&self) -> &'static crate::common::Reg<ch::Dst_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::Dst_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(24usize),
            )
        }
    }

    #[doc = "Channel current M index"]
    #[inline(always)]
    pub const fn m_idx(&self) -> &'static crate::common::Reg<ch::MIdx_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::MIdx_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(28usize),
            )
        }
    }

    #[doc = "Channel current descriptor pointer"]
    #[inline(always)]
    pub const fn curr(&self) -> &'static crate::common::Reg<ch::Curr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Curr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Channel software trigger"]
    #[inline(always)]
    pub const fn tr_cmd(&self) -> &'static crate::common::Reg<ch::TrCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::TrCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "Channel descriptor status"]
    #[inline(always)]
    pub const fn descr_status(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "Channel descriptor control"]
    #[inline(always)]
    pub const fn descr_ctl(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrCtl_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrCtl_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "Channel descriptor source"]
    #[inline(always)]
    pub const fn descr_src(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrSrc_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrSrc_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(84usize),
            )
        }
    }

    #[doc = "Channel descriptor destination"]
    #[inline(always)]
    pub const fn descr_dst(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrDst_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrDst_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(88usize),
            )
        }
    }

    #[doc = "Channel descriptor M size"]
    #[inline(always)]
    pub const fn descr_m_size(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrMSize_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrMSize_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(92usize),
            )
        }
    }

    #[doc = "Channel descriptor X size"]
    #[inline(always)]
    pub const fn descr_x_size(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrXSize_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrXSize_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "Channel descriptor X increment"]
    #[inline(always)]
    pub const fn descr_x_incr(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrXIncr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrXIncr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "Channel descriptor Y size"]
    #[inline(always)]
    pub const fn descr_y_size(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrYSize_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrYSize_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "Channel descriptor Y increment"]
    #[inline(always)]
    pub const fn descr_y_incr(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrYIncr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrYIncr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "Channel descriptor next pointer"]
    #[inline(always)]
    pub const fn descr_next(
        &self,
    ) -> &'static crate::common::Reg<ch::DescrNext_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::DescrNext_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "Interrupt"]
    #[inline(always)]
    pub const fn intr(&self) -> &'static crate::common::Reg<ch::Intr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Intr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Interrupt set"]
    #[inline(always)]
    pub const fn intr_set(
        &self,
    ) -> &'static crate::common::Reg<ch::IntrSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::IntrSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(132usize),
            )
        }
    }

    #[doc = "Interrupt mask"]
    #[inline(always)]
    pub const fn intr_mask(
        &self,
    ) -> &'static crate::common::Reg<ch::IntrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::IntrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(136usize),
            )
        }
    }

    #[doc = "Interrupt masked"]
    #[inline(always)]
    pub const fn intr_masked(
        &self,
    ) -> &'static crate::common::Reg<ch::IntrMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<ch::IntrMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(140usize),
            )
        }
    }
}

unsafe impl AsPtr for _Ch {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod ch {
    #[allow(unused_imports)]
    use crate::common::*;
    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ctl_SPEC;
    impl crate::sealed::RegSpec for Ctl_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel control"]
    pub type Ctl = crate::RegValueT<Ctl_SPEC>;

    impl Ctl {
        #[doc = "User/privileged access control:\n\'0\': user mode.\n\'1\': privileged mode.\n\nThis field can only be updated based on software write to this register. However, value of this field is set with the user/privileged access control of the transaction that writes this register; i.e.  the \'write data\' is ignored and instead the access control is inherited from the write transaction (\'hprot\\[1\\]\')\n\nAll transactions for this channel use the P field for the user/privileged access control (\'aprot\\[0\\]\').\n\nNote: This is an exception as compared to other registers, where the field value is inherited from the bus, instead of \'write data\'."]
        #[inline(always)]
        pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Secure/on-secure access control:\n\'0\': secure.\n\'1\': non-secure.\n\nThis field can only be updated based on software write to this register. However, value of this field is set with the secure/non-secure access control of the transaction that writes this register; i.e.  the \'write data\' is ignored and instead the access control is inherited from the write transaction (\'hnonsec\')\n\nAll transactions for this channel use the NS field for the secure/non-secure access control (\'aprot\\[1\\]\').\n\nNote: This is an exception as compared to other registers, where the field value is inherited from the bus, instead of \'write data\'."]
        #[inline(always)]
        pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Non-bufferable/bufferable access control:\n\'0\': non-bufferable.\n\'1\': bufferable.\n\nThis field is used to indicate to an AMBA bridge that a write transaction can complete without waiting for the destination to accept the write transaction data.\n\nAll transactions for this channel uses the B field for the non-bufferable/bufferable access control (\'acache\\[0\\]\')."]
        #[inline(always)]
        pub fn b(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Protection Context\n\nThis field can only be updated based on software write to this register. However, value of this field is set with the protection context of the transaction that writes this register;  i.e.  the \'write data\' is ignored and instead the context is inherited from the write transaction \n\nAll transactions for this channel uses the PC field for the protection context.\n\nNote: This is an exception as compared to other Registers, where the field value is inherited from the bus, instead of \'write data\'."]
        #[inline(always)]
        pub fn pc(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Channel priority:\n\'0\': highest priority.\n\'1\'\n\'2\'\n\'3\': lowest priority.\n\nChannels with the same priority constitute a priority group. Priority decoding determines the highest priority pending channel. This channel is determined as follows. First, the highest priority group with pending channels is identified. Second, within this priority group, roundrobin arbitration is applied. Roundrobin arbitration (within a priority group) gives the highest priority to the lower channel indices (within the priority group)."]
        #[inline(always)]
        pub fn prio(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Channel enable:\n\'0\': Disabled. The channel\'s trigger is ignored and the channel cannot be made active. If an active channel is disabled, the channel is de-activated: This field is set to \'0\' immediately, and CH_STATUS.ENABLED is set to \'0\' by HW after AXI bus transactions are completed. \n\'1\': Enabled.\n\nSW sets this field to \'1\' to enable a specific channel.\n\nHW sets this field to \'0\' in the following cases:\n- when an error interrupt cause is activated\n- when a descriptor has completed, if CH_DESCR_CTL.CH_DISABLE is \'1\'\n- when CTL.ENABLED is cleared to \'0\' by SW while the CH_STATUS.ENABLED field of at least one channel is \'1\'"]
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
            <crate::RegValueT<Ctl_SPEC> as RegisterValue<_>>::new(2)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Status_SPEC;
    impl crate::sealed::RegSpec for Status_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel status"]
    pub type Status = crate::RegValueT<Status_SPEC>;

    impl Status {
        #[doc = "Indicates the enable status of the channel.\n\'0\': Disabled.\n\'1\': Enabled.\n\nWhen CH_CTL.ENABLED is set to \'0\' by SW or by the activation of an error interrupt cause or by disabling the entire DMAC, HW sets this field to \'0\' after the channel has completed AXI transactions.\n\nWhen SW sets CH_CTL.ENABLED to \'1\' and this field is \'0\', it changes from \'0\' to \'1\' immediately (if the entire DMAC is still disabled by CTL.ENABLED, it changes from \'0\' to \'1\' after the DMAC gets enabled).\nIf this field is \'1\' at the time CH_CTL_ENABLED is changed from \'0\' to \'1\', then this field is first set to \'0\' by HW after the channel has completed AXI transactions, and it is set to \'1\' after one clock cycle if CH_CTL.ENABLED is still \'1\'. This ensures that the channel is properly initialized (except the retained registers)."]
        #[inline(always)]
        pub fn enabled(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, Status_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<31,1,0,Status_SPEC,crate::common::R>::from_register(self,0)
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
    pub struct Idx_SPEC;
    impl crate::sealed::RegSpec for Idx_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current X and Y indices"]
    pub type Idx = crate::RegValueT<Idx_SPEC>;

    impl Idx {
        #[doc = "Specifies the X loop index. In the range of \\[0, X_COUNT\\], with X_COUNT taken from the current descriptor. \n\nNote: HW sets this field to \'0\' when it loads a descriptor."]
        #[inline(always)]
        pub fn x(
            self,
        ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, Idx_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffff,1,0,u16,u16,Idx_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies the Y loop index. In the range of \\[0, Y_COUNT\\], with Y_COUNT taken from the current descriptor. \n\nNote: HW sets this field to \'0\' when it loads a descriptor.."]
        #[inline(always)]
        pub fn y(
            self,
        ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Idx_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Idx_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Idx {
        #[inline(always)]
        fn default() -> Idx {
            <crate::RegValueT<Idx_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Src_SPEC;
    impl crate::sealed::RegSpec for Src_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current source address"]
    pub type Src = crate::RegValueT<Src_SPEC>;

    impl Src {
        #[doc = "Current address of source location."]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Src_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Src_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Src {
        #[inline(always)]
        fn default() -> Src {
            <crate::RegValueT<Src_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dst_SPEC;
    impl crate::sealed::RegSpec for Dst_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current destination address"]
    pub type Dst = crate::RegValueT<Dst_SPEC>;

    impl Dst {
        #[doc = "Current address of destination location."]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, Dst_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,Dst_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for Dst {
        #[inline(always)]
        fn default() -> Dst {
            <crate::RegValueT<Dst_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MIdx_SPEC;
    impl crate::sealed::RegSpec for MIdx_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current M index"]
    pub type MIdx = crate::RegValueT<MIdx_SPEC>;

    impl MIdx {
        #[doc = "Specifies the M loop index. In the range of \\[0, M_COUNT\\], with M_COUNT taken from the current descriptor. \n\nNote: HW sets this field to \'0\' when it loads a descriptor."]
        #[inline(always)]
        pub fn m(
            self,
        ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, MIdx_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,MIdx_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for MIdx {
        #[inline(always)]
        fn default() -> MIdx {
            <crate::RegValueT<MIdx_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Curr_SPEC;
    impl crate::sealed::RegSpec for Curr_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current descriptor pointer"]
    pub type Curr = crate::RegValueT<Curr_SPEC>;

    impl Curr {
        #[doc = "Address of current descriptor. When this field is \'0\', there is no valid descriptor.\n\nNote: HW updates the current descriptor pointer CH_CURR_PTR with DESCR_NEXT_PTR after execution of the current descriptor. \n\nNote: When this field is \'0\', and the DMAC and the channel are enabled, and the channel is triggered, then this will raise the CURR_PTR_NULL interrupt, and initiate the disabling of the channel. If this field is changed to a value different from \'0\' afterwards, then the channel may start to fetch the descriptor before finally being disabled, and the ISR will find this field not being \'0\' although the CURR_PTR_NULL interrupt has been raised."]
        #[inline(always)]
        pub fn ptr(
            self,
        ) -> crate::common::RegisterField<3, 0x1fffffff, 1, 0, u32, u32, Curr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                3,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                Curr_SPEC,
                crate::common::RW,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for Curr {
        #[inline(always)]
        fn default() -> Curr {
            <crate::RegValueT<Curr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct TrCmd_SPEC;
    impl crate::sealed::RegSpec for TrCmd_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel software trigger"]
    pub type TrCmd = crate::RegValueT<TrCmd_SPEC>;

    impl TrCmd {
        #[doc = "Software trigger. When written with \'1\', a trigger is generated which sets \'trigger pending\' (only if the channel is enabled). A read always returns a 0."]
        #[inline(always)]
        pub fn activate(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, TrCmd_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,TrCmd_SPEC,crate::common::RW>::from_register(self,0)
        }
    }
    impl ::core::default::Default for TrCmd {
        #[inline(always)]
        fn default() -> TrCmd {
            <crate::RegValueT<TrCmd_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrStatus_SPEC;
    impl crate::sealed::RegSpec for DescrStatus_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor status"]
    pub type DescrStatus = crate::RegValueT<DescrStatus_SPEC>;

    impl DescrStatus {
        #[doc = "Indicates whether the descriptor information present in DESCR_CTL, DESCR_SRC, DESCR_DST, DESCR_M_SIZE, DESCR_X_SIZE, DESCR_X_INCR, DESCR_Y_SIZE, DESCR_Y_INCR, DESCR_NEXT status registers is valid or not.\n\n0: Valid \n1: Not Valid"]
        #[inline(always)]
        pub fn valid(
            self,
        ) -> crate::common::RegisterFieldBool<31, 1, 0, DescrStatus_SPEC, crate::common::R>
        {
            crate::common::RegisterFieldBool::<31,1,0,DescrStatus_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DescrStatus {
        #[inline(always)]
        fn default() -> DescrStatus {
            <crate::RegValueT<DescrStatus_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrCtl_SPEC;
    impl crate::sealed::RegSpec for DescrCtl_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor control"]
    pub type DescrCtl = crate::RegValueT<DescrCtl_SPEC>;

    impl DescrCtl {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn wait_for_deact(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn intr_type(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr_out_type(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn tr_in_type(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn data_prefetch(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, DescrCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn ch_disable(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, DescrCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn descr_type(
            self,
        ) -> crate::common::RegisterField<28, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for DescrCtl {
        #[inline(always)]
        fn default() -> DescrCtl {
            <crate::RegValueT<DescrCtl_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrSrc_SPEC;
    impl crate::sealed::RegSpec for DescrSrc_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor source"]
    pub type DescrSrc = crate::RegValueT<DescrSrc_SPEC>;

    impl DescrSrc {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DescrSrc_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DescrSrc_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrSrc {
        #[inline(always)]
        fn default() -> DescrSrc {
            <crate::RegValueT<DescrSrc_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrDst_SPEC;
    impl crate::sealed::RegSpec for DescrDst_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor destination"]
    pub type DescrDst = crate::RegValueT<DescrDst_SPEC>;

    impl DescrDst {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn addr(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DescrDst_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                DescrDst_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrDst {
        #[inline(always)]
        fn default() -> DescrDst {
            <crate::RegValueT<DescrDst_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrMSize_SPEC;
    impl crate::sealed::RegSpec for DescrMSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor M size"]
    pub type DescrMSize = crate::RegValueT<DescrMSize_SPEC>;

    impl DescrMSize {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn m_count(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            DescrMSize_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffffff,
                1,
                0,
                u32,
                u32,
                DescrMSize_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrMSize {
        #[inline(always)]
        fn default() -> DescrMSize {
            <crate::RegValueT<DescrMSize_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrXSize_SPEC;
    impl crate::sealed::RegSpec for DescrXSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor X size"]
    pub type DescrXSize = crate::RegValueT<DescrXSize_SPEC>;

    impl DescrXSize {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn x_count(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DescrXSize_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DescrXSize_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrXSize {
        #[inline(always)]
        fn default() -> DescrXSize {
            <crate::RegValueT<DescrXSize_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrXIncr_SPEC;
    impl crate::sealed::RegSpec for DescrXIncr_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor X increment"]
    pub type DescrXIncr = crate::RegValueT<DescrXIncr_SPEC>;

    impl DescrXIncr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn src_x(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DescrXIncr_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DescrXIncr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dst_x(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            DescrXIncr_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                DescrXIncr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrXIncr {
        #[inline(always)]
        fn default() -> DescrXIncr {
            <crate::RegValueT<DescrXIncr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrYSize_SPEC;
    impl crate::sealed::RegSpec for DescrYSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor Y size"]
    pub type DescrYSize = crate::RegValueT<DescrYSize_SPEC>;

    impl DescrYSize {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn y_count(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DescrYSize_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DescrYSize_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrYSize {
        #[inline(always)]
        fn default() -> DescrYSize {
            <crate::RegValueT<DescrYSize_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrYIncr_SPEC;
    impl crate::sealed::RegSpec for DescrYIncr_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor Y increment"]
    pub type DescrYIncr = crate::RegValueT<DescrYIncr_SPEC>;

    impl DescrYIncr {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn src_y(
            self,
        ) -> crate::common::RegisterField<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            DescrYIncr_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                0,
                0xffff,
                1,
                0,
                u16,
                u16,
                DescrYIncr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dst_y(
            self,
        ) -> crate::common::RegisterField<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            DescrYIncr_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                16,
                0xffff,
                1,
                0,
                u16,
                u16,
                DescrYIncr_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrYIncr {
        #[inline(always)]
        fn default() -> DescrYIncr {
            <crate::RegValueT<DescrYIncr_SPEC> as RegisterValue<_>>::new(0)
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DescrNext_SPEC;
    impl crate::sealed::RegSpec for DescrNext_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor next pointer"]
    pub type DescrNext = crate::RegValueT<DescrNext_SPEC>;

    impl DescrNext {
        #[doc = "N/A"]
        #[inline(always)]
        pub fn ptr(
            self,
        ) -> crate::common::RegisterField<
            3,
            0x1fffffff,
            1,
            0,
            u32,
            u32,
            DescrNext_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                3,
                0x1fffffff,
                1,
                0,
                u32,
                u32,
                DescrNext_SPEC,
                crate::common::R,
            >::from_register(self, 0)
        }
    }
    impl ::core::default::Default for DescrNext {
        #[inline(always)]
        fn default() -> DescrNext {
            <crate::RegValueT<DescrNext_SPEC> as RegisterValue<_>>::new(0)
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
        #[doc = "Activated (set to \'1\') on completion of data transfer(s) as specified by the descriptor\'s CH_DESCR_CTL.INTR_TYPE.\nNote that this flag is not valid if it is activated along with  INTR.SRC_BUS_ERROR. In this case destination data corresponding to this completion flag may be corrupted."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a bus error for a load from the source.\nNote that INTR.COMPLETION is not valid if it is activated along with  INTR.SRC_BUS_ERROR. \nWhen INTR.SRC_BUS_ERROR status is activated, then destination data may be corrupted."]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a bus error for a store to the destination.\nAlso activated when an AXI write response is received although there is no outstanding write transaction."]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') when the descriptor type is invalid."]
        #[inline(always)]
        pub fn invalid_descr_type(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') when the channel is enabled (CH_CTL.ENABLED is \'1\'), CH_CURR_PTR is \'0\', and the channel is triggered."]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') when the channel is disabled and the data transfer engine is busy, i.e there is a pending trigger. This flag is also set if an input trigger is received at the same time another error occurs (in this case, ACT_CH_DISABLED is set in addition to another error interrupt flag)."]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a bus error for a load of the descriptor."]
        #[inline(always)]
        pub fn descr_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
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
        #[doc = "Write this field with \'1\' to set corresponding INTR field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn invalid_descr_type(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn descr_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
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
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn invalid_descr_type(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn descr_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<7,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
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
        #[doc = "Logical and of corresponding INTR and INTR_MASK fields."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn invalid_descr_type(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "N/A"]
        #[inline(always)]
        pub fn descr_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<7,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }
    }
    impl ::core::default::Default for IntrMasked {
        #[inline(always)]
        fn default() -> IntrMasked {
            <crate::RegValueT<IntrMasked_SPEC> as RegisterValue<_>>::new(0)
        }
    }
}
