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
#[doc = r"TDM"]
unsafe impl ::core::marker::Send for super::Tdm {}
unsafe impl ::core::marker::Sync for super::Tdm {}
impl super::Tdm {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }
    #[doc = "TDM structure"]
    #[inline(always)]
    pub fn tdm_struct(
        self,
    ) -> &'static crate::common::ClusterRegisterArray<crate::tdm::_TdmStruct, 2, 0x200> {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8000usize))
        }
    }
}

#[doc = "TDM structure"]
#[non_exhaustive]
pub struct _TdmStruct;

#[doc = "TDM structure"]
pub type TdmStruct = &'static _TdmStruct;

unsafe impl ::core::marker::Sync for _TdmStruct {}
impl _TdmStruct {
    #[inline(always)]
    pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
        &*(ptr as *const _)
    }

    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self as *const Self as *mut u8
    }

    #[doc = "TDM TX structure"]
    #[inline(always)]
    pub const fn tdm_tx_struct(self) -> crate::tdm::tdm_struct::TdmTxStruct {
        unsafe {
            crate::tdm::tdm_struct::_TdmTxStruct::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "TDM RX structure"]
    #[inline(always)]
    pub const fn tdm_rx_struct(self) -> crate::tdm::tdm_struct::TdmRxStruct {
        unsafe {
            crate::tdm::tdm_struct::_TdmRxStruct::_svd2pac_from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }
}

unsafe impl AsPtr for _TdmStruct {
    fn as_ptr(&self) -> *mut u8 {
        self._svd2pac_as_ptr()
    }

    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
        Self::_svd2pac_from_ptr(ptr)
    }
}

pub mod tdm_struct {
    #[allow(unused_imports)]
    use crate::common::*;

    #[doc = "TDM TX structure"]
    #[non_exhaustive]
    pub struct _TdmTxStruct;

    #[doc = "TDM TX structure"]
    pub type TdmTxStruct = &'static _TdmTxStruct;

    unsafe impl ::core::marker::Sync for _TdmTxStruct {}
    impl _TdmTxStruct {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "TX control"]
        #[inline(always)]
        pub const fn tx_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "TX interface control"]
        #[inline(always)]
        pub const fn tx_if_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxIfCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxIfCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "TX channel control"]
        #[inline(always)]
        pub const fn tx_ch_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxChCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxChCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "TX test control"]
        #[inline(always)]
        pub const fn tx_test_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxTestCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxTestCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "TX route control"]
        #[inline(always)]
        pub const fn tx_route_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxRouteCtl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxRouteCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "TX FIFO control"]
        #[inline(always)]
        pub const fn tx_fifo_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxFifoCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxFifoCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(128usize),
                )
            }
        }

        #[doc = "TX FIFO status"]
        #[inline(always)]
        pub const fn tx_fifo_status(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxFifoStatus_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxFifoStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(132usize),
                )
            }
        }

        #[doc = "TX FIFO write"]
        #[inline(always)]
        pub const fn tx_fifo_wr(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::TxFifoWr_SPEC, crate::common::W> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::TxFifoWr_SPEC, crate::common::W>::from_ptr(
                    self._svd2pac_as_ptr().add(136usize),
                )
            }
        }

        #[doc = "Interrupt"]
        #[inline(always)]
        pub const fn intr_tx(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::IntrTx_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::IntrTx_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(192usize),
                )
            }
        }

        #[doc = "Interrupt set"]
        #[inline(always)]
        pub const fn intr_tx_set(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::IntrTxSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::IntrTxSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(196usize),
                )
            }
        }

        #[doc = "Interrupt mask"]
        #[inline(always)]
        pub const fn intr_tx_mask(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::IntrTxMask_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::IntrTxMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(200usize),
                )
            }
        }

        #[doc = "Interrupt masked"]
        #[inline(always)]
        pub const fn intr_tx_masked(
            &self,
        ) -> &'static crate::common::Reg<tdm_tx_struct::IntrTxMasked_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<tdm_tx_struct::IntrTxMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(204usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _TdmTxStruct {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod tdm_tx_struct {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxCtl_SPEC;
        impl crate::sealed::RegSpec for TxCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "TX control"]
        pub type TxCtl = crate::RegValueT<TxCtl_SPEC>;

        impl TxCtl {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn word_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                tx_ctl::WordSize,
                tx_ctl::WordSize,
                TxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    tx_ctl::WordSize,
                    tx_ctl::WordSize,
                    TxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn format(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3,
                1,
                0,
                tx_ctl::Format,
                tx_ctl::Format,
                TxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3,
                    1,
                    0,
                    tx_ctl::Format,
                    tx_ctl::Format,
                    TxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Master/slave setting:\n\'0\': Slave.\n- Externally driven signals: \'tdm_tx_sck_in\' and frame sync \'tdm_tx_fsync_in\'\n\'1\': Master.\n- Interface clock \'clk_if\' is used to generate transmitter \'tdm_tx_sck_out\' and transmitter \'tdm_tx_fsync_out\'."]
            #[inline(always)]
            pub fn ms(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1,
                1,
                0,
                tx_ctl::Ms,
                tx_ctl::Ms,
                TxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1,
                    1,
                    0,
                    tx_ctl::Ms,
                    tx_ctl::Ms,
                    TxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Transmitter (TX) enable:\n\'0\': Disabled. All non-retained MMIO registers (e.g. the TX_FIFO_STATUS and INTR_TX registers) have their fields reset to their default value.\n\'1\': Enabled.\n\nNote: when all transmitters and receivers are disabled, the SRAMs are driven into low power mode, if supported by the SRAM. When exiting such low power mode software needs to allow for a certain power up time before SRAM can be used, i.e. before ACTIVE can be asserted."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, TxCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,TxCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for TxCtl {
            #[inline(always)]
            fn default() -> TxCtl {
                <crate::RegValueT<TxCtl_SPEC> as RegisterValue<_>>::new(65536)
            }
        }
        pub mod tx_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct WordSize_SPEC;
            pub type WordSize = crate::EnumBitfieldStruct<u8, WordSize_SPEC>;
            impl WordSize {
                #[doc = "N/A"]
                pub const SIZE_8: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SIZE_10: Self = Self::new(1);

                #[doc = "N/A"]
                pub const SIZE_12: Self = Self::new(2);

                #[doc = "N/A"]
                pub const SIZE_14: Self = Self::new(3);

                #[doc = "N/A"]
                pub const SIZE_16: Self = Self::new(4);

                #[doc = "N/A"]
                pub const SIZE_18: Self = Self::new(5);

                #[doc = "N/A"]
                pub const SIZE_20: Self = Self::new(6);

                #[doc = "N/A"]
                pub const SIZE_24: Self = Self::new(7);

                #[doc = "N/A"]
                pub const SIZE_32: Self = Self::new(8);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Format_SPEC;
            pub type Format = crate::EnumBitfieldStruct<u8, Format_SPEC>;
            impl Format {
                #[doc = "N/A"]
                pub const LEFT_DELAYED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const LEFT: Self = Self::new(1);

                #[doc = "N/A"]
                pub const RIGHT_DELAYED: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RIGHT: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ms_SPEC;
            pub type Ms = crate::EnumBitfieldStruct<u8, Ms_SPEC>;
            impl Ms {
                #[doc = "N/A"]
                pub const SLAVE: Self = Self::new(0);

                #[doc = "N/A"]
                pub const MASTER: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxIfCtl_SPEC;
        impl crate::sealed::RegSpec for TxIfCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "TX interface control"]
        pub type TxIfCtl = crate::RegValueT<TxIfCtl_SPEC>;

        impl TxIfCtl {
            #[doc = "Interface clock divider (legal range \\[1, 255\\]). The TDM interface \'tdm_tx_sck_out\' output signal is defined as clk_if / (CLOCK_DIV + 1). CLOCK_DIV should be set to an odd value ({1, 3, 5, ..., 255}), to ensure a 50/50 percent duty cycle  clock.\n\nNote: Used in master configuration only."]
            #[inline(always)]
            pub fn clock_div(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,TxIfCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Interface clock \'clk_if\' selection:\n\'0\': SRSS clock clk_if_srss\\[0\\].\n\'1\': SRSS clock clk_if_srss\\[1\\].\n\'2\': SRSS clock clk_if_srss\\[2\\].\n\'3\': SRSS clock clk_if_srss\\[3\\].\n\'4\': Master interface clock \'tdm_tx_mck_in\'.\n\'5\'-\'7\': undefined.\n\nNote: the application is always required to program this field to a value different from the default."]
            #[inline(always)]
            pub fn clock_sel(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x7,
                1,
                0,
                tx_if_ctl::ClockSel,
                tx_if_ctl::ClockSel,
                TxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x7,
                    1,
                    0,
                    tx_if_ctl::ClockSel,
                    tx_if_ctl::ClockSel,
                    TxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Clock polarity:\n\'0\': Clock signal is used \'as is\'.\n\'1\': Clock signal is inverted.\n\nNote: Used in BOTH master and slave configurations."]
            #[inline(always)]
            pub fn sck_polarity(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, TxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,TxIfCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Channel synchronization polarity:\n\'0\': Channel synchronization signal is used \'as is\'.\n\'1\': Channel synchronization signal is inverted.\n\nNote: Used in BOTH master and slave configurations."]
            #[inline(always)]
            pub fn fsync_polarity(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, TxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,TxIfCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Channel synchronization pulse format:\n\'0\': Duration of a single bit period.\n\'1\': Duration of the first channel."]
            #[inline(always)]
            pub fn fsync_format(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1,
                1,
                0,
                tx_if_ctl::FsyncFormat,
                tx_if_ctl::FsyncFormat,
                TxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1,
                    1,
                    0,
                    tx_if_ctl::FsyncFormat,
                    tx_if_ctl::FsyncFormat,
                    TxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Number of channels in the frame:\n\'0\': Undefined/illegal.\n\'1\': 2 channels.\n\'2\': 3 channels.\n...\n\'31\': 32 channels.\n\nNote: the field value should be less than CH_NR (the number of support channels).\n\nNote: the TX_CH_CTL.CH_EN fields can be used to enable/disable indvidual channels."]
            #[inline(always)]
            pub fn ch_nr(
                self,
            ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, TxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    TxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Channel size:\n\'0\'-\'2\': Undefined/illegal.\n\'3\': 4 bits.\n...\n\'31\': 32 bits.\n\nNote: if TX_CTL.WORD_SIZE is greater than CH_SIZE, the more significant bits of the word are transmitted and the lesser significant bits of the word are dropped."]
            #[inline(always)]
            pub fn ch_size(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x1f,
                1,
                0,
                tx_if_ctl::ChSize,
                tx_if_ctl::ChSize,
                TxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x1f,
                    1,
                    0,
                    tx_if_ctl::ChSize,
                    tx_if_ctl::ChSize,
                    TxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "I2S mode setting:\n\'0\': TDM mode.\n\'1\': I2S mode."]
            #[inline(always)]
            pub fn i2s_mode(
                self,
            ) -> crate::common::RegisterField<
                31,
                0x1,
                1,
                0,
                tx_if_ctl::I2SMode,
                tx_if_ctl::I2SMode,
                TxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    31,
                    0x1,
                    1,
                    0,
                    tx_if_ctl::I2SMode,
                    tx_if_ctl::I2SMode,
                    TxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TxIfCtl {
            #[inline(always)]
            fn default() -> TxIfCtl {
                <crate::RegValueT<TxIfCtl_SPEC> as RegisterValue<_>>::new(520193799)
            }
        }
        pub mod tx_if_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ClockSel_SPEC;
            pub type ClockSel = crate::EnumBitfieldStruct<u8, ClockSel_SPEC>;
            impl ClockSel {
                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_0: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_1: Self = Self::new(1);

                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_2: Self = Self::new(2);

                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_3: Self = Self::new(3);

                #[doc = "N/A"]
                pub const SEL_TDM_TX_MCK_IN: Self = Self::new(4);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct FsyncFormat_SPEC;
            pub type FsyncFormat = crate::EnumBitfieldStruct<u8, FsyncFormat_SPEC>;
            impl FsyncFormat {
                #[doc = "N/A"]
                pub const BIT_PERIOD: Self = Self::new(0);

                #[doc = "N/A"]
                pub const CH_PERIOD: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ChSize_SPEC;
            pub type ChSize = crate::EnumBitfieldStruct<u8, ChSize_SPEC>;
            impl ChSize {
                #[doc = "N/A"]
                pub const SIZE_1: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SIZE_2: Self = Self::new(1);

                #[doc = "N/A"]
                pub const SIZE_32: Self = Self::new(31);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct I2SMode_SPEC;
            pub type I2SMode = crate::EnumBitfieldStruct<u8, I2SMode_SPEC>;
            impl I2SMode {
                #[doc = "N/A"]
                pub const TDM: Self = Self::new(0);

                #[doc = "N/A"]
                pub const I_2_S: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxChCtl_SPEC;
        impl crate::sealed::RegSpec for TxChCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "TX channel control"]
        pub type TxChCtl = crate::RegValueT<TxChCtl_SPEC>;

        impl TxChCtl {
            #[doc = "Channel enables: channel i is controlled by CH_EN\\[i\\].\n\'0\': Disabled. The TX FIFO does not produce channel i words and the transmitted channel i words on the interface are not driven (the output enable of the \'tdm_tx_sd_out\' output signal is not driven).\n\'1\': Enabled.\n\nNote: Only bit 0 through TX_IF_CTL.CH_NR may be set to \'1\'; i.e. only channels that are present in the frame can be enabled."]
            #[inline(always)]
            pub fn ch_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                TxChCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    TxChCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TxChCtl {
            #[inline(always)]
            fn default() -> TxChCtl {
                <crate::RegValueT<TxChCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxTestCtl_SPEC;
        impl crate::sealed::RegSpec for TxTestCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "TX test control"]
        pub type TxTestCtl = crate::RegValueT<TxTestCtl_SPEC>;

        impl TxTestCtl {
            #[doc = "Test mode enable.\n\'0\': Disabled. Functional mode.\n- Transmitter tx_sck_in = IOSS tdm_tx_sck_in.\n- Transmitter tx_fsync_in = IOSS tdm_tx_fsync_in.\n- Receiver rx_sd_in = IOSS tdm_rx_sd_in.\n\'1\': Enabled. Test mode (intended to be used with (slave transmitter, master receiver) configuration).\n- Transmitter tx_sck_in = Receiver tdm_rx_sck_out.\n- Transmitter tx_fsync_in = Receiver tdm_rx_fsync_out.\n- Receiver rx_sd_in = Transmitter tdm_tx_sd_out.\n\nNote: TX_TEST_CTL.ENABLED and RX_TEST_CTL.ENABLED should not be set to \'1\' simultaneously."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterField<
                31,
                0x1,
                1,
                0,
                tx_test_ctl::Enabled,
                tx_test_ctl::Enabled,
                TxTestCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    31,
                    0x1,
                    1,
                    0,
                    tx_test_ctl::Enabled,
                    tx_test_ctl::Enabled,
                    TxTestCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TxTestCtl {
            #[inline(always)]
            fn default() -> TxTestCtl {
                <crate::RegValueT<TxTestCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod tx_test_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Enabled_SPEC;
            pub type Enabled = crate::EnumBitfieldStruct<u8, Enabled_SPEC>;
            impl Enabled {
                #[doc = "N/A"]
                pub const FUNCTIONAL: Self = Self::new(0);

                #[doc = "N/A"]
                pub const TEST: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxRouteCtl_SPEC;
        impl crate::sealed::RegSpec for TxRouteCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "TX route control"]
        pub type TxRouteCtl = crate::RegValueT<TxRouteCtl_SPEC>;

        impl TxRouteCtl {
            #[doc = "Controls routing to the TX slave signalling inputs (FSYNC/SCK):\n\'0\': TX slave signaling indipendent from RX signaling:\n- Transmitter tx_sck_in = IOSS tdm_tx_sck_in\n- Transmitter tx_fsync_in = IOSS tdm_tx_fsync_in\n\'1\': TX slave signalling inputs driven by RX Slave:\n- Transmitter tx_sck_in = IOSS tdm_rx_sck_in\n- Transmitter tx_fsync_in = IOSS tdm_rx_fsync_in\n\'2\': TX slave signalling inputs driven by RX Master:\n- Transmitter tx_sck_in = receiver tdm_rx_sck_out\n- Transmitter tx_fsync_in = receiver tdm_rx_fsync_out\n\nNote: MODE=0 is the default behaviour. MODE=1 or 2 is intended to allow the TX slave to share the same signaling used by the RX. This feature can be used to reduce the number of IO pins necessary to connect to an external codec supporting common TX/RX signaling. \n\nNote: when MODE=1 or 2, TX_TEST_CTL.ENABLED and RX_TEST_CTL.ENABLED should not be set to \'1\'."]
            #[inline(always)]
            pub fn mode(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                tx_route_ctl::Mode,
                tx_route_ctl::Mode,
                TxRouteCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    tx_route_ctl::Mode,
                    tx_route_ctl::Mode,
                    TxRouteCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TxRouteCtl {
            #[inline(always)]
            fn default() -> TxRouteCtl {
                <crate::RegValueT<TxRouteCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod tx_route_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Mode_SPEC;
            pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
            impl Mode {
                #[doc = "N/A"]
                pub const TX_IN_DRIVEN_BY_IOSS_TX_IN: Self = Self::new(0);

                #[doc = "N/A"]
                pub const TX_IN_DRIVEN_BY_IOSS_RX_IN: Self = Self::new(1);

                #[doc = "N/A"]
                pub const TX_IN_DRIVEN_BY_RX_OUT: Self = Self::new(2);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxFifoCtl_SPEC;
        impl crate::sealed::RegSpec for TxFifoCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "TX FIFO control"]
        pub type TxFifoCtl = crate::RegValueT<TxFifoCtl_SPEC>;

        impl TxFifoCtl {
            #[doc = "Trigger level. When the TX FIFO has less entries than the number of this field, a transmitter trigger event is generated:\n- INTR_TX.FIFO_TRIGGER = (# FIFO entries < TRIGGER_LEVEL)"]
            #[inline(always)]
            pub fn trigger_level(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                TxFifoCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    TxFifoCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Mute functionality:\n\'0\': HW uses TX FIFO data.\n\'1\': HW uses a constant PCM data value of \'0\'. Mute does advance the FIFO read pointer.\n\nNote: HW ensures that mute functionality synchronizes on the first channel of a frame to ensure that either all or none of the frame\'s channels are muted."]
            #[inline(always)]
            pub fn mute(
                self,
            ) -> crate::common::RegisterFieldBool<16, 1, 0, TxFifoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<16,1,0,TxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Freeze functionality:\n\'0\': HW uses TX FIFO data and advances the FIFO read pointer.\n\'1\': HW uses a constant PCM data value of \'0\' or the previous channel PCM data is replayed. Freeze does not advance the FIFO read pointer (the FIFO data is not used).\n\nNote: HW ensures that freeze functionality synchronizes on the first channel of a frame to ensure that PCM data of one channel is not misassigned to another channel. As a result, the freeze functionality can be activated at any time.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn freeze(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, TxFifoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,TxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Activate functionality:\n\'0\': Transmitter off. The FIFO_UNDERFLOW interrupt cause will not be activated.\n\'1\': Transmitter on. The FIFO_UNDERFLOW interrupt may be activated (when an underflow event occurs).\n\nNote: This functionality is intended for startup purposes."]
            #[inline(always)]
            pub fn active(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, TxFifoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,TxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Replay functionality (used when FREEZE is \'1\' or in case of a FIFO underflow event):\n\'0\': HW uses a constant PCM data value of \'0\'.\n\'1\': HW uses the previous PCM data value."]
            #[inline(always)]
            pub fn replay(
                self,
            ) -> crate::common::RegisterFieldBool<19, 1, 0, TxFifoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<19,1,0,TxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for TxFifoCtl {
            #[inline(always)]
            fn default() -> TxFifoCtl {
                <crate::RegValueT<TxFifoCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxFifoStatus_SPEC;
        impl crate::sealed::RegSpec for TxFifoStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "TX FIFO status"]
        pub type TxFifoStatus = crate::RegValueT<TxFifoStatus_SPEC>;

        impl TxFifoStatus {
            #[doc = "Number of used/occupied entries in the TX FIFO. The field value is in the range \\[0, 128\\]. When \'0\', the FIFO is empty. When \'128\', the FIFO is full."]
            #[inline(always)]
            pub fn used(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                TxFifoStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    TxFifoStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "TX FIFO read pointer: FIFO location from which a data is read.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn rd_ptr(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x7f,
                1,
                0,
                u8,
                u8,
                TxFifoStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    TxFifoStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "TX FIFO write pointer: FIFO location at which a new data is written by the hardware.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn wr_ptr(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x7f,
                1,
                0,
                u8,
                u8,
                TxFifoStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    TxFifoStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TxFifoStatus {
            #[inline(always)]
            fn default() -> TxFifoStatus {
                <crate::RegValueT<TxFifoStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct TxFifoWr_SPEC;
        impl crate::sealed::RegSpec for TxFifoWr_SPEC {
            type DataType = u32;
        }

        #[doc = "TX FIFO write"]
        pub type TxFifoWr = crate::RegValueT<TxFifoWr_SPEC>;

        impl TxFifoWr {
            #[doc = "Data (PCM sample) written to the TX FIFO. Writing adds the data to the TX FIFO; i.e. behavior is similar to that of a PUSH operation (TX_FIFO_STATUS.WR_PTR is incremented and TX_FIFO_STATUS.USED is incremented). The write data (DATA) should be right aligned when it is written to the FIFO entry (data\\[31:0\\]):\n- 8 bit, data\\[31:0\\] = DATA\\[7:0\\] << 24.\n- 10 bit, data\\[31:0\\] = DATA\\[9:0\\] << 22.\n- 12 bit, data\\[31:0\\] = DATA\\[11:0\\] << 20.\n- 14 bit, data\\[31:0\\] = DATA\\[13:0\\] << 18.\n- 16 bit, data\\[31:0\\] = DATA\\[15:0\\] << 16.\n- 18 bit, data\\[31:0\\] = DATA\\[17:0\\] << 14.\n- 20 bit, data\\[31:0\\] = DATA\\[19:0\\] << 12.\n- 24 bit, data\\[31:0\\] = DATA\\[23:0\\] << 8.\n- 32 bit, data\\[31:0\\] = DATA\\[31:0\\].\n\nNote: Writing to a full TX FIFO activates INTR.TX_FIFO_OVERFLOW."]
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
                TxFifoWr_SPEC,
                crate::common::W,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    TxFifoWr_SPEC,
                    crate::common::W,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for TxFifoWr {
            #[inline(always)]
            fn default() -> TxFifoWr {
                <crate::RegValueT<TxFifoWr_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrTx_SPEC;
        impl crate::sealed::RegSpec for IntrTx_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt"]
        pub type IntrTx = crate::RegValueT<IntrTx_SPEC>;

        impl IntrTx {
            #[doc = "HW sets this field to \'1\', when a TX trigger is generated."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrTx_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "HW sets this field to \'1\', when writing to a full TX FIFO (TX_FIFO_STATUS.USED is \'128\')."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrTx_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "HW sets this field to \'1\', when reading from an (almost) empty TX FIFO (TX_FIFO_STATUS.USED < \'number of enabled channels per frame\'). This is referred to as an underflow event.\n\nNote: HW ensures that either all or none of the frame\'s channels are transmitted. In a TX FIFO underflow situation, HW replays previous PCM data or uses a constant PCM data value of \'0\'."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrTx_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "HW sets this field to \'1\', when PCM samples are not generated in time for the interface logic (interface underflow). This may be an indication that the IP system frequency is too low wrt. the interface frequency (a SW configuration error). The interface underflow is a non-recoverable error and requires SW disabling of the channel (a SW write to INTR_TX.IF_UNDERFLOW does not resolve the interface underflow). \n\nNote: This functionality is intended for debug purposes."]
            #[inline(always)]
            pub fn if_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrTx_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrTx {
            #[inline(always)]
            fn default() -> IntrTx {
                <crate::RegValueT<IntrTx_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrTxSet_SPEC;
        impl crate::sealed::RegSpec for IntrTxSet_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt set"]
        pub type IntrTxSet = crate::RegValueT<IntrTxSet_SPEC>;

        impl IntrTxSet {
            #[doc = "Write this field with \'1\' to set corresponding INTR_TX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR_TX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR_TX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR_TX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn if_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrTxSet {
            #[inline(always)]
            fn default() -> IntrTxSet {
                <crate::RegValueT<IntrTxSet_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrTxMask_SPEC;
        impl crate::sealed::RegSpec for IntrTxMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt mask"]
        pub type IntrTxMask = crate::RegValueT<IntrTxMask_SPEC>;

        impl IntrTxMask {
            #[doc = "Mask for corresponding field in INTR_TX register."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR_TX register."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR_TX register."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR_TX register."]
            #[inline(always)]
            pub fn if_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrTxMask {
            #[inline(always)]
            fn default() -> IntrTxMask {
                <crate::RegValueT<IntrTxMask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrTxMasked_SPEC;
        impl crate::sealed::RegSpec for IntrTxMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt masked"]
        pub type IntrTxMasked = crate::RegValueT<IntrTxMasked_SPEC>;

        impl IntrTxMasked {
            #[doc = "Logical AND of corresponding INTR_TX and INTR_TX_MASK fields."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR_TX and INTR_TX_MASK fields."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR_TX and INTR_TX_MASK fields."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrTxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR_TX and INTR_TX_MASK fields."]
            #[inline(always)]
            pub fn if_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrTxMasked {
            #[inline(always)]
            fn default() -> IntrTxMasked {
                <crate::RegValueT<IntrTxMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }

    #[doc = "TDM RX structure"]
    #[non_exhaustive]
    pub struct _TdmRxStruct;

    #[doc = "TDM RX structure"]
    pub type TdmRxStruct = &'static _TdmRxStruct;

    unsafe impl ::core::marker::Sync for _TdmRxStruct {}
    impl _TdmRxStruct {
        #[inline(always)]
        pub(crate) const unsafe fn _svd2pac_from_ptr(ptr: *mut u8) -> &'static Self {
            &*(ptr as *const _)
        }

        #[inline(always)]
        pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
            self as *const Self as *mut u8
        }

        #[doc = "RX control"]
        #[inline(always)]
        pub const fn rx_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(0usize),
                )
            }
        }

        #[doc = "RX interface control"]
        #[inline(always)]
        pub const fn rx_if_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxIfCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxIfCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(16usize),
                )
            }
        }

        #[doc = "RX channel control"]
        #[inline(always)]
        pub const fn rx_ch_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxChCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxChCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(20usize),
                )
            }
        }

        #[doc = "RX test control"]
        #[inline(always)]
        pub const fn rx_test_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxTestCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxTestCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(32usize),
                )
            }
        }

        #[doc = "RX route control"]
        #[inline(always)]
        pub const fn rx_route_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxRouteCtl_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxRouteCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(36usize),
                )
            }
        }

        #[doc = "RX FIFO control"]
        #[inline(always)]
        pub const fn rx_fifo_ctl(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxFifoCtl_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxFifoCtl_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(128usize),
                )
            }
        }

        #[doc = "RX FIFO status"]
        #[inline(always)]
        pub const fn rx_fifo_status(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxFifoStatus_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxFifoStatus_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(132usize),
                )
            }
        }

        #[doc = "RX FIFO read"]
        #[inline(always)]
        pub const fn rx_fifo_rd(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxFifoRd_SPEC, crate::common::R> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxFifoRd_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(136usize),
                )
            }
        }

        #[doc = "RX FIFO silent read"]
        #[inline(always)]
        pub const fn rx_fifo_rd_silent(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::RxFifoRdSilent_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::RxFifoRdSilent_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(140usize),
                )
            }
        }

        #[doc = "Interrupt"]
        #[inline(always)]
        pub const fn intr_rx(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::IntrRx_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::IntrRx_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(192usize),
                )
            }
        }

        #[doc = "Interrupt set"]
        #[inline(always)]
        pub const fn intr_rx_set(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::IntrRxSet_SPEC, crate::common::RW> {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::IntrRxSet_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(196usize),
                )
            }
        }

        #[doc = "Interrupt mask"]
        #[inline(always)]
        pub const fn intr_rx_mask(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::IntrRxMask_SPEC, crate::common::RW>
        {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::IntrRxMask_SPEC, crate::common::RW>::from_ptr(
                    self._svd2pac_as_ptr().add(200usize),
                )
            }
        }

        #[doc = "Interrupt masked"]
        #[inline(always)]
        pub const fn intr_rx_masked(
            &self,
        ) -> &'static crate::common::Reg<tdm_rx_struct::IntrRxMasked_SPEC, crate::common::R>
        {
            unsafe {
                crate::common::Reg::<tdm_rx_struct::IntrRxMasked_SPEC, crate::common::R>::from_ptr(
                    self._svd2pac_as_ptr().add(204usize),
                )
            }
        }
    }

    unsafe impl AsPtr for _TdmRxStruct {
        fn as_ptr(&self) -> *mut u8 {
            self._svd2pac_as_ptr()
        }

        #[inline(always)]
        unsafe fn from_ptr(ptr: *mut u8) -> &'static Self {
            Self::_svd2pac_from_ptr(ptr)
        }
    }

    pub mod tdm_rx_struct {
        #[allow(unused_imports)]
        use crate::common::*;
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxCtl_SPEC;
        impl crate::sealed::RegSpec for RxCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "RX control"]
        pub type RxCtl = crate::RegValueT<RxCtl_SPEC>;

        impl RxCtl {
            #[doc = "N/A"]
            #[inline(always)]
            pub fn word_size(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xf,
                1,
                0,
                rx_ctl::WordSize,
                rx_ctl::WordSize,
                RxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xf,
                    1,
                    0,
                    rx_ctl::WordSize,
                    rx_ctl::WordSize,
                    RxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn word_sign_extend(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x1,
                1,
                0,
                rx_ctl::WordSignExtend,
                rx_ctl::WordSignExtend,
                RxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x1,
                    1,
                    0,
                    rx_ctl::WordSignExtend,
                    rx_ctl::WordSignExtend,
                    RxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "N/A"]
            #[inline(always)]
            pub fn format(
                self,
            ) -> crate::common::RegisterField<
                12,
                0x3,
                1,
                0,
                rx_ctl::Format,
                rx_ctl::Format,
                RxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    12,
                    0x3,
                    1,
                    0,
                    rx_ctl::Format,
                    rx_ctl::Format,
                    RxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Master/slave setting:\n\'0\': Slave.\n- Externally driven signas: clock \'tdm_rx_sck_in\' and frame sync \'tdm_rx_fsync_in\'.\n\'1\': Master.\n- Interface clock \'clk_if\' is used to generate receiver \'tdm_rx_sck_out\' and receiver \'tdm_rx_fsync_out\'."]
            #[inline(always)]
            pub fn ms(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x1,
                1,
                0,
                rx_ctl::Ms,
                rx_ctl::Ms,
                RxCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    16,
                    0x1,
                    1,
                    0,
                    rx_ctl::Ms,
                    rx_ctl::Ms,
                    RxCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Receiver (RX) enable:\n\'0\': Disabled. All non-retained MMIO registers (e.g. the RX_FIFO_STATUS and INTR_RX registers) have their fields reset to their default value.\n\'1\': Enabled.\n\nNote: when all transmitters and receivers are disabled, the SRAMs are driven into low power mode, if supported by the SRAM. When exiting such low power mode software needs to allow for a certain power up time before SRAM can be used, i.e. before ACTIVE can be asserted."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterFieldBool<31, 1, 0, RxCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<31,1,0,RxCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RxCtl {
            #[inline(always)]
            fn default() -> RxCtl {
                <crate::RegValueT<RxCtl_SPEC> as RegisterValue<_>>::new(256)
            }
        }
        pub mod rx_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct WordSize_SPEC;
            pub type WordSize = crate::EnumBitfieldStruct<u8, WordSize_SPEC>;
            impl WordSize {
                #[doc = "N/A"]
                pub const SIZE_8: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SIZE_10: Self = Self::new(1);

                #[doc = "N/A"]
                pub const SIZE_12: Self = Self::new(2);

                #[doc = "N/A"]
                pub const SIZE_14: Self = Self::new(3);

                #[doc = "N/A"]
                pub const SIZE_16: Self = Self::new(4);

                #[doc = "N/A"]
                pub const SIZE_18: Self = Self::new(5);

                #[doc = "N/A"]
                pub const SIZE_20: Self = Self::new(6);

                #[doc = "N/A"]
                pub const SIZE_24: Self = Self::new(7);

                #[doc = "N/A"]
                pub const SIZE_32: Self = Self::new(8);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct WordSignExtend_SPEC;
            pub type WordSignExtend = crate::EnumBitfieldStruct<u8, WordSignExtend_SPEC>;
            impl WordSignExtend {
                #[doc = "N/A"]
                pub const ZERO_EXTEND: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SIGN_EXTEND: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Format_SPEC;
            pub type Format = crate::EnumBitfieldStruct<u8, Format_SPEC>;
            impl Format {
                #[doc = "N/A"]
                pub const LEFT_DELAYED: Self = Self::new(0);

                #[doc = "N/A"]
                pub const LEFT: Self = Self::new(1);

                #[doc = "N/A"]
                pub const RIGHT_DELAYED: Self = Self::new(2);

                #[doc = "N/A"]
                pub const RIGHT: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Ms_SPEC;
            pub type Ms = crate::EnumBitfieldStruct<u8, Ms_SPEC>;
            impl Ms {
                #[doc = "N/A"]
                pub const SLAVE: Self = Self::new(0);

                #[doc = "N/A"]
                pub const MASTER: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxIfCtl_SPEC;
        impl crate::sealed::RegSpec for RxIfCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "RX interface control"]
        pub type RxIfCtl = crate::RegValueT<RxIfCtl_SPEC>;

        impl RxIfCtl {
            #[doc = "Interface clock divider (legal range \\[1, 255\\]). The TDM interface \'tdm_rx_sck_out\' output signals is defined as clk_if / (CLOCK_DIV + 1). CLOCK_DIV should be set to an odd value ({1, 3, 5, ..., 255}), to ensure a 50/50 percent duty cycle  clock.\n\nNote: Used in master configuration only.\n\nNote: Due to delays in the IO SubSystem (specifically the IO cells), the maximum TDM interface clock \'tdm_rx_sck_out\' may be restricted. As a result, the maximum bitrate is less than the theoretical maximum (32 channels, 32 bits per channel and a high Fs of e.g. 48 kHz). This restriction is most applicable to the master, receiver configuration."]
            #[inline(always)]
            pub fn clock_div(
                self,
            ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<0,0xff,1,0,u8,u8,RxIfCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Interface clock \'clk_if\' selection:\n\'0\': SRSS clock clk_if_srss\\[0\\].\n\'1\': SRSS clock clk_if_srss\\[1\\].\n\'2\': SRSS clock clk_if_srss\\[2\\].\n\'3\': SRSS clock clk_if_srss\\[3\\].\n\'4\': Master interface clock \'tdm_rx_mck_in\'.\n\'5\'-\'7\': undefined. \n\nNote: the application is always required to program this field to a value different from the default."]
            #[inline(always)]
            pub fn clock_sel(
                self,
            ) -> crate::common::RegisterField<
                8,
                0x7,
                1,
                0,
                rx_if_ctl::ClockSel,
                rx_if_ctl::ClockSel,
                RxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    8,
                    0x7,
                    1,
                    0,
                    rx_if_ctl::ClockSel,
                    rx_if_ctl::ClockSel,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Clock polarity:\n\'0\': Clock signal is used \'as is\'.\n\'1\': Clock signal is inverted.\n\nNote: Used in BOTH master and slave configurations."]
            #[inline(always)]
            pub fn sck_polarity(
                self,
            ) -> crate::common::RegisterFieldBool<12, 1, 0, RxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<12,1,0,RxIfCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Channel synchronization polarity:\n\'0\': Channel synchronization signal is used \'as is\'.\n\'1\': Channel synchronization signal is inverted.\n\nNote: Used in BOTH master and slave configurations."]
            #[inline(always)]
            pub fn fsync_polarity(
                self,
            ) -> crate::common::RegisterFieldBool<13, 1, 0, RxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<13,1,0,RxIfCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Interface late sample sample delay:\nSlave configuration (RX_CTL.MS is \'0\').\n\'0\': Sample PCM bit value on rising edge (SCK_POLARITY is \'0\') or falling edge (SCK_POLARITY is \'1\') of receiver \'rx_sck_in\'.\n\'1\': Sample PCM bit value on falling edge  (SCK_POLARITY is \'0\') or rising edge (SCK_POLARITY is \'1\') of receiver \'rx_sck_in\' (half a cycle delay).\n\nMaster configuration (RX_CTL.MS is \'1\').\n\'0\': Sample PCM bit value on rising edge (SCK_POLARITY is \'0\') or falling edge (SCK_POLARITY is \'1\') of receiver \'rx_sck_out\'.\n\'1\': Sample PCM bit value on falling edge  (SCK_POLARITY is \'0\') or rising edge (SCK_POLARITY is \'1\') of receiver \'rx_sck_out\' (half a cycle delay).\n\nNote: This field can be set to \'1\' when the roundtrip delay is large (typically) in a master receiver configuration."]
            #[inline(always)]
            pub fn late_sample(
                self,
            ) -> crate::common::RegisterField<
                14,
                0x1,
                1,
                0,
                rx_if_ctl::LateSample,
                rx_if_ctl::LateSample,
                RxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    14,
                    0x1,
                    1,
                    0,
                    rx_if_ctl::LateSample,
                    rx_if_ctl::LateSample,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Channel synchronization pulse format:\n\'0\': Duration of a single bit period.\n\'1\': Duration of the first channel."]
            #[inline(always)]
            pub fn fsync_format(
                self,
            ) -> crate::common::RegisterField<
                15,
                0x1,
                1,
                0,
                rx_if_ctl::FsyncFormat,
                rx_if_ctl::FsyncFormat,
                RxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    15,
                    0x1,
                    1,
                    0,
                    rx_if_ctl::FsyncFormat,
                    rx_if_ctl::FsyncFormat,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Number of channels in the frame:\n\'0\': Undefined/illegal.\n\'1\': 2 channels.\n\'2\': 3 channels.\n...\n\'31\': 32 channels.\n\nNote: the field value chould be less than CH_NR (the number of support channels).\n\nNote: the RX_CH_CTL.CH_EN fields can be used to enable/disable indvidual channels."]
            #[inline(always)]
            pub fn ch_nr(
                self,
            ) -> crate::common::RegisterField<16, 0x1f, 1, 0, u8, u8, RxIfCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterField::<
                    16,
                    0x1f,
                    1,
                    0,
                    u8,
                    u8,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Channel size:\n\'0\'-\'2\': Undefined/illegal.\n\'3\': 4 bits.\n...\n\'31\': 32 bits.\n\nNote: if RX_CTL.WORD_SIZE is greater than CH_SIZE, the lesser significant bits of the word are filled with \'0\'s."]
            #[inline(always)]
            pub fn ch_size(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x1f,
                1,
                0,
                rx_if_ctl::ChSize,
                rx_if_ctl::ChSize,
                RxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    24,
                    0x1f,
                    1,
                    0,
                    rx_if_ctl::ChSize,
                    rx_if_ctl::ChSize,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Extra delay (in \'rx_sck_out\' cycles) for capturing \'tdm_rx_sd_in\':\n\'0\': no extra delay\n\'1\': 1 cycle extra delay\n\'2\': 2 cycles extra delay\n\'3\': 3 cycles extra delay\n\nNote: the value of this field pushes further out the capturing edges used by the receiver to sample \'tdm_rx_sd_in\'. This function is intended to support very large round-trip delays in a master receiver configuration, where the delay at the receiver between \'tdm_rx_fsync_out\' and the arrival of the first bit on \'tdm_rx_sd_in\' is multiple clock cycles."]
            #[inline(always)]
            pub fn late_capture(
                self,
            ) -> crate::common::RegisterField<
                29,
                0x3,
                1,
                0,
                rx_if_ctl::LateCapture,
                rx_if_ctl::LateCapture,
                RxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    29,
                    0x3,
                    1,
                    0,
                    rx_if_ctl::LateCapture,
                    rx_if_ctl::LateCapture,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "I2S mode setting:\n\'0\': TDM mode.\n\'1\': I2S mode."]
            #[inline(always)]
            pub fn i2s_mode(
                self,
            ) -> crate::common::RegisterField<
                31,
                0x1,
                1,
                0,
                rx_if_ctl::I2SMode,
                rx_if_ctl::I2SMode,
                RxIfCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    31,
                    0x1,
                    1,
                    0,
                    rx_if_ctl::I2SMode,
                    rx_if_ctl::I2SMode,
                    RxIfCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxIfCtl {
            #[inline(always)]
            fn default() -> RxIfCtl {
                <crate::RegValueT<RxIfCtl_SPEC> as RegisterValue<_>>::new(520193799)
            }
        }
        pub mod rx_if_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ClockSel_SPEC;
            pub type ClockSel = crate::EnumBitfieldStruct<u8, ClockSel_SPEC>;
            impl ClockSel {
                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_0: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_1: Self = Self::new(1);

                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_2: Self = Self::new(2);

                #[doc = "N/A"]
                pub const SEL_SRSS_CLOCK_3: Self = Self::new(3);

                #[doc = "N/A"]
                pub const SEL_TDM_RX_MCK_IN: Self = Self::new(4);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct LateSample_SPEC;
            pub type LateSample = crate::EnumBitfieldStruct<u8, LateSample_SPEC>;
            impl LateSample {
                #[doc = "N/A"]
                pub const RISING: Self = Self::new(0);

                #[doc = "N/A"]
                pub const FALLING: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct FsyncFormat_SPEC;
            pub type FsyncFormat = crate::EnumBitfieldStruct<u8, FsyncFormat_SPEC>;
            impl FsyncFormat {
                #[doc = "N/A"]
                pub const BIT_PERIOD: Self = Self::new(0);

                #[doc = "N/A"]
                pub const CH_PERIOD: Self = Self::new(1);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct ChSize_SPEC;
            pub type ChSize = crate::EnumBitfieldStruct<u8, ChSize_SPEC>;
            impl ChSize {
                #[doc = "N/A"]
                pub const SIZE_1: Self = Self::new(0);

                #[doc = "N/A"]
                pub const SIZE_2: Self = Self::new(1);

                #[doc = "N/A"]
                pub const SIZE_32: Self = Self::new(31);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct LateCapture_SPEC;
            pub type LateCapture = crate::EnumBitfieldStruct<u8, LateCapture_SPEC>;
            impl LateCapture {
                #[doc = "N/A"]
                pub const EXTRA_DELAY_0: Self = Self::new(0);

                #[doc = "N/A"]
                pub const EXTRA_DELAY_1: Self = Self::new(1);

                #[doc = "N/A"]
                pub const EXTRA_DELAY_2: Self = Self::new(2);

                #[doc = "N/A"]
                pub const EXTRA_DELAY_3: Self = Self::new(3);
            }
            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct I2SMode_SPEC;
            pub type I2SMode = crate::EnumBitfieldStruct<u8, I2SMode_SPEC>;
            impl I2SMode {
                #[doc = "N/A"]
                pub const TDM: Self = Self::new(0);

                #[doc = "N/A"]
                pub const I_2_S: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxChCtl_SPEC;
        impl crate::sealed::RegSpec for RxChCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "RX channel control"]
        pub type RxChCtl = crate::RegValueT<RxChCtl_SPEC>;

        impl RxChCtl {
            #[doc = "Channel enables: channel i is controlled by CH_EN\\[i\\].\n\'0\': Disabled. The RX FIFO does not consume channel i words and the received channel i words on the interface are discarded.\n\'1\': Enabled..\n\nNote: Only bit 0 through RX_IF_CTL.CH_NR may be set to \'1\'; i.e. only channels that are present in the frame can be enabled."]
            #[inline(always)]
            pub fn ch_en(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xffffffff,
                1,
                0,
                u32,
                u32,
                RxChCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RxChCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxChCtl {
            #[inline(always)]
            fn default() -> RxChCtl {
                <crate::RegValueT<RxChCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxTestCtl_SPEC;
        impl crate::sealed::RegSpec for RxTestCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "RX test control"]
        pub type RxTestCtl = crate::RegValueT<RxTestCtl_SPEC>;

        impl RxTestCtl {
            #[doc = "Test mode enable.\n\'0\': Disabled. Functional mode.\n- Receiver rx_sck_in = IOSS tdm_rx_sck_in.\n- Receiver rx_fsync_in = IOSS tdm_rx_fsync_in.\n- Receiver rx_sd_in = IOSS tdm_rx_sd_in.\n\'1\': Enabled. Test mode (intended to be used with (master transmitter, slave receiver) configuration).\n- Receiver rx_sck_in = Transmitter tdm_tx_sck_out.\n- Receiver rx_fsync_in = Transmitter tdm_tx_fsync_out.\n- Receiver rx_sd_in = Transmitter tdm_tx_sd_out.\n\nNote: TX_TEST_CTL.ENABLED and RX_TEST_CTL.ENABLED should not be set to \'1\' simultaneously."]
            #[inline(always)]
            pub fn enabled(
                self,
            ) -> crate::common::RegisterField<
                31,
                0x1,
                1,
                0,
                rx_test_ctl::Enabled,
                rx_test_ctl::Enabled,
                RxTestCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    31,
                    0x1,
                    1,
                    0,
                    rx_test_ctl::Enabled,
                    rx_test_ctl::Enabled,
                    RxTestCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxTestCtl {
            #[inline(always)]
            fn default() -> RxTestCtl {
                <crate::RegValueT<RxTestCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod rx_test_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Enabled_SPEC;
            pub type Enabled = crate::EnumBitfieldStruct<u8, Enabled_SPEC>;
            impl Enabled {
                #[doc = "N/A"]
                pub const FUNCTIONAL: Self = Self::new(0);

                #[doc = "N/A"]
                pub const TEST: Self = Self::new(1);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxRouteCtl_SPEC;
        impl crate::sealed::RegSpec for RxRouteCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "RX route control"]
        pub type RxRouteCtl = crate::RegValueT<RxRouteCtl_SPEC>;

        impl RxRouteCtl {
            #[doc = "Controls routing to the RX slave signalling inputs (FSYNC/SCK):\n\'0\': RX slave signaling indipendent from TX signaling:\n- Receiver rx_sck_in = IOSS tdm_rx_sck_in\n- Receiver rx_fsync_in = IOSS tdm_rx_fsync_in\n\'1\': RX slave signalling inputs driven by TX Slave:\n- Receiver rx_sck_in = IOSS tdm_tx_sck_in\n- Receiver rx_fsync_in = IOSS tdm_tx_fsync_in\n\'2\': RX slave signalling inputs driven by TX Master:\n- Receiver rx_sck_in = transmitter tdm_tx_sck_out\n- Receiver rx_fsync_in = transmitter tdm_tx_fsync_out\n\nNote: MODE=0 is the default behaviour. MODE=1 or 2 is intended to allow the RX slave to share the same signaling used by the TX. This feature can be used to reduce the number of IO pins necessary to connect to an external codec supporting common TX/RX signaling. \n\nNote: when MODE=1 or 2, TX_TEST_CTL.ENABLED and RX_TEST_CTL.ENABLED should not be set to \'1\'."]
            #[inline(always)]
            pub fn mode(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x3,
                1,
                0,
                rx_route_ctl::Mode,
                rx_route_ctl::Mode,
                RxRouteCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x3,
                    1,
                    0,
                    rx_route_ctl::Mode,
                    rx_route_ctl::Mode,
                    RxRouteCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxRouteCtl {
            #[inline(always)]
            fn default() -> RxRouteCtl {
                <crate::RegValueT<RxRouteCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }
        pub mod rx_route_ctl {

            #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
            pub struct Mode_SPEC;
            pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
            impl Mode {
                #[doc = "N/A"]
                pub const RX_IN_DRIVEN_BY_IOSS_RX_IN: Self = Self::new(0);

                #[doc = "N/A"]
                pub const RX_IN_DRIVEN_BY_IOSS_TX_IN: Self = Self::new(1);

                #[doc = "N/A"]
                pub const RX_IN_DRIVEN_BY_TX_OUT: Self = Self::new(2);
            }
        }
        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxFifoCtl_SPEC;
        impl crate::sealed::RegSpec for RxFifoCtl_SPEC {
            type DataType = u32;
        }

        #[doc = "RX FIFO control"]
        pub type RxFifoCtl = crate::RegValueT<RxFifoCtl_SPEC>;

        impl RxFifoCtl {
            #[doc = "Trigger level. When the RX FIFO has more entries than the number of this field, a receiver trigger event is generated:\n- INTR_RX.FIFO_TRIGGER = (# FIFO entries > TRIGGER_LEVEL)"]
            #[inline(always)]
            pub fn trigger_level(
                self,
            ) -> crate::common::RegisterField<
                0,
                0x7f,
                1,
                0,
                u8,
                u8,
                RxFifoCtl_SPEC,
                crate::common::RW,
            > {
                crate::common::RegisterField::<
                    0,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    RxFifoCtl_SPEC,
                    crate::common::RW,
                >::from_register(self, 0)
            }

            #[doc = "Freeze functionality:\n\'0\': HW writes to the RX FIFO and advances the FIFO write pointer.\n\'1\': HW writes from the RX FIFO have no effect: freeze will not advance the FIFO write pointer.\n\nNote: HW ensures that freeze functionality synchronizes on the first channel of a frame to ensure that PCM data of one channel is not misassigned to another channel. As a result, the freeze functionality can be activated at any time.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn freeze(
                self,
            ) -> crate::common::RegisterFieldBool<17, 1, 0, RxFifoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<17,1,0,RxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Activate functionality:\n\'0\': Receiver off. The FIFO_OVERFLOW interrupt cause will not be activated.\n\'1\': Receiver on. The FIFO_OVERFLOW interrupt may be activated (when an overflow event occurs).\n\nNote: This functionality is intended for stopping purposes."]
            #[inline(always)]
            pub fn active(
                self,
            ) -> crate::common::RegisterFieldBool<18, 1, 0, RxFifoCtl_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<18,1,0,RxFifoCtl_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for RxFifoCtl {
            #[inline(always)]
            fn default() -> RxFifoCtl {
                <crate::RegValueT<RxFifoCtl_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxFifoStatus_SPEC;
        impl crate::sealed::RegSpec for RxFifoStatus_SPEC {
            type DataType = u32;
        }

        #[doc = "RX FIFO status"]
        pub type RxFifoStatus = crate::RegValueT<RxFifoStatus_SPEC>;

        impl RxFifoStatus {
            #[doc = "Number of used/occupied entries in the RX FIFO. The field value is in the range \\[0, 128\\]. When \'0\', the FIFO is empty. When \'128\', the FIFO is full."]
            #[inline(always)]
            pub fn used(
                self,
            ) -> crate::common::RegisterField<
                0,
                0xff,
                1,
                0,
                u8,
                u8,
                RxFifoStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xff,
                    1,
                    0,
                    u8,
                    u8,
                    RxFifoStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "RX FIFO read pointer: FIFO location from which a data is read.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn rd_ptr(
                self,
            ) -> crate::common::RegisterField<
                16,
                0x7f,
                1,
                0,
                u8,
                u8,
                RxFifoStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    16,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    RxFifoStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }

            #[doc = "RX FIFO write pointer: FIFO location at which a new data is written by the hardware.\n\nNote: This functionality is intended for debugging purposes."]
            #[inline(always)]
            pub fn wr_ptr(
                self,
            ) -> crate::common::RegisterField<
                24,
                0x7f,
                1,
                0,
                u8,
                u8,
                RxFifoStatus_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    24,
                    0x7f,
                    1,
                    0,
                    u8,
                    u8,
                    RxFifoStatus_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxFifoStatus {
            #[inline(always)]
            fn default() -> RxFifoStatus {
                <crate::RegValueT<RxFifoStatus_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxFifoRd_SPEC;
        impl crate::sealed::RegSpec for RxFifoRd_SPEC {
            type DataType = u32;
        }

        #[doc = "RX FIFO read"]
        pub type RxFifoRd = crate::RegValueT<RxFifoRd_SPEC>;

        impl RxFifoRd {
            #[doc = "Data (PCM sample) read from the RX FIFO. Reading removes the data from the RX FIFO; i.e. behavior is similar to that of a POP operation (RX_FIFO_STATUS.RD_PTR is incremented and RX_FIFO_STATUS.USED is decremented). The read data (DATA) is right aligned (unused bit positions follow the specified sign extension per RX_CTL.WORD_SIGN_EXTEND) when it is read from the FIFO entry (data\\[31:0\\]):\n- 8 bit, DATA\\[7:0\\] = data\\[31:24\\].\n- 10 bit, DATA\\[9:0\\] = data\\[31:22\\].\n- 12 bit, DATA\\[11:0\\] = data\\[31:20\\].\n- 14 bit, DATA\\[13:0\\] = data\\[31:18\\].\n- 16 bit, DATA\\[15:0\\] = data\\[31:16\\].\n- 18 bit, DATA\\[17:0\\] = data\\[31:14\\].\n- 20 bit, DATA\\[19:0\\] = data\\[31:12\\].\n- 24 bit, DATA\\[23:0\\] = data\\[31:8\\].\n- 32 bit, DATA\\[31:0\\] = data\\[31:0\\].\n\nNote: Reading from an empty RX FIFO activates INTR_RX.FIFO_UNDERFLOW."]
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
                RxFifoRd_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RxFifoRd_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxFifoRd {
            #[inline(always)]
            fn default() -> RxFifoRd {
                <crate::RegValueT<RxFifoRd_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct RxFifoRdSilent_SPEC;
        impl crate::sealed::RegSpec for RxFifoRdSilent_SPEC {
            type DataType = u32;
        }

        #[doc = "RX FIFO silent read"]
        pub type RxFifoRdSilent = crate::RegValueT<RxFifoRdSilent_SPEC>;

        impl RxFifoRdSilent {
            #[doc = "N/A"]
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
                RxFifoRdSilent_SPEC,
                crate::common::R,
            > {
                crate::common::RegisterField::<
                    0,
                    0xffffffff,
                    1,
                    0,
                    u32,
                    u32,
                    RxFifoRdSilent_SPEC,
                    crate::common::R,
                >::from_register(self, 0)
            }
        }
        impl ::core::default::Default for RxFifoRdSilent {
            #[inline(always)]
            fn default() -> RxFifoRdSilent {
                <crate::RegValueT<RxFifoRdSilent_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrRx_SPEC;
        impl crate::sealed::RegSpec for IntrRx_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt"]
        pub type IntrRx = crate::RegValueT<IntrRx_SPEC>;

        impl IntrRx {
            #[doc = "HW sets this field to \'1\', when a RX trigger is generated."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "HW sets this field to \'1\', when writing to a (almost) full RX FIFO (128 -RX_FIFO_STATUS.USED < \'number of enabled channels per frame\'). This is referred to as an overflow event.\n\nNote: HW ensures that either all or none of the frame\'s channels are received. In a RX FIFO overflow situation, HW discards received PCM data values."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "HW sets this field to \'1\', when reading from an empty RX FIFO (RX_FIFO_STATUS.USED is \'0\')."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "HW sets this field to \'1\', when PCM samples are generated too fast by the interface logic (interface overflow). This may be an indication that the IP system frequency is too low wrt. the interface frequency (a SW configuration error). The interface overflow is a non-recoverable error and requires SW disabling of the channel (a SW write to INTR_RX.IF_OVERFLOW does not resolve the interface underflow).\n\nNote: This functionality is intended for debug purposes."]
            #[inline(always)]
            pub fn if_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRx_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrRx_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrRx {
            #[inline(always)]
            fn default() -> IntrRx {
                <crate::RegValueT<IntrRx_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrRxSet_SPEC;
        impl crate::sealed::RegSpec for IntrRxSet_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt set"]
        pub type IntrRxSet = crate::RegValueT<IntrRxSet_SPEC>;

        impl IntrRxSet {
            #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Write this field with \'1\' to set corresponding INTR_RX field (a write of \'0\' has no effect)."]
            #[inline(always)]
            pub fn if_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxSet_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrRxSet {
            #[inline(always)]
            fn default() -> IntrRxSet {
                <crate::RegValueT<IntrRxSet_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrRxMask_SPEC;
        impl crate::sealed::RegSpec for IntrRxMask_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt mask"]
        pub type IntrRxMask = crate::RegValueT<IntrRxMask_SPEC>;

        impl IntrRxMask {
            #[doc = "Mask for corresponding field in INTR_RX register."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR_RX register."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR_RX register."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
            }

            #[doc = "Mask for corresponding field in INTR_RX register."]
            #[inline(always)]
            pub fn if_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxMask_SPEC, crate::common::RW>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrRxMask {
            #[inline(always)]
            fn default() -> IntrRxMask {
                <crate::RegValueT<IntrRxMask_SPEC> as RegisterValue<_>>::new(0)
            }
        }

        #[doc(hidden)]
        #[derive(Copy, Clone, Eq, PartialEq)]
        pub struct IntrRxMasked_SPEC;
        impl crate::sealed::RegSpec for IntrRxMasked_SPEC {
            type DataType = u32;
        }

        #[doc = "Interrupt masked"]
        pub type IntrRxMasked = crate::RegValueT<IntrRxMasked_SPEC>;

        impl IntrRxMasked {
            #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
            #[inline(always)]
            pub fn fifo_trigger(
                self,
            ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<0,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
            #[inline(always)]
            pub fn fifo_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrRxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<1,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
            #[inline(always)]
            pub fn fifo_underflow(
                self,
            ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<2,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
            }

            #[doc = "Logical AND of corresponding INTR_RX and INTR_RX_MASK fields."]
            #[inline(always)]
            pub fn if_overflow(
                self,
            ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxMasked_SPEC, crate::common::R>
            {
                crate::common::RegisterFieldBool::<8,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
            }
        }
        impl ::core::default::Default for IntrRxMasked {
            #[inline(always)]
            fn default() -> IntrRxMasked {
                <crate::RegValueT<IntrRxMasked_SPEC> as RegisterValue<_>>::new(0)
            }
        }
    }
}
