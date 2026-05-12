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
#[doc = r"Serial Communications Block (SPI/UART/I2C)"]
unsafe impl ::core::marker::Send for super::Scb {}
unsafe impl ::core::marker::Sync for super::Scb {}
impl super::Scb {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Generic control"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &'static crate::common::Reg<self::Ctrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "Generic status"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "Command/response control"]
    #[inline(always)]
    pub const fn cmd_resp_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::CmdRespCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CmdRespCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "Command/response status"]
    #[inline(always)]
    pub const fn cmd_resp_status(
        &self,
    ) -> &'static crate::common::Reg<self::CmdRespStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::CmdRespStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "SPI control"]
    #[inline(always)]
    pub const fn spi_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SpiCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpiCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(32usize),
            )
        }
    }

    #[doc = "SPI status"]
    #[inline(always)]
    pub const fn spi_status(
        &self,
    ) -> &'static crate::common::Reg<self::SpiStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SpiStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(36usize),
            )
        }
    }

    #[doc = "SPI transmitter control"]
    #[inline(always)]
    pub const fn spi_tx_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SpiTxCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpiTxCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(40usize),
            )
        }
    }

    #[doc = "SPI receiver control"]
    #[inline(always)]
    pub const fn spi_rx_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::SpiRxCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpiRxCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(44usize),
            )
        }
    }

    #[doc = "UART control"]
    #[inline(always)]
    pub const fn uart_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::UartCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UartCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(64usize),
            )
        }
    }

    #[doc = "UART transmitter control"]
    #[inline(always)]
    pub const fn uart_tx_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::UartTxCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UartTxCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(68usize),
            )
        }
    }

    #[doc = "UART receiver control"]
    #[inline(always)]
    pub const fn uart_rx_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::UartRxCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UartRxCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(72usize),
            )
        }
    }

    #[doc = "UART receiver status"]
    #[inline(always)]
    pub const fn uart_rx_status(
        &self,
    ) -> &'static crate::common::Reg<self::UartRxStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::UartRxStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(76usize),
            )
        }
    }

    #[doc = "UART flow control"]
    #[inline(always)]
    pub const fn uart_flow_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::UartFlowCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UartFlowCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(80usize),
            )
        }
    }

    #[doc = "I2C control"]
    #[inline(always)]
    pub const fn i2c_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::I2CCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::I2CCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(96usize),
            )
        }
    }

    #[doc = "I2C status"]
    #[inline(always)]
    pub const fn i2c_status(
        &self,
    ) -> &'static crate::common::Reg<self::I2CStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::I2CStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(100usize),
            )
        }
    }

    #[doc = "I2C master command"]
    #[inline(always)]
    pub const fn i2c_m_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::I2CMCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::I2CMCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(104usize),
            )
        }
    }

    #[doc = "I2C slave command"]
    #[inline(always)]
    pub const fn i2c_s_cmd(
        &self,
    ) -> &'static crate::common::Reg<self::I2CSCmd_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::I2CSCmd_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(108usize),
            )
        }
    }

    #[doc = "I2C configuration"]
    #[inline(always)]
    pub const fn i2c_cfg(
        &self,
    ) -> &'static crate::common::Reg<self::I2CCfg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::I2CCfg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(112usize),
            )
        }
    }

    #[doc = "I2C stretch control"]
    #[inline(always)]
    pub const fn i2c_stretch_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::I2CStretchCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::I2CStretchCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(116usize),
            )
        }
    }

    #[doc = "I2C stretch status"]
    #[inline(always)]
    pub const fn i2c_stretch_status(
        &self,
    ) -> &'static crate::common::Reg<self::I2CStretchStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::I2CStretchStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(120usize),
            )
        }
    }

    #[doc = "I2C control for High-Speed mode"]
    #[inline(always)]
    pub const fn i2c_ctrl_hs(
        &self,
    ) -> &'static crate::common::Reg<self::I2CCtrlHs_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::I2CCtrlHs_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(128usize),
            )
        }
    }

    #[doc = "Transmitter control"]
    #[inline(always)]
    pub const fn tx_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::TxCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "Transmitter FIFO control"]
    #[inline(always)]
    pub const fn tx_fifo_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::TxFifoCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxFifoCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(516usize),
            )
        }
    }

    #[doc = "Transmitter FIFO status"]
    #[inline(always)]
    pub const fn tx_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<self::TxFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TxFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(520usize),
            )
        }
    }

    #[doc = "Transmitter FIFO write"]
    #[inline(always)]
    pub const fn tx_fifo_wr(
        &self,
    ) -> &'static crate::common::Reg<self::TxFifoWr_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::TxFifoWr_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(576usize),
            )
        }
    }

    #[doc = "Receiver control"]
    #[inline(always)]
    pub const fn rx_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::RxCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RxCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(768usize),
            )
        }
    }

    #[doc = "Receiver FIFO control"]
    #[inline(always)]
    pub const fn rx_fifo_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::RxFifoCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RxFifoCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(772usize),
            )
        }
    }

    #[doc = "Receiver FIFO status"]
    #[inline(always)]
    pub const fn rx_fifo_status(
        &self,
    ) -> &'static crate::common::Reg<self::RxFifoStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxFifoStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(776usize),
            )
        }
    }

    #[doc = "Slave address and mask"]
    #[inline(always)]
    pub const fn rx_match(
        &self,
    ) -> &'static crate::common::Reg<self::RxMatch_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RxMatch_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(784usize),
            )
        }
    }

    #[doc = "Receiver FIFO read"]
    #[inline(always)]
    pub const fn rx_fifo_rd(
        &self,
    ) -> &'static crate::common::Reg<self::RxFifoRd_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxFifoRd_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(832usize),
            )
        }
    }

    #[doc = "Receiver FIFO read silent"]
    #[inline(always)]
    pub const fn rx_fifo_rd_silent(
        &self,
    ) -> &'static crate::common::Reg<self::RxFifoRdSilent_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxFifoRdSilent_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(836usize),
            )
        }
    }

    #[doc = "Active clocked interrupt signal"]
    #[inline(always)]
    pub const fn intr_cause(
        &self,
    ) -> &'static crate::common::Reg<self::IntrCause_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrCause_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(3584usize),
            )
        }
    }

    #[doc = "Externally clocked I2C interrupt request"]
    #[inline(always)]
    pub const fn intr_i2c_ec(
        &self,
    ) -> &'static crate::common::Reg<self::IntrI2CEc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrI2CEc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3712usize),
            )
        }
    }

    #[doc = "Externally clocked I2C interrupt mask"]
    #[inline(always)]
    pub const fn intr_i2c_ec_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrI2CEcMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrI2CEcMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3720usize),
            )
        }
    }

    #[doc = "Externally clocked I2C interrupt masked"]
    #[inline(always)]
    pub const fn intr_i2c_ec_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrI2CEcMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrI2CEcMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(3724usize),
            )
        }
    }

    #[doc = "Externally clocked SPI interrupt request"]
    #[inline(always)]
    pub const fn intr_spi_ec(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSpiEc_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSpiEc_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3776usize),
            )
        }
    }

    #[doc = "Externally clocked SPI interrupt mask"]
    #[inline(always)]
    pub const fn intr_spi_ec_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSpiEcMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSpiEcMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3784usize),
            )
        }
    }

    #[doc = "Externally clocked SPI interrupt masked"]
    #[inline(always)]
    pub const fn intr_spi_ec_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSpiEcMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrSpiEcMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(3788usize),
            )
        }
    }

    #[doc = "Master interrupt request"]
    #[inline(always)]
    pub const fn intr_m(&self) -> &'static crate::common::Reg<self::IntrM_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrM_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3840usize),
            )
        }
    }

    #[doc = "Master interrupt set request"]
    #[inline(always)]
    pub const fn intr_m_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3844usize),
            )
        }
    }

    #[doc = "Master interrupt mask"]
    #[inline(always)]
    pub const fn intr_m_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrMMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3848usize),
            )
        }
    }

    #[doc = "Master interrupt masked request"]
    #[inline(always)]
    pub const fn intr_m_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrMMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrMMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(3852usize),
            )
        }
    }

    #[doc = "Slave interrupt request"]
    #[inline(always)]
    pub const fn intr_s(&self) -> &'static crate::common::Reg<self::IntrS_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrS_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3904usize),
            )
        }
    }

    #[doc = "Slave interrupt set request"]
    #[inline(always)]
    pub const fn intr_s_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3908usize),
            )
        }
    }

    #[doc = "Slave interrupt mask"]
    #[inline(always)]
    pub const fn intr_s_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrSMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3912usize),
            )
        }
    }

    #[doc = "Slave interrupt masked request"]
    #[inline(always)]
    pub const fn intr_s_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrSMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrSMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(3916usize),
            )
        }
    }

    #[doc = "Transmitter interrupt request"]
    #[inline(always)]
    pub const fn intr_tx(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTx_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrTx_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3968usize),
            )
        }
    }

    #[doc = "Transmitter interrupt set request"]
    #[inline(always)]
    pub const fn intr_tx_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTxSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrTxSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3972usize),
            )
        }
    }

    #[doc = "Transmitter interrupt mask"]
    #[inline(always)]
    pub const fn intr_tx_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTxMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrTxMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(3976usize),
            )
        }
    }

    #[doc = "Transmitter interrupt masked request"]
    #[inline(always)]
    pub const fn intr_tx_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrTxMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrTxMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(3980usize),
            )
        }
    }

    #[doc = "Receiver interrupt request"]
    #[inline(always)]
    pub const fn intr_rx(
        &self,
    ) -> &'static crate::common::Reg<self::IntrRx_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrRx_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4032usize),
            )
        }
    }

    #[doc = "Receiver interrupt set request"]
    #[inline(always)]
    pub const fn intr_rx_set(
        &self,
    ) -> &'static crate::common::Reg<self::IntrRxSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrRxSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4036usize),
            )
        }
    }

    #[doc = "Receiver interrupt mask"]
    #[inline(always)]
    pub const fn intr_rx_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntrRxMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntrRxMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4040usize),
            )
        }
    }

    #[doc = "Receiver interrupt masked request"]
    #[inline(always)]
    pub const fn intr_rx_masked(
        &self,
    ) -> &'static crate::common::Reg<self::IntrRxMasked_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntrRxMasked_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4044usize),
            )
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl_SPEC;
impl crate::sealed::RegSpec for Ctrl_SPEC {
    type DataType = u32;
}

#[doc = "Generic control"]
pub type Ctrl = crate::RegValueT<Ctrl_SPEC>;

impl Ctrl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn ovs(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Ctrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This field specifies the clocking for the address matching (I2C) or slave selection detection logic (SPI)\n\'0\': Internally clocked mode \n\'1\': Externally clocked mode \n\nIn internally clocked mode, the serial interface protocols run off the SCB clock. In externally clocked mode, the serial interface protocols run off the clock as provided by the serial interface.\n\nThe clocking for the rest of the logic is determined by CTRL.EC_OP_MODE.\n\nExternally clocked mode is only used for synchronous serial interface protocols (SPI and I2C) in slave mode. In SPI mode, only Motorola submode (all Motorola modes: 0, 1, 2, 3) is supported.\n\nIn UART mode this field should be \'0\'."]
    #[inline(always)]
    pub fn ec_am_mode(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This field specifies the clocking for the SCB block\n\'0\': Internally clocked mode \n\'1\': externally clocked mode\n In internally clocked mode, the serial interface protocols run off the SCB clock. In externally clocked mode, the serial interface protocols run off the clock as provided by the serial interface. \n\nExternally clocked operation mode is only used for synchronous serial interface protocols (SPI and I2C) in slave mode AND EZ mode. In SPI mode, only Motorola submode (all Motorola modes: 0, 1, 2, 3) is supported. The maximum SPI slave, EZ mode bitrate is 48 Mbps (transmission and IO delays outside the IP will degrade the effective bitrate).\n\nIn UART mode this field should be \'0\'."]
    #[inline(always)]
    pub fn ec_op_mode(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Non EZ mode (\'0\') or EZ mode (\'1\').\nIn EZ mode, a meta protocol is applied to the serial interface protocol. This meta protocol adds meaning to the data frames transferred by the serial interface protocol: a data frame can represent a memory address, a write memory data element or a read memory data element. EZ mode is only used for synchronous serial interface protocols: SPI and I2C. In SPI mode, only Motorola submode (all Motorola modes: 0, 1, 2, 3) is supported and the transmitter should use continuous data frames; i.e. data frames not separated by slave deselection. This mode is only applicable to slave functionality. In EZ mode, the slave can read from and write to an addressable memory structure of 32 bytes. In EZ mode, data frames should 8-bit in size and should be transmitted and received with the Most Significant Bit (MSB) first.\n\nIn UART mode this field should be \'0\'."]
    #[inline(always)]
    pub fn ez_mode(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn cmd_resp_mode(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Determines the number of bits per FIFO data element, depending on physical SRAM cell data width."]
    #[inline(always)]
    pub fn mem_width(
        self,
    ) -> crate::common::RegisterField<
        14,
        0x3,
        1,
        0,
        ctrl::MemWidth,
        ctrl::MemWidth,
        Ctrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            14,
            0x3,
            1,
            0,
            ctrl::MemWidth,
            ctrl::MemWidth,
            Ctrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Determines whether a received matching address is accepted in the RX FIFO (\'1\') or not (\'0\').\n\nIn I2C mode, this field is used to allow the slave to put the received slave address or general call address in the RX FIFO. Note that a received matching address is put in the RX FIFO when this bit is \'1\' for both I2C read and write transfers.\n\nIn multi-processor UART receiver mode, this field is used to allow the receiver to put the received address in the RX FIFO. Note: non-matching addresses are never put in the RX FIFO."]
    #[inline(always)]
    pub fn addr_accept(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Only used in externally clocked mode. If the externally clocked logic and the internal CPU accesses to EZ memory coincide/collide, this bit determines whether the CPU access should block and result in bus wait states (\'BLOCK is 1\') or not (BLOCK is \'0\'). IF BLOCK is \'0\' and the accesses collide, CPU read operations return 0xffff:ffff and CPU write operations are ignored. Colliding accesses are registered as interrupt causes: INTR_TX.BLOCKED and INTR_RX.BLOCKED."]
    #[inline(always)]
    pub fn block(self) -> crate::common::RegisterFieldBool<17, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mode(
        self,
    ) -> crate::common::RegisterField<
        24,
        0x3,
        1,
        0,
        ctrl::Mode,
        ctrl::Mode,
        Ctrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            24,
            0x3,
            1,
            0,
            ctrl::Mode,
            ctrl::Mode,
            Ctrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "EC_ACCESS is used to enable I2CS_EC or SPIS_EC access to internal EZ memory.\n1: enable clk_scb\n0: disable clk_scb\n\nBefore going to deepsleep this field should be set to 1. \nwhen waking up from DeepSleep power mode, and PLL is locked (clk_scb is at expected frequency), this field should be set to 0."]
    #[inline(always)]
    pub fn ec_access(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SCB block is enabled (\'1\') or not (\'0\'). The proper order in which to initialize SCB is as follows:\n- Program protocol specific information using SPI_CTRL, UART_CTRL (and UART_TX_CTRL and UART_RX_CTRL) or I2C_CTRL registers. This includes selection of a submode, master/slave functionality and transmitter/receiver functionality when applicable.\n- Program generic transmitter (TX_CTRL) and receiver (RX_CTRL) information. This includes enabling of the transmitter and receiver functionality.\n- Program transmitter FIFO (TX_FIFO_CTRL) and receiver FIFO (RX_FIFO_CTRL) information.\n- Program CTRL register to enable SCB, select the specific operation mode and oversampling factor.\nGenerally when this block is enabled, no control information should be changed. Changes should be made AFTER disabling this block, e.g. to modify the operation mode (from I2C to SPI) or to go from externally to internally clocked. The change takes effect after the block is re-enabled. Note that disabling the block will cause re-initialization of the design and associated state is lost (e.g. FIFO content).\n\nSpecific to SPI master case,  when SCB is idle,  below registers can be changed without disabling SCB block,\n      TX_CTRL\n      TX_FIFO_CTRL\n      RX_CTRL\n      RX_FIFO_CTRL\n      SPI_CTRL.SSEL,"]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Ctrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Ctrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        <crate::RegValueT<Ctrl_SPEC> as RegisterValue<_>>::new(50348047)
    }
}
pub mod ctrl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct MemWidth_SPEC;
    pub type MemWidth = crate::EnumBitfieldStruct<u8, MemWidth_SPEC>;
    impl MemWidth {
        #[doc = "8-bit FIFO data elements. \nThis mode provides the biggest amount of FIFO entries, but  TX_CTRL.DATA_WIDTH and RX_CTRL.DATA_WIDTH are restricted to \\[0, 7\\]."]
        pub const BYTE: Self = Self::new(0);

        #[doc = "16-bit FIFO data elements. \nTX_CTRL.DATA_WIDTH and RX_CTRL.DATA_WIDTH are restricted to \\[0, 15\\]."]
        pub const HALFWORD: Self = Self::new(1);

        #[doc = "32-bit FIFO data elements. \nThis mode provides the smallest amount of FIFO entries, but TX_CTRL.DATA_WIDTH and RX_CTRL.DATA_WIDTH can be in a range of \\[0, 31\\]."]
        pub const WORD: Self = Self::new(2);

        #[doc = "N/A"]
        pub const RSVD: Self = Self::new(3);
    }
    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mode_SPEC;
    pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
    impl Mode {
        #[doc = "Inter-Integrated Circuits (I2C) mode."]
        pub const I_2_C: Self = Self::new(0);

        #[doc = "Serial Peripheral Interface (SPI) mode."]
        pub const SPI: Self = Self::new(1);

        #[doc = "Universal Asynchronous Receiver/Transmitter (UART) mode."]
        pub const UART: Self = Self::new(2);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "Generic status"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Indicates whether the externally clocked logic is potentially accessing the EZ memory (this is only possible in EZ mode). This bit can be used by SW to determine whether it is safe to issue a SW access to the EZ memory (without bus wait states (a blocked SW access) or bus errors being generated). Note that the INTR_TX.BLOCKED and INTR_RX.BLOCKED interrupt causes are used to indicate whether a SW access was actually blocked by externally clocked logic."]
    #[inline(always)]
    pub fn ec_busy(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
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
pub struct CmdRespCtrl_SPEC;
impl crate::sealed::RegSpec for CmdRespCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Command/response control"]
pub type CmdRespCtrl = crate::RegValueT<CmdRespCtrl_SPEC>;

impl CmdRespCtrl {
    #[doc = "I2C/SPI read base address for CMD_RESP mode. At the start of a read transfer this BASE_RD_ADDR is copied to CMD_RESP_STATUS.CURR_RD_ADDR. This field should not be modified during ongoing bus transfers."]
    #[inline(always)]
    pub fn base_rd_addr(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, CmdRespCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,CmdRespCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "I2C/SPI write base address for CMD_RESP mode. At the start of a write transfer this BASE_WR_ADDR is copied to CMD_RESP_STATUS.CURR_WR_ADDR. This field should not be modified during ongoing bus transfers."]
    #[inline(always)]
    pub fn base_wr_addr(
        self,
    ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, CmdRespCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x1ff,1,0,u16,u16,CmdRespCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CmdRespCtrl {
    #[inline(always)]
    fn default() -> CmdRespCtrl {
        <crate::RegValueT<CmdRespCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CmdRespStatus_SPEC;
impl crate::sealed::RegSpec for CmdRespStatus_SPEC {
    type DataType = u32;
}

#[doc = "Command/response status"]
pub type CmdRespStatus = crate::RegValueT<CmdRespStatus_SPEC>;

impl CmdRespStatus {
    #[doc = "I2C/SPI read current address for CMD_RESP mode. HW increments the field after a read access to the memory buffer. However, when the last memory buffer address is reached, the address is NOT incremented (but remains at the maximum memory buffer address). \n\nThe field is used to determine how many bytes have been read (# bytes = CURR_RD_ADDR - CMD_RESP_CTRL.BASE_RD_ADDR). \n\nThis field is reliable when there is no bus transfer. This field is potentially unreliable when there is a ongoing bus transfer, i.e. when CMD_RESP_EC_BUSY is \'0\', the field is reliable."]
    #[inline(always)]
    pub fn curr_rd_addr(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, CmdRespStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,CmdRespStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "I2C/SPI write current address for CMD_RESP mode. HW increments the field after a write access to the memory buffer. However, when the last memory buffer address is reached, the address is NOT incremented (but remains at the maximum memory buffer address).\n\nThe field is used to determine how many bytes have been written (# bytes = CURR_WR_ADDR - CMD_RESP_CTRL.BASE_WR_ADDR).\n\nThis field is reliable when there is no bus transfer. This field is potentially unreliable when there is a ongoing bus transfer, i.e. when CMD_RESP_EC_BUSY is \'0\', the field is reliable."]
    #[inline(always)]
    pub fn curr_wr_addr(
        self,
    ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, CmdRespStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            16,
            0x1ff,
            1,
            0,
            u16,
            u16,
            CmdRespStatus_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Indicates whether there is an ongoing bus transfer to the IP.\n\'0\': no ongoing bus transfer.\n\'1\': ongoing bus transfer.\n\nFor SPI, the field is \'1\' when slave mode is selected.\n\nFor I2C, the field is set to \'1\' at a I2C START/RESTART. In case of an address match, the  field is set to \'0\' on a I2C STOP. In case of NO address match, the field is set to \'0\' after the failing address match."]
    #[inline(always)]
    pub fn cmd_resp_ec_bus_busy(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, CmdRespStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,CmdRespStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn cmd_resp_ec_busy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, CmdRespStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,CmdRespStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for CmdRespStatus {
    #[inline(always)]
    fn default() -> CmdRespStatus {
        <crate::RegValueT<CmdRespStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpiCtrl_SPEC;
impl crate::sealed::RegSpec for SpiCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SPI control"]
pub type SpiCtrl = crate::RegValueT<SpiCtrl_SPEC>;

impl SpiCtrl {
    #[doc = "Continuous SPI data transfers enabled (\'1\') or not (\'0\'). This field is used in master mode. In slave mode, both continuous and non-continuous SPI data transfers are supported independent of this field.\n\nWhen continuous transfers are enabled individual data frame transfers are not necessarily separated by slave deselection (as indicated by the level or pulse on the SELECT line): if the TX FIFO has multiple data frames, data frames are send out without slave deselection.\n\nWhen continuous transfers are not enabled individual data frame transfers are always separated by slave deselection: independent of the availability of TX FIFO data frames, data frames are sent out with slave deselection."]
    #[inline(always)]
    pub fn ssel_continuous(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Only used in SPI Texas Instruments\' submode.\n\nWhen \'1\', the data frame start indication is a pulse on the Slave SELECT line that precedes the transfer of the first data frame bit.\n\nWhen \'0\', the data frame start indication is a pulse on the Slave SELECT line that coincides with the transfer of the first data frame bit."]
    #[inline(always)]
    pub fn select_precede(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn cpha(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn cpol(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Changes the SCLK edge on which MISO is captured in master mode, or MOSI is captured in slave mode.\n\nWhen \'0\', the default applies,\nfor Motorola as determined by CPOL and CPHA, \nfor Texas Instruments on the falling edge of SCLK(CPOL is \'0\' and CPHA is \'1\'),\nfor National Semiconductors on the rising edge of SCLK(CPOL is \'0\' and CPHA is \'0\'). \n\nWhen \'1\', the alternate clock edge is used (which comes half a SPI SCLK period later). \nfor master, applicable to all Motorola, TI and National Semiconductors flavors, and CPOL/CPHA timing mdoes.\nfor slave, applicable to Motorola flavor only, and CPHA=0 timing modes only, and internally-clocked mode only.\n\nLate sampling addresses the round trip delay associated with transmitting SCLK from the master to the slave and transmitting MISO from the slave to the master."]
    #[inline(always)]
    pub fn late_sample(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sclk_continuous(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_polarity0(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_polarity1(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_polarity2(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_polarity3(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_setup_del(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_hold_del(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ssel_inter_frame_del(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Local loopback control (does NOT affect the information on the pins). Only used in master mode. Not used in National Semiconductors submode.\n\'0\': No local loopback\n\'1\': the SPI master MISO line is connected to the SPI master MOSI line. In other words, in loopback mode the SPI master receives on MISO what it transmits on MOSI."]
    #[inline(always)]
    pub fn loopback(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mode(
        self,
    ) -> crate::common::RegisterField<
        24,
        0x3,
        1,
        0,
        spi_ctrl::Mode,
        spi_ctrl::Mode,
        SpiCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            24,
            0x3,
            1,
            0,
            spi_ctrl::Mode,
            spi_ctrl::Mode,
            SpiCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Selects one of the four incoming/outgoing SPI slave select signals:\n- 0: Slave 0, SSEL\\[0\\].\n- 1: Slave 1, SSEL\\[1\\].\n- 2: Slave 2, SSEL\\[2\\].\n- 3: Slave 3, SSEL\\[3\\].\nSCB block should be disabled when changes are made to this field."]
    #[inline(always)]
    pub fn ssel(
        self,
    ) -> crate::common::RegisterField<26, 0x3, 1, 0, u8, u8, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<26,0x3,1,0,u8,u8,SpiCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn master_mode(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SpiCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, SpiCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for SpiCtrl {
    #[inline(always)]
    fn default() -> SpiCtrl {
        <crate::RegValueT<SpiCtrl_SPEC> as RegisterValue<_>>::new(50331664)
    }
}
pub mod spi_ctrl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mode_SPEC;
    pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
    impl Mode {
        #[doc = "SPI Motorola submode. In master mode, when not transmitting data (SELECT is inactive), SCLK is stable at CPOL. In slave mode, when not selected, SCLK is ignored; i.e. it can be either stable or clocking. In master mode, when there is no data to transmit (TX FIFO is empty), SELECT is inactive."]
        pub const SPI_MOTOROLA: Self = Self::new(0);

        #[doc = "SPI Texas Instruments submode. In master mode, when not transmitting data, SCLK is stable at \'0\'. In slave mode, when not selected, SCLK is ignored; i.e. it can be either stable or clocking. In master mode, when there is no data to transmit (TX FIFO is empty), SELECT is inactive; i.e. no pulse is generated."]
        pub const SPI_TI: Self = Self::new(1);

        #[doc = "SPI National Semiconductors submode. In master mode, when not transmitting data, SCLK is stable at \'0\'. In slave mode, when not selected, SCLK is ignored; i.e. it can be either stable or clocking. In master mode, when there is no data to transmit (TX FIFO is empty), SELECT is inactive."]
        pub const SPI_NS: Self = Self::new(2);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpiStatus_SPEC;
impl crate::sealed::RegSpec for SpiStatus_SPEC {
    type DataType = u32;
}

#[doc = "SPI status"]
pub type SpiStatus = crate::RegValueT<SpiStatus_SPEC>;

impl SpiStatus {
    #[doc = "SPI bus is busy. The bus is considered busy (\'1\') during an ongoing transaction. For Motorola and National submodes, the busy bit is \'1\', when the slave selection is activated. For TI submode, the busy bit is \'1\' from the time the preceding/coinciding slave select is activated for the first transmitted data frame, till the last MOSI/MISO bit of the last data frame is transmitted."]
    #[inline(always)]
    pub fn bus_busy(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, SpiStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, SpiStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Indicates whether the externally clocked logic is potentially accessing the EZ memory and/or updating BASE_ADDR or CURR_ADDR (this is only possible in EZ mode). This bit can be used by SW to determine whether BASE_ADDR and CURR_ADDR are reliable."]
    #[inline(always)]
    pub fn spi_ec_busy(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, SpiStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, SpiStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "SPI current EZ address. Current address pointer. This field is only reliable in internally clocked mode. In externally clocked mode the field may be unreliable (during an ongoing transfer when SPI_EC_BUSY is \'1\'), as clock domain synchronization is not performed in the design."]
    #[inline(always)]
    pub fn curr_ez_addr(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, SpiStatus_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,SpiStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "SPI base EZ address. Address as provided by a SPI write transfer. This field is only reliable in internally clocked mode. In externally clocked mode the field may be unreliable, as clock domain synchronization is not performed in the design."]
    #[inline(always)]
    pub fn base_ez_addr(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, SpiStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,SpiStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for SpiStatus {
    #[inline(always)]
    fn default() -> SpiStatus {
        <crate::RegValueT<SpiStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpiTxCtrl_SPEC;
impl crate::sealed::RegSpec for SpiTxCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SPI transmitter control"]
pub type SpiTxCtrl = crate::RegValueT<SpiTxCtrl_SPEC>;

impl SpiTxCtrl {
    #[doc = "Parity bit. When \'0\', the transmitter generates an even parity. When \'1\', the transmitter generates an odd parity."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, SpiTxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,SpiTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Parity generation enabled (\'1\') or not (\'0\')."]
    #[inline(always)]
    pub fn parity_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SpiTxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,SpiTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "SPI master MOSI output level when SELECT output inactive,\n0: retain the level of last data bit\n1: change to high,\n   (MOSI level is high, before the first data bit time, and after data bit time, defined SSEL/SCLK driving edge with CPOL/CPHA)"]
    #[inline(always)]
    pub fn mosi_idle_high(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, SpiTxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,SpiTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpiTxCtrl {
    #[inline(always)]
    fn default() -> SpiTxCtrl {
        <crate::RegValueT<SpiTxCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpiRxCtrl_SPEC;
impl crate::sealed::RegSpec for SpiRxCtrl_SPEC {
    type DataType = u32;
}

#[doc = "SPI receiver control"]
pub type SpiRxCtrl = crate::RegValueT<SpiRxCtrl_SPEC>;

impl SpiRxCtrl {
    #[doc = "Parity bit. When \'0\', the receiver expects an even parity. When \'1\', the receiver expects an odd parity."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, SpiRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,SpiRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Parity checking enabled (\'1\') or not (\'0\')."]
    #[inline(always)]
    pub fn parity_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, SpiRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,SpiRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Behavior when a parity check fails. When \'0\', received data is send to the RX FIFO. When \'1\', received data is dropped and lost."]
    #[inline(always)]
    pub fn drop_on_parity_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, SpiRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,SpiRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpiRxCtrl {
    #[inline(always)]
    fn default() -> SpiRxCtrl {
        <crate::RegValueT<SpiRxCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UartCtrl_SPEC;
impl crate::sealed::RegSpec for UartCtrl_SPEC {
    type DataType = u32;
}

#[doc = "UART control"]
pub type UartCtrl = crate::RegValueT<UartCtrl_SPEC>;

impl UartCtrl {
    #[doc = "Local loopback control (does NOT affect the information on the pins). \n0: Loopback is not enabled\n1: UART_TX is connected to UART_RX. UART_RTS is connected to UART_CTS.\nThis allows a SCB UART transmitter to communicate with its receiver counterpart."]
    #[inline(always)]
    pub fn loopback(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, UartCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,UartCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mode(
        self,
    ) -> crate::common::RegisterField<
        24,
        0x3,
        1,
        0,
        uart_ctrl::Mode,
        uart_ctrl::Mode,
        UartCtrl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            24,
            0x3,
            1,
            0,
            uart_ctrl::Mode,
            uart_ctrl::Mode,
            UartCtrl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for UartCtrl {
    #[inline(always)]
    fn default() -> UartCtrl {
        <crate::RegValueT<UartCtrl_SPEC> as RegisterValue<_>>::new(50331648)
    }
}
pub mod uart_ctrl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Mode_SPEC;
    pub type Mode = crate::EnumBitfieldStruct<u8, Mode_SPEC>;
    impl Mode {
        #[doc = "Standard UART submode."]
        pub const UART_STD: Self = Self::new(0);

        #[doc = "SmartCard (ISO7816) submode. Support for negative acknowledgement (NACK) on the receiver side and retransmission on the transmitter side."]
        pub const UART_SMARTCARD: Self = Self::new(1);

        #[doc = "Infrared Data Association (IrDA) submode. Return to Zero modulation scheme."]
        pub const UART_IRDA: Self = Self::new(2);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UartTxCtrl_SPEC;
impl crate::sealed::RegSpec for UartTxCtrl_SPEC {
    type DataType = u32;
}

#[doc = "UART transmitter control"]
pub type UartTxCtrl = crate::RegValueT<UartTxCtrl_SPEC>;

impl UartTxCtrl {
    #[doc = "Stop bits. STOP_BITS + 1 is the duration of the stop period in terms of halve bit periods. Valid range is \\[1, 7\\]; i.e. a stop period should last at least one bit period."]
    #[inline(always)]
    pub fn stop_bits(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, UartTxCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,UartTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Parity bit. When \'0\', the transmitter generates an even parity. When \'1\', the transmitter generates an odd parity. Only applicable in standard UART and SmartCard submodes."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, UartTxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,UartTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Parity generation enabled (\'1\') or not (\'0\'). Only applicable in standard UART submodes. In SmartCard submode, parity generation is always enabled through hardware. In IrDA submode, parity generation is always disabled through hardware"]
    #[inline(always)]
    pub fn parity_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, UartTxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,UartTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When \'1\', a data frame is retransmitted when a negative acknowledgement is received. Only applicable to the SmartCard submode."]
    #[inline(always)]
    pub fn retry_on_nack(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, UartTxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,UartTxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for UartTxCtrl {
    #[inline(always)]
    fn default() -> UartTxCtrl {
        <crate::RegValueT<UartTxCtrl_SPEC> as RegisterValue<_>>::new(2)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UartRxCtrl_SPEC;
impl crate::sealed::RegSpec for UartRxCtrl_SPEC {
    type DataType = u32;
}

#[doc = "UART receiver control"]
pub type UartRxCtrl = crate::RegValueT<UartRxCtrl_SPEC>;

impl UartRxCtrl {
    #[doc = "Stop bits. STOP_BITS + 1 is the duration of the stop period in terms of half bit periods. Valid range is \\[1, 7\\]; i.e. a stop period should last at least one bit period. \n\nNote that in case of a stop bits error, the successive data frames may get lost as the receiver needs to resynchronize its start bit detection. The amount of lost data frames depends on both the amount of stop bits, the idle time between data frames and the data frame value."]
    #[inline(always)]
    pub fn stop_bits(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, UartRxCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn parity_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Inverts incoming RX line signal. Inversion is after local loopback. This functionality is intended for IrDA receiver functionality."]
    #[inline(always)]
    pub fn polarity(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Behavior when a parity check fails. \nWhen \'0\', received data is sent to the RX FIFO. \nWhen \'1\', received data is dropped and lost. \nOnly applicable in standard UART and SmartCard submodes (negatively acknowledged SmartCard data frames may be dropped with this field)."]
    #[inline(always)]
    pub fn drop_on_parity_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Behavior when an error is detected in a start or stop period. \nWhen \'0\', received data is sent to the RX FIFO.\n When \'1\', received data is dropped and lost."]
    #[inline(always)]
    pub fn drop_on_frame_error(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mp_mode(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Only applicable in standard UART submode. When \'1\', the receiver performs break detection and baud rate detection on the incoming data. First, break detection counts the amount of bit periods that have a line value of \'0\'. BREAK_WIDTH specifies the minimum required amount of bit periods. Successful break detection sets the INTR_RX.BREAK_DETECT interrupt cause to \'1\'. Second, baud rate detection counts the amount of peripheral clock periods that are use to receive the synchronization byte (0x55; least significant bit first). The count is available through UART_RX_STATUS.BR_COUNTER. Successful baud rate detection sets the INTR_RX.BAUD_DETECT interrupt cause to \'1\' (BR_COUNTER is reliable). This functionality is used to synchronize/refine the receiver clock to the transmitter clock. The receiver software can use the BR_COUNTER value to set the right IP clock (from the programmable clock IP) to guarantee successful receipt of the first LIN data frame (Protected Identifier Field) after the synchronization byte."]
    #[inline(always)]
    pub fn lin_mode(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn skip_start(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn break_width(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, UartRxCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn break_level(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, UartRxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,UartRxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for UartRxCtrl {
    #[inline(always)]
    fn default() -> UartRxCtrl {
        <crate::RegValueT<UartRxCtrl_SPEC> as RegisterValue<_>>::new(655362)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UartRxStatus_SPEC;
impl crate::sealed::RegSpec for UartRxStatus_SPEC {
    type DataType = u32;
}

#[doc = "UART receiver status"]
pub type UartRxStatus = crate::RegValueT<UartRxStatus_SPEC>;

impl UartRxStatus {
    #[doc = "Amount of SCB clock periods that constitute the transmission of a 0x55 data frame (sent least significant bit first) as determined by the receiver. BR_COUNTER / 8 is the amount of SCB clock periods that constitute a bit period. This field has valid data when INTR_RX.BAUD_DETECT is set to \'1\'."]
    #[inline(always)]
    pub fn br_counter(
        self,
    ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, UartRxStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xfff,1,0,u16,u16,UartRxStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for UartRxStatus {
    #[inline(always)]
    fn default() -> UartRxStatus {
        <crate::RegValueT<UartRxStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UartFlowCtrl_SPEC;
impl crate::sealed::RegSpec for UartFlowCtrl_SPEC {
    type DataType = u32;
}

#[doc = "UART flow control"]
pub type UartFlowCtrl = crate::RegValueT<UartFlowCtrl_SPEC>;

impl UartFlowCtrl {
    #[doc = "Trigger level. When the receiver FIFO has less entries than the amount of this field, a Ready To Send (RTS) output signal is activated. By setting this field to \'0\', flow control is effectively disabled (may be useful for debug purposes)."]
    #[inline(always)]
    pub fn trigger_level(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, UartFlowCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,UartFlowCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Polarity of the RTS output signal:\n\'0\': RTS is active low; \n\'1\': RTS is active high; \n\nDuring SCB reset (Hibernate system power mode), RTS output signal is \'1\'. This represents an inactive state assuming an active low polarity."]
    #[inline(always)]
    pub fn rts_polarity(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, UartFlowCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,UartFlowCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Polarity of the CTS input signal\n\'0\': CTS is active low ; \n\'1\': CTS is active high;"]
    #[inline(always)]
    pub fn cts_polarity(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, UartFlowCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,UartFlowCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable use of CTS input signal by the UART transmitter:\n\'0\': Disabled. The UART transmitter ignores the CTS input signal and transmits when a data frame is available for transmission in the TX FIFO or the TX shift register.\n\'1\': Enabled. The UART transmitter uses CTS input signal to qualify the transmission of data. It transmits when CTS input signal is active and a data frame is available for transmission in the TX FIFO or the TX shift register.\n\nIf UART_CTRL.LOOPBACK is \'1\', the CTS input signal is driven by the RTS output signal locally in SCB (both signals are subjected to signal polarity changes are indicated by RTS_POLARITY and CTS_POLARITY)."]
    #[inline(always)]
    pub fn cts_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, UartFlowCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,UartFlowCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for UartFlowCtrl {
    #[inline(always)]
    fn default() -> UartFlowCtrl {
        <crate::RegValueT<UartFlowCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CCtrl_SPEC;
impl crate::sealed::RegSpec for I2CCtrl_SPEC {
    type DataType = u32;
}

#[doc = "I2C control"]
pub type I2CCtrl = crate::RegValueT<I2CCtrl_SPEC>;

impl I2CCtrl {
    #[doc = "Serial I2C interface high phase oversampling factor. HIGH_PHASE_OVS + 1 SCB clock periods constitute the high phase of a bit period. The valid range is \\[5, 15\\] with input signal median filtering and \\[4, 15\\] without input signal median filtering.\n\nThe field is only used in master mode. In slave mode, the field is NOT used. However, there is a frequency requirement for the SCB clock wrt. the regular interface (IF) high time to guarantee functional correct behavior. With input signal median filtering, the IF high time should be >= 6 SCB clock cycles and <= 16 SCB clock cycles. Without input signal median filtering, the IF high time should be >= 5 SCB clock cycles and <= 16 SCB clock cycles."]
    #[inline(always)]
    pub fn high_phase_ovs(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,I2CCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Serial I2C interface low phase oversampling factor. LOW_PHASE_OVS + 1 SCB clock periods constitute the low phase of a bit period. The valid range is \\[7, 15\\] with input signal median filtering and \\[6, 15\\] without input signal median filtering. \n\nThe field is only used in master mode. In slave mode, the field is NOT used. However, there is a frequency requirement for the SCB clock wrt. the regular (no stretching) interface (IF) low time to guarantee functionally correct behavior. With input signal median filtering, the IF low time should be >= 8 SCB clock cycles and <= 16 IP clock cycles. Without input signal median filtering, the IF low time should be >= 7 SCB clock cycles and <= 16 SCB clock cycles.\n\nin slave mode, this field is used to define number of clk_scb cycles for tSU-DAT timing (from ACK/NACK/data ready, to SCL rising edge (released from I2C slave clock stretching))"]
    #[inline(always)]
    pub fn low_phase_ovs(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,I2CCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn m_ready_data_ack(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', a received data element byte the master is immediately NACK\'d when the receiver FIFO is full. When \'0\', clock stretching is used instead (till the receiver FIFO is no longer full)."]
    #[inline(always)]
    pub fn m_not_ready_data_nack(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn s_general_ignore(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn s_ready_addr_ack(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn s_ready_data_ack(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "This field is used during an address match or general call address in internally clocked mode \nOnly used when:\n - EC_AM_MODE is \'0\', EC_OP_MODE is \'0\', S_GENERAL_IGNORE is \'0\\] and non EZ mode.\nFunctionality is as follows:\n- 1: a received (matching) slave address is immediately NACK\'d when the receiver FIFO is full.\n- 0: clock stretching is performed (till the receiver FIFO is no longer full). \n\nFor externally clocked logic (EC_AM is \'1\') on an address match or general call address (and S_GENERAL_IGNORE is \'0\'). Only used when (NOT used when EC_AM is \'1\' and EC_OP is \'1\' and address match and EZ mode):\n- EC_AM is \'1\' and EC_OP is \'0\'.\n- EC_AM is \'1\' and general call address match.\n- EC_AM is \'1\' and non EZ mode.\nFunctionality is as follows:\n- 1: a received (matching or general) slave address is always immediately NACK\'d. There are two possibilities:\n       1). the SCB clock is available (in Active system power mode) and it handles the rest of the current transfer. In this case the I2C master will not observe the NACK. \n       2).SCB clock is not present (in DeepSleep system power mode). In this case the I2C master will observe the NACK and may retry the transfer in the future (which gives the internally clocked logic the time to wake up from DeepSleep system power mode). \n- 0: clock stretching is performed (till the SCB clock is available). The logic will handle the ongoing transfer as soon as the clock is enabled."]
    #[inline(always)]
    pub fn s_not_ready_addr_nack(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<14, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "For internally clocked logic only. Only used when:\n- non EZ mode.\nFunctionality is as follows:\n- 1: a received data element byte the slave is immediately NACK\'d when the receiver FIFO is full.\n- 0: clock stretching is performed (till the receiver FIFO is no longer full)."]
    #[inline(always)]
    pub fn s_not_ready_data_nack(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Local loopback control (does NOT affect the information on the pins). Only applicable in master/slave mode. When \'0\', the I2C SCL and SDA lines are connected to the I2C SCL and SDA pins. When \'1\', I2C SCL and SDA lines are routed internally in the peripheral, and as a result unaffected by other I2C devices. This allows a SCB I2C peripheral to address itself."]
    #[inline(always)]
    pub fn loopback(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn slave_mode(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn master_mode(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, I2CCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, I2CCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for I2CCtrl {
    #[inline(always)]
    fn default() -> I2CCtrl {
        <crate::RegValueT<I2CCtrl_SPEC> as RegisterValue<_>>::new(64392)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CStatus_SPEC;
impl crate::sealed::RegSpec for I2CStatus_SPEC {
    type DataType = u32;
}

#[doc = "I2C status"]
pub type I2CStatus = crate::RegValueT<I2CStatus_SPEC>;

impl I2CStatus {
    #[doc = "I2C bus is busy. The bus is considered busy (\'1\'), from the time a START is detected or from the time the SCL line is \'0\'. The bus is considered idle (\'0\'), from the time a STOP is detected. If SCB block is disabled, BUS_BUSY is \'0\'. After enabling the block, it takes time for the BUS_BUSY to detect a busy bus. This time is the maximum high time of the SCL line. For a 100 kHz interface frequency, this maximum high time may last roughly 5 us (half a bit period).\n\nFor single master systems, BUS_BUSY does not have to be used to detect an idle bus before a master starts a transfer using I2C_M_CMD.M_START (no bus collisions).\n\nFor multi-master systems, BUS_BUSY can be used to detect an idle bus before a master starts a transfer using I2C_M_CMD.M_START_ON_IDLE (to prevent bus collisions)."]
    #[inline(always)]
    pub fn bus_busy(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, I2CStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_ec_busy(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, I2CStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2cs_ic_busy(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, I2CStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn s_read(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, I2CStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn m_read(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, I2CStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn curr_ez_addr(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,I2CStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn base_ez_addr(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, I2CStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,I2CStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn hs_mode(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, I2CStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,I2CStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for I2CStatus {
    #[inline(always)]
    fn default() -> I2CStatus {
        <crate::RegValueT<I2CStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CMCmd_SPEC;
impl crate::sealed::RegSpec for I2CMCmd_SPEC {
    type DataType = u32;
}

#[doc = "I2C master command"]
pub type I2CMCmd = crate::RegValueT<I2CMCmd_SPEC>;

impl I2CMCmd {
    #[doc = "When \'1\', transmit a START or REPEATED START. Whether a START or REPEATED START is transmitted depends on the state of the master state machine. A START is only transmitted when the master state machine is in the default state. A REPEATED START is transmitted when the master state machine is not in the default state, but is working on an ongoing transaction. The REPEATED START can only be transmitted after a NACK or ACK has been received for a transmitted data element or after a NACK has been transmitted for a received data element. When this action is performed, the hardware sets this field to \'0\'."]
    #[inline(always)]
    pub fn m_start(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, I2CMCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, I2CMCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', transmit a START as soon as the bus is idle (I2C_STATUS.BUS_BUSY is \'0\', note that BUSY has a default value of \'0\'). For bus idle detection the hardware relies on STOP detection. As a result, bus idle detection is only functional after at least one I2C bus transfer has been detected on the bus (default/reset value of BUSY is \'0\') . A START is only transmitted when the master state machine is in the default state. When this action is performed, the hardware sets this field to \'0\'."]
    #[inline(always)]
    pub fn m_start_on_idle(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, I2CMCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, I2CMCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', attempt to transmit an acknowledgement (ACK). When this action is performed, the hardware sets this field to \'0\'."]
    #[inline(always)]
    pub fn m_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, I2CMCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, I2CMCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "for I2C master, the NACKed byte should be properly received. it write  the data byte, before ACK/NACK decision. \n\nWhen \'1\', attempt to transmit a negative acknowledgement (NACK).\nif the reciever FIFO is full (the received data byte cannot be written), it stretch SCL(extend SCL low phase) until the receiver FIFO changes to not full, to write the last byte, then send out NACK. \n\nWhen this action is performed, the hardware sets this field to \'0\'."]
    #[inline(always)]
    pub fn m_nack(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, I2CMCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, I2CMCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', attempt to transmit a STOP. When this action is performed, the hardware sets this field to \'0\'. \n I2C_M_CMD.M_START has a higher priority than this command: in situations where both a STOP and a REPEATED START could be transmitted, M_START takes precedence over M_STOP."]
    #[inline(always)]
    pub fn m_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, I2CMCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, I2CMCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for I2CMCmd {
    #[inline(always)]
    fn default() -> I2CMCmd {
        <crate::RegValueT<I2CMCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CSCmd_SPEC;
impl crate::sealed::RegSpec for I2CSCmd_SPEC {
    type DataType = u32;
}

#[doc = "I2C slave command"]
pub type I2CSCmd = crate::RegValueT<I2CSCmd_SPEC>;

impl I2CSCmd {
    #[doc = "When \'1\', attempt to transmit an acknowledgement (ACK). When this action is performed, the hardware sets this field to \'0\'. In EZ mode, this field should be set to \'0\' (it is only to be used in non EZ mode)."]
    #[inline(always)]
    pub fn s_ack(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, I2CSCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, I2CSCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', attempt to transmit a negative acknowledgement (NACK). When this action is performed, the hardware sets this field to \'0\'.  In EZ mode, this field should be set to \'0\' (it is only to be used in non EZ mode). This command has a higher priority than I2C_S_CMD.S_ACK, I2C_CTRL.S_READY_ADDR_ACK or I2C_CTRL.S_READY_DATA_ACK."]
    #[inline(always)]
    pub fn s_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, I2CSCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, I2CSCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', attempt to send ones when TX_FIFO is empty. \n\nOnce hardware starts to send ones, it will continue send ones until NACK is received, regardless of TX_FIFO status (even if new data is written into TX_FIFO).\n\nThis bit is used to avoid stretching SCL, which is not expected for some master devices."]
    #[inline(always)]
    pub fn s_tx_ones_on_empty(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, I2CSCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, I2CSCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "When \'1\', attempt to stretch SCL at time t1, SCL falling edge after \'START, Master-code, NACK\' pattern is detected. \n\nWhen I2C_CTRL.HS_ENABLED is set, it should be set; after wakeup from DeepSleep power mode, it should also be set.\n\nWhen INTR_S.I2C_HS_ENTER triggers, firmware configure clk_scb to meet I2C Hs-mode timing requirements, then firmware can clear this bit."]
    #[inline(always)]
    pub fn s_stretch_hs(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, I2CSCmd_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, I2CSCmd_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for I2CSCmd {
    #[inline(always)]
    fn default() -> I2CSCmd {
        <crate::RegValueT<I2CSCmd_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CCfg_SPEC;
impl crate::sealed::RegSpec for I2CCfg_SPEC {
    type DataType = u32;
}

#[doc = "I2C configuration"]
pub type I2CCfg = crate::RegValueT<I2CCfg_SPEC>;

impl I2CCfg {
    #[doc = "Trim settings for the 50ns glitch filter on the SDA input. Default setting meets the I2C glitch rejections specs. Programmability available if required"]
    #[inline(always)]
    pub fn sda_in_filt_trim(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,I2CCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for 50ns glitch filter on SDA input\n\'0\': 0 ns.\n\'1: 50 ns (filter enabled)."]
    #[inline(always)]
    pub fn sda_in_filt_sel(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, I2CCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Trim settings for the 50ns glitch filter on the SDA input. Default setting meets the I2C glitch rejections specs. Programmability available if required"]
    #[inline(always)]
    pub fn scl_in_filt_trim(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,I2CCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable for 50ns glitch filter on SCL input\n\'0\': 0 ns.\n\'1: 50 ns (filter enabled)."]
    #[inline(always)]
    pub fn scl_in_filt_sel(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12, 1, 0, I2CCfg_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Trim settings for the 50ns delay filter on SDA output used to guarantee tHD_DAT I2C parameter. Default setting meets the I2C spec. Programmability available if required"]
    #[inline(always)]
    pub fn sda_out_filt0_trim(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,I2CCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Trim settings for the 50ns delay filter on SDA output used to guarantee tHD_DAT I2C parameter. Default setting meets the I2C spec. Programmability available if required"]
    #[inline(always)]
    pub fn sda_out_filt1_trim(
        self,
    ) -> crate::common::RegisterField<18, 0x3, 1, 0, u8, u8, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<18,0x3,1,0,u8,u8,I2CCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Trim settings for the 50ns delay filter on SDA output used to guarantee tHD_DAT I2C parameter. Default setting meets the I2C spec. Programmability available if required"]
    #[inline(always)]
    pub fn sda_out_filt2_trim(
        self,
    ) -> crate::common::RegisterField<20, 0x3, 1, 0, u8, u8, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<20,0x3,1,0,u8,u8,I2CCfg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Selection of cumulative \'i2c_sda_out\' filter delay on SDA output.\n\'0\': 0 ns.\n\'1\', \'2\' or \'3\': 50 ns (filter 0 enabled)."]
    #[inline(always)]
    pub fn sda_out_filt_sel(
        self,
    ) -> crate::common::RegisterField<28, 0x3, 1, 0, u8, u8, I2CCfg_SPEC, crate::common::RW> {
        crate::common::RegisterField::<28,0x3,1,0,u8,u8,I2CCfg_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for I2CCfg {
    #[inline(always)]
    fn default() -> I2CCfg {
        <crate::RegValueT<I2CCfg_SPEC> as RegisterValue<_>>::new(2756627)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CStretchCtrl_SPEC;
impl crate::sealed::RegSpec for I2CStretchCtrl_SPEC {
    type DataType = u32;
}

#[doc = "I2C stretch control"]
pub type I2CStretchCtrl = crate::RegValueT<I2CStretchCtrl_SPEC>;

impl I2CStretchCtrl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn stretch_threshold(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, I2CStretchCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,I2CStretchCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for I2CStretchCtrl {
    #[inline(always)]
    fn default() -> I2CStretchCtrl {
        <crate::RegValueT<I2CStretchCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CStretchStatus_SPEC;
impl crate::sealed::RegSpec for I2CStretchStatus_SPEC {
    type DataType = u32;
}

#[doc = "I2C stretch status"]
pub type I2CStretchStatus = crate::RegValueT<I2CStretchStatus_SPEC>;

impl I2CStretchStatus {
    #[doc = "Started when I2C device start to drive high phase on internal SCL output signal, stalled when it detected high level on SCL input signal."]
    #[inline(always)]
    pub fn stretch_count(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, I2CStretchStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,I2CStretchStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Set when I2C rising edge comes later than expected (suppressed by another master or slave), and STRETCH_COUNT is higher than STRETCH_THRESHOLD."]
    #[inline(always)]
    pub fn stretch_detected(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, I2CStretchStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,I2CStretchStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Synchronization detected. Set when I2C falling edge comes in earlier than expected (suppressed by another I2C master during synchronization)."]
    #[inline(always)]
    pub fn sync_detected(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, I2CStretchStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,I2CStretchStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "I2C SCL is stretched by this block. For I2C master, this can happen when TX FIFO is empty, or RX_FIFO is full, or ACK/NACK is not decided, or RESTART/STOP is not decided.\nFor I2C slave, this can heppend,  TX FIFO is empty, or RX_FIFO is full, or ACK/NACK is not decided."]
    #[inline(always)]
    pub fn stretching(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, I2CStretchStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,I2CStretchStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for I2CStretchStatus {
    #[inline(always)]
    fn default() -> I2CStretchStatus {
        <crate::RegValueT<I2CStretchStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2CCtrlHs_SPEC;
impl crate::sealed::RegSpec for I2CCtrlHs_SPEC {
    type DataType = u32;
}

#[doc = "I2C control for High-Speed mode"]
pub type I2CCtrlHs = crate::RegValueT<I2CCtrlHs_SPEC>;

impl I2CCtrlHs {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn hovs_hs(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, I2CCtrlHs_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,I2CCtrlHs_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lovs_hs(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, I2CCtrlHs_SPEC, crate::common::RW> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,I2CCtrlHs_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn hs_enabled(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, I2CCtrlHs_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,I2CCtrlHs_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for I2CCtrlHs {
    #[inline(always)]
    fn default() -> I2CCtrlHs {
        <crate::RegValueT<I2CCtrlHs_SPEC> as RegisterValue<_>>::new(136)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxCtrl_SPEC;
impl crate::sealed::RegSpec for TxCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Transmitter control"]
pub type TxCtrl = crate::RegValueT<TxCtrl_SPEC>;

impl TxCtrl {
    #[doc = "Dataframe width, depending on CTRL.MEM_WIDTH. \nDATA_WIDTH + 1 is the amount of bits in a transmitted data frame. \nThis number does not include start, parity and stop bits. \nFor UART mode, the valid range is \\[3, 8\\]. \nFor SPI, the valid range is \\[3, 31\\]. \nFor I2C the only valid value is 7.\nIn EZ mode (for both SPI and I2C), the only valid value is 7."]
    #[inline(always)]
    pub fn data_width(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, TxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,TxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Least significant bit first (\'0\') or most significant bit first (\'1\'). For I2C, this field should be \'1\'."]
    #[inline(always)]
    pub fn msb_first(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, TxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, TxCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Each IO cell \'xxx\' has two associated IP output signals \'xxx_out_en\' and \'xxx_out\'.\n\'0\': Normal operation mode. Typically, this operation mode is used for IO cells that are connected to (board) wires/lines that are driven by a single IO cell. In this operation mode, for an IO cell \'xxx\' that is used as an output, the \'xxx_out_en\' output enable signal is typically constant \'1\' the \'xxx_out\' output is the outputted value. In other words, in normal operation mode, the \'xxx_out\' output is used to control the IO cell output value: \'xxx_out\' is \'0\' to drive an IO cell output value of \'0\' and \'xxx_out\' is \'1\' to drive an IO cell output value of \'1\'.\n\'1\': Open drain operation mode. Typically this operation mode is used for IO cells that are connected to (board) wires/lines that are driven by multiple IO cells (possibly on multiple chips). In this operation mode, for and IO cell \'xxx\' that is used as an output, the \'xxx_out_en\' output controls the outputted value. Typically, open drain operation mode drives low/\'0\' and the \'xxx_out\' output is constant \'1\'. In other words, in open drain operation mode, the \'xxx_out_en\' output is used to control the IO cell output value: in drive low/\'0\' mode: \'xxx_out_en\' is \'1\' (drive enabled) to drive an IO cell output value of \'0\' and \'xxx_out_en\' is \'1\' (drive disabled) to not drive an IO cell output value (another IO cell can drive the wire/line or a pull up results in a wire/line value \'1\').\n\nThe open drain mode is supported for:\n- UART mode, \'uart_tx\' IO cell.\n- SPI mode, \'spi_miso\' IO cell.\n\nthis bit is not applicable to I2C mode, \'i2c_scl\' and \'i2c_sda\' IO cells."]
    #[inline(always)]
    pub fn open_drain(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, TxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, TxCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Each IO cell \'xxx\' has two associated IP output signals \'xxx_out_en\' and \'xxx_out\'.\n\'0\': Normal operation mode. Typically, this operation mode is used for IO cells that are connected to (board) wires/lines that are driven by a single IO cell. In this operation mode, for an IO cell \'xxx\' that is used as an output, the \'xxx_out_en\' output enable signal is typically constant \'1\' the \'xxx_out\' output is the outputted value. In other words, in normal operation mode, the \'xxx_out\' output is used to control the IO cell output value: \'xxx_out\' is \'0\' to drive an IO cell output value of \'0\' and \'xxx_out\' is \'1\' to drive an IO cell output value of \'1\'.\n\n\'1\': Open drain operation mode. Typically this operation mode is used for IO cells that are connected to (board) wires/lines that are driven by multiple IO cells (possibly on multiple chips). In this operation mode, for and IO cell \'xxx\' that is used as an output, the \'xxx_out_en\' output controls the outputted value. Typically, open drain operation mode drives low/\'0\' and the \'xxx_out\' output is constant \'1\'. In other words, in open drain operation mode, the \'xxx_out_en\' output is used to control the IO cell output value: in drive low/\'0\' mode: \'xxx_out_en\' is \'1\' (drive enabled) to drive an IO cell output value of \'0\' and \'xxx_out_en\' is \'1\' (drive disabled) to not drive an IO cell output value (another IO cell can drive the wire/line or a pull up results in a wire/line value \'1\').\n\nthis bit is applicable to I2C SCL only.\nI2C SDA always work in open-drain mode.\n\nthis is not applicable to M0S8, which does not need special control in SCB for open-drain drive mode."]
    #[inline(always)]
    pub fn open_drain_scl(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, TxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, TxCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for TxCtrl {
    #[inline(always)]
    fn default() -> TxCtrl {
        <crate::RegValueT<TxCtrl_SPEC> as RegisterValue<_>>::new(131335)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxFifoCtrl_SPEC;
impl crate::sealed::RegSpec for TxFifoCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Transmitter FIFO control"]
pub type TxFifoCtrl = crate::RegValueT<TxFifoCtrl_SPEC>;

impl TxFifoCtrl {
    #[doc = "Trigger level. When the transmitter FIFO has less entries than the number of this field, a transmitter trigger event INTR_TX.TRIGGER is generated."]
    #[inline(always)]
    pub fn trigger_level(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TxFifoCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TxFifoCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When \'1\', the transmitter FIFO and transmitter shift register are cleared/invalidated. Invalidation will last for as long as this field is \'1\'. If a quick clear/invalidation is required, the field should be set to \'1\' and be followed by a set to \'0\'. If a clear/invalidation is required for an extended time period, the field should be set to \'1\' during the complete time period."]
    #[inline(always)]
    pub fn clear(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, TxFifoCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,TxFifoCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When \'1\', hardware reads from the transmitter FIFO do not remove FIFO entries. Freeze will not advance the TX FIFO read pointer."]
    #[inline(always)]
    pub fn freeze(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, TxFifoCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,TxFifoCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TxFifoCtrl {
    #[inline(always)]
    fn default() -> TxFifoCtrl {
        <crate::RegValueT<TxFifoCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxFifoStatus_SPEC;
impl crate::sealed::RegSpec for TxFifoStatus_SPEC {
    type DataType = u32;
}

#[doc = "Transmitter FIFO status"]
pub type TxFifoStatus = crate::RegValueT<TxFifoStatus_SPEC>;

impl TxFifoStatus {
    #[doc = "Amount of entries in the transmitter FIFO. The value of this field ranges from 0 to FF_DATA_NR (EZ_DATA_NR/2)."]
    #[inline(always)]
    pub fn used(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, TxFifoStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,TxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates whether the TX shift registers holds a valid data frame (\'1\') or not (\'0\'). The shift register can be considered the top of the TX FIFO (the data frame is not included in the USED field of the TX FIFO). The shift register is a working register and holds the data frame that is currently transmitted (when the protocol state machine is transmitting a data frame) or the data frame that is transmitted next (when the protocol state machine is not transmitting a data frame)."]
    #[inline(always)]
    pub fn sr_valid(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, TxFifoStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,TxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO read pointer: FIFO location from which a data frame is read by the hardware."]
    #[inline(always)]
    pub fn rd_ptr(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TxFifoStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,TxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO write pointer: FIFO location at which a new data frame is written."]
    #[inline(always)]
    pub fn wr_ptr(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, TxFifoStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,TxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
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

#[doc = "Transmitter FIFO write"]
pub type TxFifoWr = crate::RegValueT<TxFifoWr_SPEC>;

impl TxFifoWr {
    #[doc = "Data frame written into the transmitter FIFO. Behavior is similar to that of a PUSH operation. Note that when CTRL.MEM_WIDTH is \'0\', only DATA\\[7:0\\] are used and when CTRL.MEM_WIDTH is \'1\', only DATA\\[15:0\\] are used.\n\nA write to a full TX FIFO sets INTR_TX.OVERFLOW to \'1\'."]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, TxFifoWr_SPEC, crate::common::W>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,TxFifoWr_SPEC,crate::common::W>::from_register(self,0)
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
pub struct RxCtrl_SPEC;
impl crate::sealed::RegSpec for RxCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Receiver control"]
pub type RxCtrl = crate::RegValueT<RxCtrl_SPEC>;

impl RxCtrl {
    #[doc = "Dataframe width, depending on CTRL.MEM_WIDTH. \nDATA_WIDTH + 1 is the expected amount of bits in received data frame. \nThis number does not include start, parity and stop bits. \nFor UART mode, the valid range is \\[3, 8\\]. \nFor SPI, the valid range is \\[3, 31\\]. \nFor I2C the only valid value is 7. \nIn EZ mode (for both SPI and I2C), the only valid value is 7."]
    #[inline(always)]
    pub fn data_width(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, RxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,RxCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Least significant bit first (\'0\') or most significant bit first (\'1\'). For I2C, this field should be \'1\'."]
    #[inline(always)]
    pub fn msb_first(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, RxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, RxCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Median filter. When \'1\', a digital 3 taps median filter is performed on input interface lines. This filter should reduce the susceptibility to errors. However, its requires higher oversampling values. For UART IrDA submode, this field should always be \'1\'."]
    #[inline(always)]
    pub fn median(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, RxCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, RxCtrl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for RxCtrl {
    #[inline(always)]
    fn default() -> RxCtrl {
        <crate::RegValueT<RxCtrl_SPEC> as RegisterValue<_>>::new(263)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxFifoCtrl_SPEC;
impl crate::sealed::RegSpec for RxFifoCtrl_SPEC {
    type DataType = u32;
}

#[doc = "Receiver FIFO control"]
pub type RxFifoCtrl = crate::RegValueT<RxFifoCtrl_SPEC>;

impl RxFifoCtrl {
    #[doc = "Trigger level. When the receiver FIFO has more entries than the number of this field, a receiver trigger event INTR_RX.TRIGGER is generated."]
    #[inline(always)]
    pub fn trigger_level(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RxFifoCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,RxFifoCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When \'1\', the receiver FIFO and receiver shift register are cleared/invalidated. Invalidation will last for as long as this field is \'1\'. If a quick clear/invalidation is required, the field should be set to \'1\' and be followed by a set to \'0\'. If a clear/invalidation is required for an extended time period, the field should be set to \'1\' during the complete time period."]
    #[inline(always)]
    pub fn clear(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, RxFifoCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,RxFifoCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When \'1\', hardware writes to the receiver FIFO have no effect. Freeze will not advance the RX FIFO write pointer."]
    #[inline(always)]
    pub fn freeze(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, RxFifoCtrl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,RxFifoCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for RxFifoCtrl {
    #[inline(always)]
    fn default() -> RxFifoCtrl {
        <crate::RegValueT<RxFifoCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxFifoStatus_SPEC;
impl crate::sealed::RegSpec for RxFifoStatus_SPEC {
    type DataType = u32;
}

#[doc = "Receiver FIFO status"]
pub type RxFifoStatus = crate::RegValueT<RxFifoStatus_SPEC>;

impl RxFifoStatus {
    #[doc = "Amount of entries in the receiver FIFO. The value of this field ranges from 0 to FF_DATA_NR  (EZ_DATA_NR/2)."]
    #[inline(always)]
    pub fn used(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, RxFifoStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,RxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Indicates whether the RX shift registers holds a (partial) valid data frame (\'1\') or not (\'0\'). The shift register can be considered the bottom of the RX FIFO (the data frame is not included in the USED field of the RX FIFO). The shift register is a working register and holds the data frame that is currently being received (when the protocol state machine is receiving a data frame)."]
    #[inline(always)]
    pub fn sr_valid(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, RxFifoStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,RxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO read pointer: FIFO location from which a data frame is read."]
    #[inline(always)]
    pub fn rd_ptr(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RxFifoStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,RxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "FIFO write pointer: FIFO location at which a new data frame is written by the hardware."]
    #[inline(always)]
    pub fn wr_ptr(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, RxFifoStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,RxFifoStatus_SPEC,crate::common::R>::from_register(self,0)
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
pub struct RxMatch_SPEC;
impl crate::sealed::RegSpec for RxMatch_SPEC {
    type DataType = u32;
}

#[doc = "Slave address and mask"]
pub type RxMatch = crate::RegValueT<RxMatch_SPEC>;

impl RxMatch {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RxMatch_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,RxMatch_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Slave device address mask. This field is a mask that specifies which of the ADDR field bits in the ADDR field take part in the matching of the slave address: MATCH = ((ADDR & MASK) == (\'slave address\' & MASK))."]
    #[inline(always)]
    pub fn mask(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, RxMatch_SPEC, crate::common::RW> {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,RxMatch_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for RxMatch {
    #[inline(always)]
    fn default() -> RxMatch {
        <crate::RegValueT<RxMatch_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxFifoRd_SPEC;
impl crate::sealed::RegSpec for RxFifoRd_SPEC {
    type DataType = u32;
}

#[doc = "Receiver FIFO read"]
pub type RxFifoRd = crate::RegValueT<RxFifoRd_SPEC>;

impl RxFifoRd {
    #[doc = "Data read from the receiver FIFO. Reading a data frame will remove the data frame from the FIFO; i.e. behavior is similar to that of a POP operation. Note that when CTRL.MEM_WIDTH is \'0\', only DATA\\[7:0\\] are used and when CTRL.MEM_WIDTH is \'1\', only DATA\\[15:0\\] are used.\n\nThis register has a side effect when read by software: a data frame is removed from the FIFO. This may be undesirable during debug; i.e. a read during debug should NOT have a side effect. To this end, the IP uses the AHB-Lite \'hmaster\\[0\\]\' input signal. When this signal is \'1\' in the address cycle of a bus transfer, a read transfer will not have a side effect. As a result, a read from this register will not remove a data frame from the FIFO. As a result, a read from this register behaves as a read from the SCB_RX_FIFO_RD_SILENT register.\n\nA read from an empty RX FIFO sets INTR_RX.UNDERFLOW to \'1\'."]
    #[inline(always)]
    pub fn data(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, RxFifoRd_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,RxFifoRd_SPEC,crate::common::R>::from_register(self,0)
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

#[doc = "Receiver FIFO read silent"]
pub type RxFifoRdSilent = crate::RegValueT<RxFifoRdSilent_SPEC>;

impl RxFifoRdSilent {
    #[doc = "Data read from the receiver FIFO. Reading a data frame will NOT remove the data frame from the FIFO; i.e. behavior is similar to that of a PEEK operation. Note that when CTRL.MEM_WIDTH is \'0\', only DATA\\[7:0\\] are used and when CTRL.MEM_WIDTH is \'1\', only DATA\\[15:0\\] are used\n\nA read from an empty RX FIFO sets INTR_RX.UNDERFLOW to \'1\'."]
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
pub struct IntrCause_SPEC;
impl crate::sealed::RegSpec for IntrCause_SPEC {
    type DataType = u32;
}

#[doc = "Active clocked interrupt signal"]
pub type IntrCause = crate::RegValueT<IntrCause_SPEC>;

impl IntrCause {
    #[doc = "Master interrupt active (\'interrupt_master\'): INTR_M_MASKED != 0."]
    #[inline(always)]
    pub fn m(self) -> crate::common::RegisterFieldBool<0, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Slave interrupt active (\'interrupt_slave\'): INTR_S_MASKED != 0."]
    #[inline(always)]
    pub fn s(self) -> crate::common::RegisterFieldBool<1, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Transmitter interrupt active (\'interrupt_tx\'): INTR_TX_MASKED != 0."]
    #[inline(always)]
    pub fn tx(self) -> crate::common::RegisterFieldBool<2, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Receiver interrupt active (\'interrupt_rx\'): INTR_RX_MASKED != 0."]
    #[inline(always)]
    pub fn rx(self) -> crate::common::RegisterFieldBool<3, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Externally clock I2C interrupt active (\'interrupt_i2c_ec\'): INTR_I2C_EC_MASKED != 0."]
    #[inline(always)]
    pub fn i2c_ec(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Externally clocked SPI interrupt active (\'interrupt_spi_ec\'): INTR_SPI_EC_MASKED != 0."]
    #[inline(always)]
    pub fn spi_ec(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrCause_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrCause_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrCause {
    #[inline(always)]
    fn default() -> IntrCause {
        <crate::RegValueT<IntrCause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrI2CEc_SPEC;
impl crate::sealed::RegSpec for IntrI2CEc_SPEC {
    type DataType = u32;
}

#[doc = "Externally clocked I2C interrupt request"]
pub type IntrI2CEc = crate::RegValueT<IntrI2CEc_SPEC>;

impl IntrI2CEc {
    #[doc = "Wake up request. Active on incoming slave request (with address match).\n\nOnly used when CTRL.EC_AM_MODE is \'1\'."]
    #[inline(always)]
    pub fn wake_up(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrI2CEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrI2CEc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "STOP detection. Activated on the end of a every transfer (I2C STOP).\n\nOnly available for a slave request with an address match, in EZ and CMD_RESP modes, when CTRL.EC_OP_MODE is \'1\'."]
    #[inline(always)]
    pub fn ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrI2CEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrI2CEc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "STOP detection after a write transfer occurred. Activated on the end of a write transfer (I2C STOP). This event is an indication that a buffer memory location has been written to. For EZ mode: a  transfer that only writes the base address does NOT activate this event. \n\nOnly available for a slave request with an address match, in EZ and CMD_RESP modes, when CTRL.EC_OP_MODE is \'1\'."]
    #[inline(always)]
    pub fn ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrI2CEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrI2CEc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "STOP detection after a read transfer occurred. Activated on the end of a read transfer (I2C STOP). This event is an indication that a buffer memory location has been read from.\n\nOnly available for a slave request with an address match, in EZ and CMD_RESP modes, when CTRL.EC_OP_MODE is \'1\'."]
    #[inline(always)]
    pub fn ez_read_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrI2CEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrI2CEc_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrI2CEc {
    #[inline(always)]
    fn default() -> IntrI2CEc {
        <crate::RegValueT<IntrI2CEc_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrI2CEcMask_SPEC;
impl crate::sealed::RegSpec for IntrI2CEcMask_SPEC {
    type DataType = u32;
}

#[doc = "Externally clocked I2C interrupt mask"]
pub type IntrI2CEcMask = crate::RegValueT<IntrI2CEcMask_SPEC>;

impl IntrI2CEcMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn wake_up(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrI2CEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrI2CEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrI2CEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrI2CEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrI2CEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrI2CEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ez_read_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrI2CEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrI2CEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrI2CEcMask {
    #[inline(always)]
    fn default() -> IntrI2CEcMask {
        <crate::RegValueT<IntrI2CEcMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrI2CEcMasked_SPEC;
impl crate::sealed::RegSpec for IntrI2CEcMasked_SPEC {
    type DataType = u32;
}

#[doc = "Externally clocked I2C interrupt masked"]
pub type IntrI2CEcMasked = crate::RegValueT<IntrI2CEcMasked_SPEC>;

impl IntrI2CEcMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn wake_up(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrI2CEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrI2CEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrI2CEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrI2CEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrI2CEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrI2CEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ez_read_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrI2CEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrI2CEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrI2CEcMasked {
    #[inline(always)]
    fn default() -> IntrI2CEcMasked {
        <crate::RegValueT<IntrI2CEcMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSpiEc_SPEC;
impl crate::sealed::RegSpec for IntrSpiEc_SPEC {
    type DataType = u32;
}

#[doc = "Externally clocked SPI interrupt request"]
pub type IntrSpiEc = crate::RegValueT<IntrSpiEc_SPEC>;

impl IntrSpiEc {
    #[doc = "Wake up request. Active on incoming slave request when externally clocked selection is \'1\'.\n\nOnly used when CTRL.EC_AM_MODE is \'1\'."]
    #[inline(always)]
    pub fn wake_up(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSpiEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrSpiEc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "STOP detection. Activated on the end of a every transfer (SPI deselection).\n\nOnly available in EZ and CMD_RESP mode and when CTRL.EC_OP_MODE is \'1\'."]
    #[inline(always)]
    pub fn ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSpiEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrSpiEc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "STOP detection after a write transfer occurred. Activated on the end of a write transfer (SPI deselection). This event is an indication that a buffer memory location has been written to. For EZ mode: a  transfer that only writes the base address does NOT activate this event. \n\nOnly used in EZ and CMD_RESP modes and when CTRL.EC_OP_MODE is \'1\'."]
    #[inline(always)]
    pub fn ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSpiEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrSpiEc_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "STOP detection after a read transfer occurred. Activated on the end of a read transfer (SPI deselection). This event is an indication that a buffer memory location has been read from.\n\nOnly used in EZ and CMD_RESP modes and when CTRL.EC_OP_MODE is \'1\'."]
    #[inline(always)]
    pub fn ez_read_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSpiEc_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrSpiEc_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSpiEc {
    #[inline(always)]
    fn default() -> IntrSpiEc {
        <crate::RegValueT<IntrSpiEc_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSpiEcMask_SPEC;
impl crate::sealed::RegSpec for IntrSpiEcMask_SPEC {
    type DataType = u32;
}

#[doc = "Externally clocked SPI interrupt mask"]
pub type IntrSpiEcMask = crate::RegValueT<IntrSpiEcMask_SPEC>;

impl IntrSpiEcMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn wake_up(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSpiEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrSpiEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSpiEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrSpiEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSpiEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrSpiEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn ez_read_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSpiEcMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrSpiEcMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSpiEcMask {
    #[inline(always)]
    fn default() -> IntrSpiEcMask {
        <crate::RegValueT<IntrSpiEcMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSpiEcMasked_SPEC;
impl crate::sealed::RegSpec for IntrSpiEcMasked_SPEC {
    type DataType = u32;
}

#[doc = "Externally clocked SPI interrupt masked"]
pub type IntrSpiEcMasked = crate::RegValueT<IntrSpiEcMasked_SPEC>;

impl IntrSpiEcMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn wake_up(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSpiEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrSpiEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSpiEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrSpiEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSpiEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrSpiEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn ez_read_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSpiEcMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrSpiEcMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSpiEcMasked {
    #[inline(always)]
    fn default() -> IntrSpiEcMasked {
        <crate::RegValueT<IntrSpiEcMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrM_SPEC;
impl crate::sealed::RegSpec for IntrM_SPEC {
    type DataType = u32;
}

#[doc = "Master interrupt request"]
pub type IntrM = crate::RegValueT<IntrM_SPEC>;

impl IntrM {
    #[doc = "I2C master lost arbitration: the value driven by the master on the SDA line is not the same as the value observed on the SDA line.\n\nThe Firmware should clear the TX FIFO, to re-do this transfer."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C master negative acknowledgement. Set to \'1\', when the master receives a NACK (typically after the master transmitted the slave address or TX data)."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C master acknowledgement. Set to \'1\', when the master receives a ACK (typically after the master transmitted the slave address or TX data)."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C master STOP. Set to \'1\', when the master has transmitted a STOP."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C master bus error (unexpected detection of START or STOP condition)."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SPI master transfer done event: all data frames in the transmit FIFO are sent, the transmit FIFO is empty (both TX FIFO and transmit shifter register are empty), and SPI select output pin is deselected."]
    #[inline(always)]
    pub fn spi_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "entered I2C Hs-mode, at time t1, SCL falling edge after \'START, 8-bit master code (0000_1XXX), NACK\' sequence."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "exited I2C Hs-mode, after STOP detection."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrM_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, IntrM_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrM {
    #[inline(always)]
    fn default() -> IntrM {
        <crate::RegValueT<IntrM_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMSet_SPEC;
impl crate::sealed::RegSpec for IntrMSet_SPEC {
    type DataType = u32;
}

#[doc = "Master interrupt set request"]
pub type IntrMSet = crate::RegValueT<IntrMSet_SPEC>;

impl IntrMSet {
    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrMSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrMSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrMSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrMSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrMSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrMSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,IntrMSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrMSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,IntrMSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMSet {
    #[inline(always)]
    fn default() -> IntrMSet {
        <crate::RegValueT<IntrMSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMMask_SPEC;
impl crate::sealed::RegSpec for IntrMMask_SPEC {
    type DataType = u32;
}

#[doc = "Master interrupt mask"]
pub type IntrMMask = crate::RegValueT<IntrMMask_SPEC>;

impl IntrMMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrMMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,IntrMMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMMask {
    #[inline(always)]
    fn default() -> IntrMMask {
        <crate::RegValueT<IntrMMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrMMasked_SPEC;
impl crate::sealed::RegSpec for IntrMMasked_SPEC {
    type DataType = u32;
}

#[doc = "Master interrupt masked request"]
pub type IntrMMasked = crate::RegValueT<IntrMMasked_SPEC>;

impl IntrMMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn spi_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrMMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,IntrMMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrMMasked {
    #[inline(always)]
    fn default() -> IntrMMasked {
        <crate::RegValueT<IntrMMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrS_SPEC;
impl crate::sealed::RegSpec for IntrS_SPEC {
    type DataType = u32;
}

#[doc = "Slave interrupt request"]
pub type IntrS = crate::RegValueT<IntrS_SPEC>;

impl IntrS {
    #[doc = "I2C slave lost arbitration: the value driven on the SDA line is not the same as the value observed on the SDA line (while the SCL line is \'1\'). This should not occur, it represents erroneous I2C bus behavior. In case of lost arbitration, the I2C slave state machine aborts the ongoing transfer. The Firmware may decide to clear the TX and RX FIFOs in case of this error."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C STOP event for I2C write transfer intended for this slave (address matching is performed). Set to \'1\', when STOP or REPEATED START event is detected. The REPEATED START event is included in this interrupt cause such that the I2C transfers separated by a REPEATED START can be distinguished and potentially treated separately by the Firmware. Note that the second I2C transfer (after a REPEATED START) may be to a different slave address.\n\nIn non EZ mode, the event is detected on any I2C write transfer intended for this slave. Note that a I2C write address intended for the slave (address is matching and a it is a write transfer) will result in a I2C_WRITE_STOP event independent of whether the I2C address is ACK\'d or NACK\'d.\n\nIn EZ mode, the event is detected only on I2C write transfers that have EZ data written to the memory structure (an I2C write transfer that only communicates an I2C address and EZ address, will not result in this event being detected)."]
    #[inline(always)]
    pub fn i2c_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C STOP event for I2C (read or write) transfer intended for this slave (address matching is performed). Set to \'1\', when STOP or REPEATED START event is detected. The REPEATED START event is included in this interrupt cause such that the I2C transfers separated by a REPEATED START can be distinguished and potentially treated separately by the Firmware. Note that the second I2C transfer (after a REPEATED START) may be to a different slave address.\n\nThe event is detected on any I2C transfer intended for this slave. Note that a I2C address intended for the slave (address is matching) will result in a I2C_STOP event independent of whether the I2C address is ACK\'d or NACK\'d."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_start(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_addr_match(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_general(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn spi_ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn spi_ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn spi_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "I2C slave RESTART received. \nSet to \'1\', when REPEATED START event is detected.\n\nIn the case of externally clocked address matching (CTRL.EC_AM_MODE is \'1\') AND clock stretching is performed  (I2C_CTRL.S_NOT_READY_ADDR_NACK is \'0\'), this field is NOT set."]
    #[inline(always)]
    pub fn i2c_restart(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrS_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, IntrS_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntrS {
    #[inline(always)]
    fn default() -> IntrS {
        <crate::RegValueT<IntrS_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSSet_SPEC;
impl crate::sealed::RegSpec for IntrSSet_SPEC {
    type DataType = u32;
}

#[doc = "Slave interrupt set request"]
pub type IntrSSet = crate::RegValueT<IntrSSet_SPEC>;

impl IntrSSet {
    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_start(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_addr_match(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_general(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrSSet_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrSSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,IntrSSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_restart(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,IntrSSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,IntrSSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrSSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,IntrSSet_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSSet {
    #[inline(always)]
    fn default() -> IntrSSet {
        <crate::RegValueT<IntrSSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSMask_SPEC;
impl crate::sealed::RegSpec for IntrSMask_SPEC {
    type DataType = u32;
}

#[doc = "Slave interrupt mask"]
pub type IntrSMask = crate::RegValueT<IntrSMask_SPEC>;

impl IntrSMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_start(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_addr_match(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_general(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn spi_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_restart(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrSMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,IntrSMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSMask {
    #[inline(always)]
    fn default() -> IntrSMask {
        <crate::RegValueT<IntrSMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrSMasked_SPEC;
impl crate::sealed::RegSpec for IntrSMasked_SPEC {
    type DataType = u32;
}

#[doc = "Slave interrupt masked request"]
pub type IntrSMasked = crate::RegValueT<IntrSMasked_SPEC>;

impl IntrSMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_nack(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_ack(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_stop(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_start(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_addr_match(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_general(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn spi_ez_write_stop(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn spi_ez_stop(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn spi_bus_error(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_restart(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_hs_enter(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn i2c_hs_exit(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntrSMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,IntrSMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrSMasked {
    #[inline(always)]
    fn default() -> IntrSMasked {
        <crate::RegValueT<IntrSMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrTx_SPEC;
impl crate::sealed::RegSpec for IntrTx_SPEC {
    type DataType = u32;
}

#[doc = "Transmitter interrupt request"]
pub type IntrTx = crate::RegValueT<IntrTx_SPEC>;

impl IntrTx {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn not_full(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn empty(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Attempt to read from an empty TX FIFO. This happens when SCB is ready to transfer data and EMPTY is \'1\'.\n\nOnly used in FIFO mode. \n(Note: This bit may be set unintentionally, even if the FIFO is not empty. \nWorkaround: Ignore the bit when the clock frequency of the AHB bus is greater than 3x the internal frequency of SCB and the FIFO is not empty)"]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW cannot get access to the EZ memory (EZ data access), due to an externally clocked EZ access. This may happen when STATUS.EC_BUSY is \'1\'."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn uart_nack(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn uart_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn uart_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrTx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, IntrTx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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

#[doc = "Transmitter interrupt set request"]
pub type IntrTxSet = crate::RegValueT<IntrTxSet_SPEC>;

impl IntrTxSet {
    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn not_full(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn empty(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn uart_nack(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn uart_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn uart_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrTxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrTxSet_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "Transmitter interrupt mask"]
pub type IntrTxMask = crate::RegValueT<IntrTxMask_SPEC>;

impl IntrTxMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn not_full(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn empty(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn uart_nack(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn uart_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn uart_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrTxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrTxMask_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "Transmitter interrupt masked request"]
pub type IntrTxMasked = crate::RegValueT<IntrTxMasked_SPEC>;

impl IntrTxMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn not_full(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn empty(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn uart_nack(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn uart_done(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn uart_arb_lost(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrTxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrTxMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrTxMasked {
    #[inline(always)]
    fn default() -> IntrTxMasked {
        <crate::RegValueT<IntrTxMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntrRx_SPEC;
impl crate::sealed::RegSpec for IntrRx_SPEC {
    type DataType = u32;
}

#[doc = "Receiver interrupt request"]
pub type IntrRx = crate::RegValueT<IntrRx_SPEC>;

impl IntrRx {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn not_empty(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn full(self) -> crate::common::RegisterFieldBool<3, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "SW cannot get access to the EZ memory (EZ_DATA accesses), due to an externally clocked EZ access. This may happen when STATUS.EC_BUSY is \'1\'."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn frame_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn parity_error(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn baud_detect(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn break_detect(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrRx_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11, 1, 0, IntrRx_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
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

#[doc = "Receiver interrupt set request"]
pub type IntrRxSet = crate::RegValueT<IntrRxSet_SPEC>;

impl IntrRxSet {
    #[doc = "Write with \'1\' to set corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn not_empty(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn full(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn frame_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn parity_error(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn baud_detect(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write with \'1\' to set corresponding bit in interrupt status register."]
    #[inline(always)]
    pub fn break_detect(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrRxSet_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,IntrRxSet_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "Receiver interrupt mask"]
pub type IntrRxMask = crate::RegValueT<IntrRxMask_SPEC>;

impl IntrRxMask {
    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn not_empty(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn full(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn frame_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn parity_error(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn baud_detect(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Mask bit for corresponding bit in interrupt request register."]
    #[inline(always)]
    pub fn break_detect(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrRxMask_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,IntrRxMask_SPEC,crate::common::RW>::from_register(self,0)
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

#[doc = "Receiver interrupt masked request"]
pub type IntrRxMasked = crate::RegValueT<IntrRxMasked_SPEC>;

impl IntrRxMasked {
    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn trigger(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn not_empty(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn full(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn overflow(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn underflow(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn blocked(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn frame_error(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn parity_error(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn baud_detect(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Logical and of corresponding request and mask bits."]
    #[inline(always)]
    pub fn break_detect(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntrRxMasked_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntrRxMasked_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntrRxMasked {
    #[inline(always)]
    fn default() -> IntrRxMasked {
        <crate::RegValueT<IntrRxMasked_SPEC> as RegisterValue<_>>::new(0)
    }
}
