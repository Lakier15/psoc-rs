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
#[doc = r"DMAC"]
unsafe impl ::core::marker::Send for super::Dmac {}
unsafe impl ::core::marker::Sync for super::Dmac {}
impl super::Dmac {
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

    #[doc = "Active channels"]
    #[inline(always)]
    pub const fn active(&self) -> &'static crate::common::Reg<self::Active_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Active_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "DMA controller channel"]
    #[inline(always)]
    pub fn ch(self) -> &'static crate::common::ClusterRegisterArray<crate::dmac::_Ch, 2, 0x100> {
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
    #[doc = "IP enable:\n\'0\': Disabled. All non-retention registers (command and status registers) are reset to their default value when the IP is disabled. All retention registers retain their value when the IP is disabled.\n\'1\': Enabled."]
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

#[doc = "DMA controller channel"]
#[non_exhaustive]
pub struct _Ch;

#[doc = "DMA controller channel"]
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

    #[doc = "Channel current indices"]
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

    #[doc = "Channel current descriptor pointer"]
    #[inline(always)]
    pub const fn curr(&self) -> &'static crate::common::Reg<ch::Curr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<ch::Curr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "Channle software trigger"]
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
                self._svd2pac_as_ptr().add(96usize),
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
                self._svd2pac_as_ptr().add(100usize),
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
                self._svd2pac_as_ptr().add(104usize),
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
                self._svd2pac_as_ptr().add(108usize),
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
                self._svd2pac_as_ptr().add(112usize),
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
                self._svd2pac_as_ptr().add(116usize),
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
                self._svd2pac_as_ptr().add(120usize),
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
                self._svd2pac_as_ptr().add(124usize),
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
        #[doc = "User/privileged access control:\n\'0\': user mode.\n\'1\': privileged mode.\n\nThis field is set with the user/privileged access control of the transaction that writes this register; i.e. the access control is inherited from the write transaction and not specified by the transaction write data.\n\nAll transactions for this channel use the P field for the user/privileged access control (\'hprot\\[1\\]\')."]
        #[inline(always)]
        pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Secure/on-secure access control:\n\'0\': secure.\n\'1\': non-secure.\n\nThis field is set with the secure/non-secure access control of the transaction that writes this register; i.e. the access control is inherited from the write transaction and not specified by the transaction write data.\n\nAll transactions for this channel use the NS field for the secure/non-secure access control (\'hprot\\[4\\]\')."]
        #[inline(always)]
        pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Non-bufferable/bufferable access control:\n\'0\': non-bufferable.\n\'1\': bufferable.\n\nThis field is used to indicate to an AMBA bridge that a write transaction can complete without waiting for the destination to accept the write transaction data.\n\nAll transactions for this channel uses the B field for the non-bufferable/bufferable access control (\'hprot\\[2\\]\')."]
        #[inline(always)]
        pub fn b(self) -> crate::common::RegisterFieldBool<2, 1, 0, Ctl_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Protection context.\n\nThis field is set with the protection context of the transaction that writes this register; i.e. the context is inherited from the write transaction and not specified by the transaction write data.\n\nAll transactions for this channel uses the PC field for the protection context."]
        #[inline(always)]
        pub fn pc(
            self,
        ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<4,0xf,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Channel priority:\n\'0\': highest priority.\n\'1\'\n\'2\'\n\'3\': lowest priority.\n\nChannels with the same priority constitute a priority group and within this priority group, the following \'roundrobin\' arbitration is applied. \nA \'round\' consists of a contiguous sequence of channel activations, within this priority group, without any repetition. Within a round, higher priority is given to the lower channel indices. The notion of a round guarantees that within a group, higher channel indices do not yield to lower indices indefinitely."]
        #[inline(always)]
        pub fn prio(
            self,
        ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<8,0x3,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Channel enable:\n\'0\': Disabled. The channel\'s trigger is ignored and the channel cannot be made pending and therefore cannot be made active. If a pending channel is disabled, the channel is made non pending. If the activate channel is disabled, the channel is de-activated (bus transactions are completed). \n\'1\': Enabled.\n\nSW sets this field to \'1\' to enable a specific channel.\n\nHW sets this field to \'0\' when an error interrupt cause is activated."]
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
    pub struct Idx_SPEC;
    impl crate::sealed::RegSpec for Idx_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current indices"]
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

        #[doc = "Specifies the Y loop index, with Y_COUNT taken from the current descriptor. \n\nNote: HW sets this field to \'0\' when it loads a descriptor.."]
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
    pub struct Curr_SPEC;
    impl crate::sealed::RegSpec for Curr_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel current descriptor pointer"]
    pub type Curr = crate::RegValueT<Curr_SPEC>;

    impl Curr {
        #[doc = "Address of current descriptor. When this field is \'0\', there is no valid descriptor.\n\nNote: HW updates the current descriptor pointer CH_CURR_PTR with DESCR_NEXT_PTR after execution of the current descriptor."]
        #[inline(always)]
        pub fn ptr(
            self,
        ) -> crate::common::RegisterField<2, 0x3fffffff, 1, 0, u32, u32, Curr_SPEC, crate::common::RW>
        {
            crate::common::RegisterField::<
                2,
                0x3fffffff,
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

    #[doc = "Channle software trigger"]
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
        #[doc = "Indicates whether the descriptor information present in DESCR_CTL, DESCR_SRC, DESCR_DST, DESCR_X_SIZE, DESCR_X_INCR, DESCR_Y_SIZE, DESCR_Y_INCR, DESCR_NEXT status registers is valid or not."]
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
        #[doc = "Specifies whether the controller should wait for the input trigger to be deactivated; i.e. the selected system trigger is not active. This field is used to synchronize the controller with the agent that generated the trigger. This field is ONLY used at the completion of the transfer as specified by TR_IN. E.g., a TX FIFO indicates that it is empty and it needs a new data sample. The agent removes the trigger ONLY when the data sample has been written by the controller AND received by the agent.  Furthermore, the agent\'s trigger may be delayed by a few cycles before it reaches the controller. This field is used for level sensitive trigger, which reflect state (pulse sensitive triggers should have this field set to \'0\'). The wait cycles incurred by this field reduce DW controller performance.\n\'0\': Do not wait for trigger de-activation (for pulse sensitive triggers).\n\'1\': Wait for up to 4 cycles.\n\'2\': Wait for up to 16 cycles.\n\'3\': Wait indefinitely. This option may result in controller lockup if the trigger is not de-activated."]
        #[inline(always)]
        pub fn wait_for_deact(
            self,
        ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<0,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies when a completion interrupt is generated (CH_STATUS.INTR_CAUSE is set to COMPLETION):\n\'0\': An interrupt is generated after a single transfer. \n\'1\': An interrupt is generated after a single 1D transfer or a memory copy transfer\n- If the descriptor type is \'single\', the interrupt is generated after a single transfer.\n- If the descriptor type is \'1D\' or \'2D\', the interrupt is generated after the execution of a 1D transfer.\n- If the descriptor type is \'memory copy\', the interrupt is generated after the execution of a memory copy transfer.\n- If the descriptor type is \'scatter\' the interrupt is generated after the execution of a scatter transfer.\n\'2\': An interrupt is generated after the execution of the current descriptor (independent of the value of DESCR_NEXT_PTR.ADDR of the current descriptor).\n\'3\': An interrupt is generated after the execution of the current descriptor and the current descriptor\'s DESCR_NEXT_PTR.ADDR is \'0\'."]
        #[inline(always)]
        pub fn intr_type(
            self,
        ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<2,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies when an output trigger is generated:\n\'0\': An output trigger is generated after a single transfer. \n\'1\': An output trigger is generated after a single 1D transfer or a memory copy transfer.\n- If the descriptor type is \'single\', the output trigger is generated after a single transfer.\n- If the descriptor type is \'1D\' or \'2D\', the output trigger is generated after the execution of a 1D transfer.\n- If the descriptor type is \'memory copy\', the output trigger is generated after the execution of a memory copy transfer.\n- If the descriptor type is \'scatter\', the output trigger is generated after the execution of a scatter transfer.\n\'2\': An output trigger is generated after the execution of the current descriptor. \n\'3\': An output trigger is generated after the execution of a descriptor list: after the execution of the current descriptor AND the current descriptor\'s DESCR_NEXT_PTR.ADDR is \'0\'."]
        #[inline(always)]
        pub fn tr_out_type(
            self,
        ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<4,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies the input trigger type (not to be confused with the descriptor type):\n\'0\': A trigger results in the execution of a single transfer. The descriptor type can be single, 1D or 2D.\n\'1\': A trigger results in the execution of a single 1D transfer.\n- If the descriptor type is \'single\', the trigger results in the execution of a single transfer.\n- If the descriptor type is \'1D\' or \'2D\', the trigger results in the execution of a 1D transfer.\n- If the descriptor type is \'memory copy\', the trigger results in the execution of a memory copy transfer.\n- If the descriptor type is \'scatter\', the trigger results in the execution of an scatter transfer.\n\'2\': A trigger results in the execution of the current descriptor. \n\'3\': A trigger results in the execution of the current descriptor and continues (without requiring another input trigger) with the execution of the next descriptor using the next descriptor\'s information."]
        #[inline(always)]
        pub fn tr_in_type(
            self,
        ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<6,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Source data prefetch:\n\'0\': No source data prefetch. Source data transfers are only initiated AFTER the input trigger is activated.\n\'1\': Source data prefetch. Source data transfers are initiated as soon as the channel is enabled, the current descriptor pointer is NOT \'0\' and there is space available in the channel\'s data FIFO. When the input trigger is activated, the trigger can initiate destination data transfers with data that is already in the channel\'s data FIFO. This effectively shortens the initial delay of the data transfer.\n\nNote: data prefetch should be used with care, to ensure that data coherency is guaranteed and that prefetches do not cause undesired side effects."]
        #[inline(always)]
        pub fn data_prefetch(
            self,
        ) -> crate::common::RegisterFieldBool<8, 1, 0, DescrCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<8,1,0,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies the data element size:\n\'0\': Byte (8 bits).\n\'1\': Halfword (16 bits).\n\'2\': Word (32 bits).\nDATA_SIZE, SRC_TRANSFER_SIZE and DST_TRANSFER_SIZE together determine how data elements are transferred. The following are the 9 legal settings:\n- DATA is 8 bit, SRC is 8 bit, DST is 8 bit.\n- DATA is 8 bit, SRC is 32 bit (higher 24 bits are dropped), DST is 8 bit.\n- DATA is 8 bit, SRC is 8 bit, DST is 32 bit (higher 24 bits are made \'0\').\n- DATA is 8 bit, SRC is 32 bit (higher 24 bits are dropped), DST is 32 bit (higher 24 bits are made \'0\').\n- DATA is 16 bit, SRC is 16 bit, DST is 16 bit.\n- DATA is 16 bit, SRC is 32 bit (higher 16 bits are dropped), DST is 16 bit.\n- DATA is 16 bit, SRC is 16 bit, DST is 32 bit (higher 16 bits are made \'0\').\n- DATA is 16 bit, SRC is 32 bit (higher 16 bits are dropped), DST is 32 bit (higher 16 bits are made \'0\').\n- DATA is 32 bit, SRC is 32 bit, DST is 32 bit.\n\nNote: this field is not used for a \'memory copy\' descriptor type. Note: this field must be set to \'2\' for a \'initialization\' descriptor type."]
        #[inline(always)]
        pub fn data_size(
            self,
        ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<16,0x3,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies whether the channel is disabled or not after completion of the current descriptor (independent of the value of the DESCR_NEXT_PTR value):\n\'0\': Channel is not disabled.\n\'1\': Channel is disabled."]
        #[inline(always)]
        pub fn ch_disable(
            self,
        ) -> crate::common::RegisterFieldBool<24, 1, 0, DescrCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<24,1,0,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies the bus transfer size to the source location:\n\'0\': As specified by DATA_SIZE.\n\'1\': Word (32 bits).\nDistinguishing bus transfer size from data element size allows for source components with data elements that are smaller than their 32-bit bus interface width. E.g., an ADC source has a 32-bit bus transfer size, but only provides a 16-bit data element.\n\nNote: this field is not used for a \'memory copy\' descriptor type. Note: this field must be set to \'1\' for a \'scatter\' descriptor type."]
        #[inline(always)]
        pub fn src_transfer_size(
            self,
        ) -> crate::common::RegisterFieldBool<26, 1, 0, DescrCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<26,1,0,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies the bus transfer size to the destination location:\n\'0\': As specified by DATA_SIZE.\n\'1\': Word (32 bits).\nDistinguishing bus transfer size from data element size allows for destination components with data elements that are smaller than their 32-bit bus interface width. E.g., a DAC destination has a 32-bit bus transfer size, but only requires a 16-bit data element.\n\nNote: this field is not used for a \'memory copy\' descriptor type. Note: this field must be set to \'1\' for a \'scatter\' descriptor type."]
        #[inline(always)]
        pub fn dst_transfer_size(
            self,
        ) -> crate::common::RegisterFieldBool<27, 1, 0, DescrCtl_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<27,1,0,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Specifies the descriptor type (not to be confused with the trigger type):\n\'0\': Single transfer.\nThe DESCR_X_SIZE, DESCR_X_INCR, DESCR_Y_SIZE and DESCR_Y_INCR registers are NOT present. The DESCR_NEXT_PTR is at offset 0x0c.\n\'1\': 1D transfer.\nThe DESCR_X_SIZE and DESCR_X_INCR registers are present, the DESCR_Y_SIZE and DESCR_Y_INCR are NOT present. A 1D transfer consists out of DESCR_X_SIZE.X_COUNT+1 single transfers. The DESCR_NEXT_PTR is at offset 0x14.\n\'2\': 2D transfer.\nThe DESCR_X_SIZE, DESCR_X_INCR, DESCR_Y_SIZE and DESCR_Y_INCR registers are present. A 2D transfer consists of (DESCR_X_SIZE.X_COUNT+1)*(DESCR_Y_SIZE.Y_COUNT+1) single transfers. The DESCR_NEXT_PTR is at offset 0x1c.\n\'3\': Memory copy.\nThe DESCR_X_SIZE register is present, the DESCR_X_INCR, DESCR_Y_SIZE and DESCR_Y_INCR are NOT present. A memory copy transfer copies DESCR_X_SIZE.X_COUNT+1 Bytes and may use Byte, halfword and word transfers. The DESCR_NEXT_PTR is at offset 0x10.\n\'4\': Scatter transfer. The DESCR_X_SIZE register is present, the DESCR_DST, DESCR_X_INCR, DESCR_Y_SIZE and DESCR_Y_INCR are NOT present.\n\'5\'-\'7\': Undefined.\n\nAfter the execution of the current descriptor, the DESCR_NEXT_PTR address is copied to the channel\'s CH_CURR_PTR address and CH_STATUS.X_IDX and CH_STATUS.Y_IDX are set to \'0\'."]
        #[inline(always)]
        pub fn descr_type(
            self,
        ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, DescrCtl_SPEC, crate::common::R>
        {
            crate::common::RegisterField::<28,0x7,1,0,u8,u8,DescrCtl_SPEC,crate::common::R>::from_register(self,0)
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
        #[doc = "Base address of source location."]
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
        #[doc = "Base address of destination location."]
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
    pub struct DescrXSize_SPEC;
    impl crate::sealed::RegSpec for DescrXSize_SPEC {
        type DataType = u32;
    }

    #[doc = "Channel descriptor X size"]
    pub type DescrXSize = crate::RegValueT<DescrXSize_SPEC>;

    impl DescrXSize {
        #[doc = "Number of iterations (minus 1) of the \'X loop\' (X_COUNT+1 is the number of single transfers in a 1D transfer). This field is an unsigned number in the range \\[0, 65535\\], representing 1 through 65536 iterations.\n\nFor the \'memory copy\' descriptor type, (X_COUNT + 1) is the number of transferred Bytes. For the \'scatter\' descriptor type, ceiling(X_COUNT/2) is the number of (address, write data) initialization pairs processed."]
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
        #[doc = "Specifies increment of source address for each X loop iteration (in multiples of SRC_TRANSFER_SIZE). This field is a signed number (sign-magnitude format) in the range \\[-32768, 32767\\]. If this field is \'0\', the source address is not incremented. This is useful for reading from RX FIFO structures."]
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

        #[doc = "Specifies increment of destination address for each X loop iteration (in multiples of DST_TRANSFER_SIZE). This field is a signed number (sign-magnitude format) in the range \\[-32768, 32767\\]. If this field is \'0\', the destination address is not incremented. This is useful for writing to TX FIFO structures."]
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
        #[doc = "Number of iterations (minus 1) of the \'Y loop\' (X_COUNT+1)*(Y_COUNT+1) is the number of single transfers in a 2D transfer). This field is an unsigned number in the range \\[0, 65535\\], representing 1 through 65536 iterations."]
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
        #[doc = "Specifies increment of source address for each Y loop iteration (in multiples of SRC_TRANSFER_SIZE). This field is a signed number in the range \\[-32768, 32767\\]."]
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

        #[doc = "Specifies increment of destination address for each Y loop iteration (in multiples of DST_TRANSFER_SIZE). This field is a signed number in the range \\[-32768, 32767\\]."]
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
        #[doc = "Address of next descriptor in descriptor list. When this field is \'0\', this is the last descriptor in the descriptor list."]
        #[inline(always)]
        pub fn ptr(
            self,
        ) -> crate::common::RegisterField<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            DescrNext_SPEC,
            crate::common::R,
        > {
            crate::common::RegisterField::<
                2,
                0x3fffffff,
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
        #[doc = "Activated (set to \'1\') on completion of data transfer(s) as specified by the descriptor\'s CH_DESCR_CTL.INTR_TYPE."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a bus error for a load from the source."]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a bus error for a store to the destination."]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a misalignment of the source address."]
        #[inline(always)]
        pub fn src_misal(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') on a misalignment of the destination address."]
        #[inline(always)]
        pub fn dst_misal(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') when the channel is enabled (CH_CTL.ENABLED is \'1\') and CH_CURR_PTR is \'0\'."]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, Intr_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5, 1, 0, Intr_SPEC, crate::common::RW>::from_register(
                self, 0,
            )
        }

        #[doc = "Activated (set to \'1\') if the channel is disabled by SW (accidentally/incorrectly) when the data transfer engine is busy."]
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
        #[doc = "Write this field with \'1\' to set INTR.COMPLETION field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.SRC_BUS_ERROR field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.DST_BUS_ERROR field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.SRC_MISAL field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn src_misal(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.DST_MISAL field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn dst_misal(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.CURR_PTR_NULL field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.ACT_CH_DISABLED field to \'1\' (a write of \'0\' has no effect)."]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSet_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrSet_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Write this field with \'1\' to set INTR.DESCR_BUS_ERROR field to \'1\' (a write of \'0\' has no effect)."]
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
        #[doc = "Mask for INTR.COMPLETION interrupt."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.SRC_BUS_ERROR interrupt."]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.DST_BUS_ERROR interrupt."]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.SRC_MISAL interrupt."]
        #[inline(always)]
        pub fn src_misal(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.DST_MISAL interrupt."]
        #[inline(always)]
        pub fn dst_misal(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<4,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.CURR_PTR_NULL interrupt."]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.ACTIVE_CH_DISABLED interrupt."]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMask_SPEC, crate::common::RW> {
            crate::common::RegisterFieldBool::<6,1,0,IntrMask_SPEC,crate::common::RW>::from_register(self,0)
        }

        #[doc = "Mask for INTR.DESCR_BUS_ERROR interrupt."]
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
        #[doc = "Logical and of corresponding INTR.COMPLETION and INTR_MASK.COMPLETION fields."]
        #[inline(always)]
        pub fn completion(
            self,
        ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<0,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.SRC_BUS_ERROR and INTR_MASK.SRC_BUS_ERROR fields."]
        #[inline(always)]
        pub fn src_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<1,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.DST_BUS_ERROR and INTR_MASK.DST_BUS_ERROR fields."]
        #[inline(always)]
        pub fn dst_bus_error(
            self,
        ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<2,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.SRC_MISAL and INTR_MASK.SRC_MISAL fields."]
        #[inline(always)]
        pub fn src_misal(
            self,
        ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<3,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.DST_MISAL and INTR_MASK.DST_MISAL fields."]
        #[inline(always)]
        pub fn dst_misal(
            self,
        ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<4,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.CURR_PTR_NULL and INTR_MASK.CURR_PTR_NULL fields."]
        #[inline(always)]
        pub fn curr_ptr_null(
            self,
        ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<5,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.ACTIVE_CH_DISABLED and INTR_MASK.ACTIVE_CH_DISABLED fields."]
        #[inline(always)]
        pub fn active_ch_disabled(
            self,
        ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrMasked_SPEC, crate::common::R> {
            crate::common::RegisterFieldBool::<6,1,0,IntrMasked_SPEC,crate::common::R>::from_register(self,0)
        }

        #[doc = "Logical and of corresponding INTR.DESCR_BUS_ERROR and INTR_MASK.DESCR_BUS_ERROR fields."]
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
