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
#[doc = r"Ethernet Interface"]
unsafe impl ::core::marker::Send for super::Eth {}
unsafe impl ::core::marker::Sync for super::Eth {}
impl super::Eth {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "EMAC Control Register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &'static crate::common::Reg<self::Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "EMAC Status Register"]
    #[inline(always)]
    pub const fn status(&self) -> &'static crate::common::Reg<self::Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "The network control register contains general MAC control functions for both receiver and transmitter."]
    #[inline(always)]
    pub const fn network_control(
        &self,
    ) -> &'static crate::common::Reg<self::NetworkControl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::NetworkControl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }

    #[doc = "The network configuration register contains functions for setting the mode of operation for the Gigabit Ethernet MAC."]
    #[inline(always)]
    pub const fn network_config(
        &self,
    ) -> &'static crate::common::Reg<self::NetworkConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::NetworkConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "The network status register returns status information with respect to the PHY management interface."]
    #[inline(always)]
    pub const fn network_status(
        &self,
    ) -> &'static crate::common::Reg<self::NetworkStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::NetworkStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4104usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register will return AHB error."]
    #[inline(always)]
    pub const fn user_io_register(
        &self,
    ) -> &'static crate::common::Reg<self::UserIoRegister_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::UserIoRegister_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4108usize),
            )
        }
    }

    #[doc = "DMA Configuration Register"]
    #[inline(always)]
    pub const fn dma_config(
        &self,
    ) -> &'static crate::common::Reg<self::DmaConfig_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DmaConfig_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4112usize),
            )
        }
    }

    #[doc = "This register, when read, provides details of the status of a transmit. Once read, individual bits may be cleared by writing 1 to them. It is not possible to set a bit to 1 by writing to the register."]
    #[inline(always)]
    pub const fn transmit_status(
        &self,
    ) -> &'static crate::common::Reg<self::TransmitStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TransmitStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4116usize),
            )
        }
    }

    #[doc = "This register holds the start address of the receive buffer queue (receive buffers descriptor list). The receive buffer queue base address must be initialized before receive is enabled through bit 2 of the network control register. Once reception is enabled, any write to the receive buffer queue base address register is ignored. Reading this register returns the location of the descriptor currently being accessed. This value increments as buffers are used. Software should not use this register for determining where to remove received frames from the queue as it constantly changes as new frames are received. Software should instead work its way through the buffer descriptor queue checking the used bits. In terms of AMBA (AXI) operation, the receive descriptors are read from memory using a single 32bit AXI access. When the datapath is configured at 64bit, the receive descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is written to using a single 64bit AXI access."]
    #[inline(always)]
    pub const fn receive_q_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQPtr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ReceiveQPtr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4120usize),
            )
        }
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit, the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
    #[inline(always)]
    pub const fn transmit_q_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::TransmitQPtr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TransmitQPtr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4124usize),
            )
        }
    }

    #[doc = "This register, when read provides details of the status of a receive. Once read, individual bits may be cleared by writing 1 to them. It is not possible to set a bit to 1 by writing to the register."]
    #[inline(always)]
    pub const fn receive_status(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ReceiveStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4128usize),
            )
        }
    }

    #[doc = "If not configured for priority queueing, the GEM generates a single interrupt. This register indicates the source of this interrupt. The corresponding bit in the mask register must be clear for a bit to be set. If any bit is set in this register the ethernet_int signal will be asserted. For test purposes each bit can be set or reset by writing to the interrupt mask register. The default configuration is shown below whereby all bits are reset to zero on read. Changing the validity of the `gem_irq_read_clear define will instead require a one to be written to the appropriate bit in order to clear it. In this mode reading has no affect on the status of the bit."]
    #[inline(always)]
    pub const fn int_status(
        &self,
    ) -> &'static crate::common::Reg<self::IntStatus_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntStatus_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4132usize),
            )
        }
    }

    #[doc = "At reset all interrupts are disabled. Writing a one to the relevant bit location enables the required interrupt. This register is write only and when read will return zero."]
    #[inline(always)]
    pub const fn int_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntEnable_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::IntEnable_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(4136usize),
            )
        }
    }

    #[doc = "Writing a 1 to the relevant bit location disables that particular interrupt. This register is write only and when read will return zero."]
    #[inline(always)]
    pub const fn int_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntDisable_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntDisable_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4140usize),
            )
        }
    }

    #[doc = "The interrupt mask register is a read only register indicating which interrupts are masked. All bits are set at reset and can be reset individually by writing to the interrupt enable register or set individually by writing to the interrupt disable register. Having separate address locations for enable and disable saves the need for performing a read modify write when updating the interrupt mask register. For test purposes there is a write-only function to this register that allows the bits in the interrupt status register to be set or cleared, regardless of the state of the mask register."]
    #[inline(always)]
    pub const fn int_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntMask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntMask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4144usize),
            )
        }
    }

    #[doc = "The PHY maintenance register is implemented as a shift register. Writing to the register starts a shift operation which is signalled as complete when bit-2 is set in the network status register. It takes about 2000 pclk cycles to complete, when MDC is set for pclk divide by 32 in the network configuration register. An interrupt is generated upon completion. During this time, the MSB of the register is output on the MDIO pin and the LSB updated from the MDIO pin with each MDC cycle. This causes transmission of a PHY management frame on MDIO. See Section 22.2.4.5 of the IEEE 802.3 standard. Reading during the shift operation will return the current contents of the shift register. At the end of management operation, the bits will have shifted back to their original locations. For a read operation, the data bits will be updated with data read from the PHY. It is important to write the correct values to the register to ensure a valid PHY management frame is produced. The MDIO interface can read IEEE 802.3 clause 45 PHYs as well as clause 22 PHYs. To read clause 45 PHYs, bit 30 should be written with a 0 rather than a 1. For a description of MDC generation, see Network Configuration Register."]
    #[inline(always)]
    pub const fn phy_management(
        &self,
    ) -> &'static crate::common::Reg<self::PhyManagement_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PhyManagement_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4148usize),
            )
        }
    }

    #[doc = "Received Pause Quantum Register"]
    #[inline(always)]
    pub const fn pause_time(
        &self,
    ) -> &'static crate::common::Reg<self::PauseTime_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PauseTime_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4152usize),
            )
        }
    }

    #[doc = "Transmit Pause Quantum Register"]
    #[inline(always)]
    pub const fn tx_pause_quantum(
        &self,
    ) -> &'static crate::common::Reg<self::TxPauseQuantum_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxPauseQuantum_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4156usize),
            )
        }
    }

    #[doc = "Partial store and forward is only applicable when using the DMA configured in SRAM based packet buffer mode. It is also not available when using multi buffer frames. TX Partial Store and Forward"]
    #[inline(always)]
    pub const fn pbuf_txcutthru(
        &self,
    ) -> &'static crate::common::Reg<self::PbufTxcutthru_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PbufTxcutthru_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4160usize),
            )
        }
    }

    #[doc = "RX Partial Store and Forward"]
    #[inline(always)]
    pub const fn pbuf_rxcutthru(
        &self,
    ) -> &'static crate::common::Reg<self::PbufRxcutthru_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::PbufRxcutthru_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4164usize),
            )
        }
    }

    #[doc = "Maximum Jumbo Frame Size."]
    #[inline(always)]
    pub const fn jumbo_max_length(
        &self,
    ) -> &'static crate::common::Reg<self::JumboMaxLength_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::JumboMaxLength_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4168usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn external_fifo_interface(
        &self,
    ) -> &'static crate::common::Reg<self::ExternalFifoInterface_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ExternalFifoInterface_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4172usize),
            )
        }
    }

    #[doc = "Used to set the maximum amount of outstanding transactions on the AXI bus between AR / R channels and AW / W channels. Cannot be more than the depth of the configured AXI pipeline FIFO (defined in verilog defs.v)"]
    #[inline(always)]
    pub const fn axi_max_pipeline(
        &self,
    ) -> &'static crate::common::Reg<self::AxiMaxPipeline_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::AxiMaxPipeline_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4180usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register will return AHB error."]
    #[inline(always)]
    pub const fn rsc_control(
        &self,
    ) -> &'static crate::common::Reg<self::RscControl_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RscControl_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4184usize),
            )
        }
    }

    #[doc = "Used to moderate the number of transmit and receive complete interrupts issued. With interrupt moderation enabled receive and transmit interrupts are not generated immediately a frame is transmitted or received. Instead when a receive or transmit event occurs a timer is started and the interrupt is asserted after it times out. This limits the frequency with which the CPU receives interrupts. When interrupt moderation is enabled interrupt status bit one is always used for receive and bit 7 is always used for transmit even when priority queuing is enabled. With interrupt moderation 800ns periods are counted. GEM determines what constitutes an 800ns period by looking at the tbi (bit 11), gigabit bit (10) and speed (bit 0) bits in the network configuration register and counting tx_clk cycles. Bit 0 needs to be set to 1 for 100M operation."]
    #[inline(always)]
    pub const fn int_moderation(
        &self,
    ) -> &'static crate::common::Reg<self::IntModeration_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::IntModeration_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4188usize),
            )
        }
    }

    #[doc = "Used to pause transmission after deassertion of tx_lpi_en. Each unit in this register corresponds to 64ns in gigabit mode, 320ns in 100M mode and 3200ns at 10M. After tx_lpi_en is deasserted transmission will pause for the set time."]
    #[inline(always)]
    pub const fn sys_wake_time(
        &self,
    ) -> &'static crate::common::Reg<self::SysWakeTime_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SysWakeTime_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4192usize),
            )
        }
    }

    #[doc = "The unicast hash enable and the multicast hash enable bits in the network configuration register enable the reception of hash matched frames. Hash Register Bottom (31 to 0 bits)"]
    #[inline(always)]
    pub const fn hash_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::HashBottom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HashBottom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4224usize),
            )
        }
    }

    #[doc = "Hash Register Top (63 to 32 bits)"]
    #[inline(always)]
    pub const fn hash_top(
        &self,
    ) -> &'static crate::common::Reg<self::HashTop_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HashTop_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4228usize),
            )
        }
    }

    #[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
    #[inline(always)]
    pub const fn spec_add1_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd1Bottom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd1Bottom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4232usize),
            )
        }
    }

    #[doc = "Specific Address Top"]
    #[inline(always)]
    pub const fn spec_add1_top(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd1Top_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd1Top_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4236usize),
            )
        }
    }

    #[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
    #[inline(always)]
    pub const fn spec_add2_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd2Bottom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd2Bottom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4240usize),
            )
        }
    }

    #[doc = "Specific Address Top"]
    #[inline(always)]
    pub const fn spec_add2_top(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd2Top_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd2Top_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4244usize),
            )
        }
    }

    #[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
    #[inline(always)]
    pub const fn spec_add3_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd3Bottom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd3Bottom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4248usize),
            )
        }
    }

    #[doc = "Specific Address Top"]
    #[inline(always)]
    pub const fn spec_add3_top(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd3Top_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd3Top_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4252usize),
            )
        }
    }

    #[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
    #[inline(always)]
    pub const fn spec_add4_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd4Bottom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd4Bottom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4256usize),
            )
        }
    }

    #[doc = "Specific Address Top"]
    #[inline(always)]
    pub const fn spec_add4_top(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd4Top_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecAdd4Top_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4260usize),
            )
        }
    }

    #[doc = "Type ID Match 1"]
    #[inline(always)]
    pub const fn spec_type1(
        &self,
    ) -> &'static crate::common::Reg<self::SpecType1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecType1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4264usize),
            )
        }
    }

    #[doc = "Type ID Match 2"]
    #[inline(always)]
    pub const fn spec_type2(
        &self,
    ) -> &'static crate::common::Reg<self::SpecType2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecType2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4268usize),
            )
        }
    }

    #[doc = "Type ID Match 3"]
    #[inline(always)]
    pub const fn spec_type3(
        &self,
    ) -> &'static crate::common::Reg<self::SpecType3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecType3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4272usize),
            )
        }
    }

    #[doc = "Type ID Match 4"]
    #[inline(always)]
    pub const fn spec_type4(
        &self,
    ) -> &'static crate::common::Reg<self::SpecType4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SpecType4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4276usize),
            )
        }
    }

    #[doc = "Wake on LAN Register. Presents in design, but feature is not supported."]
    #[inline(always)]
    pub const fn wol_register(
        &self,
    ) -> &'static crate::common::Reg<self::WolRegister_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::WolRegister_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4280usize),
            )
        }
    }

    #[doc = "IPG stretch register"]
    #[inline(always)]
    pub const fn stretch_ratio(
        &self,
    ) -> &'static crate::common::Reg<self::StretchRatio_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::StretchRatio_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4284usize),
            )
        }
    }

    #[doc = "Stacked VLAN Register"]
    #[inline(always)]
    pub const fn stacked_vlan(
        &self,
    ) -> &'static crate::common::Reg<self::StackedVlan_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::StackedVlan_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4288usize),
            )
        }
    }

    #[doc = "Transmit PFC Pause Register"]
    #[inline(always)]
    pub const fn tx_pfc_pause(
        &self,
    ) -> &'static crate::common::Reg<self::TxPfcPause_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxPfcPause_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4292usize),
            )
        }
    }

    #[doc = "Specific Address Mask 1 Bottom (31 to 0 bits)"]
    #[inline(always)]
    pub const fn mask_add1_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::MaskAdd1Bottom_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::MaskAdd1Bottom_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4296usize),
            )
        }
    }

    #[doc = "Specific Address Mask 1 Top (47 to 32 bits)"]
    #[inline(always)]
    pub const fn mask_add1_top(
        &self,
    ) -> &'static crate::common::Reg<self::MaskAdd1Top_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::MaskAdd1Top_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4300usize),
            )
        }
    }

    #[doc = "Receive DMA Data Buffer Address Mask"]
    #[inline(always)]
    pub const fn dma_addr_or_mask(
        &self,
    ) -> &'static crate::common::Reg<self::DmaAddrOrMask_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DmaAddrOrMask_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4304usize),
            )
        }
    }

    #[doc = "PTP RX unicast IP destination address"]
    #[inline(always)]
    pub const fn rx_ptp_unicast(
        &self,
    ) -> &'static crate::common::Reg<self::RxPtpUnicast_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RxPtpUnicast_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4308usize),
            )
        }
    }

    #[doc = "PTP TX unicast IP destination address"]
    #[inline(always)]
    pub const fn tx_ptp_unicast(
        &self,
    ) -> &'static crate::common::Reg<self::TxPtpUnicast_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxPtpUnicast_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4312usize),
            )
        }
    }

    #[doc = "TSU timer comparison value nanoseconds"]
    #[inline(always)]
    pub const fn tsu_nsec_cmp(
        &self,
    ) -> &'static crate::common::Reg<self::TsuNsecCmp_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuNsecCmp_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4316usize),
            )
        }
    }

    #[doc = "TSU timer comparison value seconds (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_sec_cmp(
        &self,
    ) -> &'static crate::common::Reg<self::TsuSecCmp_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuSecCmp_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4320usize),
            )
        }
    }

    #[doc = "TSU timer comparison value seconds (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_msb_sec_cmp(
        &self,
    ) -> &'static crate::common::Reg<self::TsuMsbSecCmp_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuMsbSecCmp_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4324usize),
            )
        }
    }

    #[doc = "PTP Event Frame Transmitted Seconds Register (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_ptp_tx_msb_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPtpTxMsbSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPtpTxMsbSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4328usize),
            )
        }
    }

    #[doc = "PTP Event Frame Received Seconds Register (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_ptp_rx_msb_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPtpRxMsbSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPtpRxMsbSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4332usize),
            )
        }
    }

    #[doc = "PTP Peer Event Frame Transmitted Seconds Register (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_peer_tx_msb_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPeerTxMsbSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPeerTxMsbSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4336usize),
            )
        }
    }

    #[doc = "PTP Peer Event Frame Received Seconds Register (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_peer_rx_msb_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPeerRxMsbSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPeerRxMsbSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4340usize),
            )
        }
    }

    #[doc = "The fill levels for the TX & RX packet buffers can be read using this register, including the fill level for each queue in the TX direction."]
    #[inline(always)]
    pub const fn dpram_fill_dbg(
        &self,
    ) -> &'static crate::common::Reg<self::DpramFillDbg_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DpramFillDbg_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4344usize),
            )
        }
    }

    #[doc = "This register indicates a Cadence module identification number and module revision. The value of this register is read only as defined by `gem_revision_reg_value"]
    #[inline(always)]
    pub const fn revision_reg(
        &self,
    ) -> &'static crate::common::Reg<self::RevisionReg_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RevisionReg_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4348usize),
            )
        }
    }

    #[doc = "Octets Transmitted lower bits (31 to 0 bits)"]
    #[inline(always)]
    pub const fn octets_txed_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::OctetsTxedBottom_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::OctetsTxedBottom_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4352usize),
            )
        }
    }

    #[doc = "Octets Transmitted higher bits (47 to 32 bits)"]
    #[inline(always)]
    pub const fn octets_txed_top(
        &self,
    ) -> &'static crate::common::Reg<self::OctetsTxedTop_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::OctetsTxedTop_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4356usize),
            )
        }
    }

    #[doc = "Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_ok(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxedOk_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxedOk_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4360usize),
            )
        }
    }

    #[doc = "Broadcast Frames Transmitted"]
    #[inline(always)]
    pub const fn broadcast_txed(
        &self,
    ) -> &'static crate::common::Reg<self::BroadcastTxed_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::BroadcastTxed_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4364usize),
            )
        }
    }

    #[doc = "Multicast Frames Transmitted"]
    #[inline(always)]
    pub const fn multicast_txed(
        &self,
    ) -> &'static crate::common::Reg<self::MulticastTxed_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::MulticastTxed_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4368usize),
            )
        }
    }

    #[doc = "Pause Frames Transmitted"]
    #[inline(always)]
    pub const fn pause_frames_txed(
        &self,
    ) -> &'static crate::common::Reg<self::PauseFramesTxed_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PauseFramesTxed_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4372usize),
            )
        }
    }

    #[doc = "64 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_64(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed64_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed64_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4376usize),
            )
        }
    }

    #[doc = "65 to 127 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_65(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed65_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed65_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4380usize),
            )
        }
    }

    #[doc = "128 to 255 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_128(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed128_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed128_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4384usize),
            )
        }
    }

    #[doc = "256 to 511 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_256(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed256_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed256_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4388usize),
            )
        }
    }

    #[doc = "512 to 1023 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_512(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed512_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed512_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4392usize),
            )
        }
    }

    #[doc = "1024 to 1518 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_1024(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed1024_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed1024_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4396usize),
            )
        }
    }

    #[doc = "Greater Than 1518 Byte Frames Transmitted"]
    #[inline(always)]
    pub const fn frames_txed_1519(
        &self,
    ) -> &'static crate::common::Reg<self::FramesTxed1519_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesTxed1519_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4400usize),
            )
        }
    }

    #[doc = "Transmit Under Runs"]
    #[inline(always)]
    pub const fn tx_underruns(
        &self,
    ) -> &'static crate::common::Reg<self::TxUnderruns_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TxUnderruns_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4404usize),
            )
        }
    }

    #[doc = "Single Collision Frames. Presents in design but not support."]
    #[inline(always)]
    pub const fn single_collisions(
        &self,
    ) -> &'static crate::common::Reg<self::SingleCollisions_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SingleCollisions_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4408usize),
            )
        }
    }

    #[doc = "Multiple Collision Frames. Presents in design but not support."]
    #[inline(always)]
    pub const fn multiple_collisions(
        &self,
    ) -> &'static crate::common::Reg<self::MultipleCollisions_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::MultipleCollisions_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4412usize),
            )
        }
    }

    #[doc = "Excessive Collisions.  Presents in design but not support."]
    #[inline(always)]
    pub const fn excessive_collisions(
        &self,
    ) -> &'static crate::common::Reg<self::ExcessiveCollisions_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ExcessiveCollisions_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4416usize),
            )
        }
    }

    #[doc = "Late Collisions.  Presents in design but not support."]
    #[inline(always)]
    pub const fn late_collisions(
        &self,
    ) -> &'static crate::common::Reg<self::LateCollisions_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::LateCollisions_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4420usize),
            )
        }
    }

    #[doc = "Deferred Transmission Frames.  Presents in design but not support."]
    #[inline(always)]
    pub const fn deferred_frames(
        &self,
    ) -> &'static crate::common::Reg<self::DeferredFrames_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DeferredFrames_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4424usize),
            )
        }
    }

    #[doc = "Carrier Sense Errors.  Presents in design but not support."]
    #[inline(always)]
    pub const fn crs_errors(
        &self,
    ) -> &'static crate::common::Reg<self::CrsErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::CrsErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4428usize),
            )
        }
    }

    #[doc = "Octets Received (31 to 0 bits)"]
    #[inline(always)]
    pub const fn octets_rxed_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::OctetsRxedBottom_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::OctetsRxedBottom_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4432usize),
            )
        }
    }

    #[doc = "Octets Received (47 to 32 bits)"]
    #[inline(always)]
    pub const fn octets_rxed_top(
        &self,
    ) -> &'static crate::common::Reg<self::OctetsRxedTop_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::OctetsRxedTop_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4436usize),
            )
        }
    }

    #[doc = "Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_ok(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxedOk_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxedOk_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4440usize),
            )
        }
    }

    #[doc = "Broadcast Frames Received"]
    #[inline(always)]
    pub const fn broadcast_rxed(
        &self,
    ) -> &'static crate::common::Reg<self::BroadcastRxed_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::BroadcastRxed_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4444usize),
            )
        }
    }

    #[doc = "Multicast Frames Received"]
    #[inline(always)]
    pub const fn multicast_rxed(
        &self,
    ) -> &'static crate::common::Reg<self::MulticastRxed_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::MulticastRxed_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4448usize),
            )
        }
    }

    #[doc = "Pause Frames Received"]
    #[inline(always)]
    pub const fn pause_frames_rxed(
        &self,
    ) -> &'static crate::common::Reg<self::PauseFramesRxed_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PauseFramesRxed_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4452usize),
            )
        }
    }

    #[doc = "64 Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_64(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed64_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed64_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4456usize),
            )
        }
    }

    #[doc = "65 to 127 Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_65(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed65_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed65_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4460usize),
            )
        }
    }

    #[doc = "128 to 255 Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_128(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed128_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed128_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4464usize),
            )
        }
    }

    #[doc = "256 to 511 Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_256(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed256_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed256_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4468usize),
            )
        }
    }

    #[doc = "512 to 1023 Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_512(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed512_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed512_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4472usize),
            )
        }
    }

    #[doc = "1024 to 1518 Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_1024(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed1024_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed1024_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4476usize),
            )
        }
    }

    #[doc = "1519 to maximum Byte Frames Received"]
    #[inline(always)]
    pub const fn frames_rxed_1519(
        &self,
    ) -> &'static crate::common::Reg<self::FramesRxed1519_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FramesRxed1519_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4480usize),
            )
        }
    }

    #[doc = "Undersized Frames Received"]
    #[inline(always)]
    pub const fn undersize_frames(
        &self,
    ) -> &'static crate::common::Reg<self::UndersizeFrames_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::UndersizeFrames_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4484usize),
            )
        }
    }

    #[doc = "Oversize Frames Received"]
    #[inline(always)]
    pub const fn excessive_rx_length(
        &self,
    ) -> &'static crate::common::Reg<self::ExcessiveRxLength_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ExcessiveRxLength_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4488usize),
            )
        }
    }

    #[doc = "Jabbers Received"]
    #[inline(always)]
    pub const fn rx_jabbers(
        &self,
    ) -> &'static crate::common::Reg<self::RxJabbers_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxJabbers_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4492usize),
            )
        }
    }

    #[doc = "Frame Check Sequence Errors"]
    #[inline(always)]
    pub const fn fcs_errors(
        &self,
    ) -> &'static crate::common::Reg<self::FcsErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::FcsErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4496usize),
            )
        }
    }

    #[doc = "Length Field Frame Errors"]
    #[inline(always)]
    pub const fn rx_length_errors(
        &self,
    ) -> &'static crate::common::Reg<self::RxLengthErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxLengthErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4500usize),
            )
        }
    }

    #[doc = "Receive Symbol Errors"]
    #[inline(always)]
    pub const fn rx_symbol_errors(
        &self,
    ) -> &'static crate::common::Reg<self::RxSymbolErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxSymbolErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4504usize),
            )
        }
    }

    #[doc = "Alignment Errors"]
    #[inline(always)]
    pub const fn alignment_errors(
        &self,
    ) -> &'static crate::common::Reg<self::AlignmentErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::AlignmentErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4508usize),
            )
        }
    }

    #[doc = "Receive Resource Errors"]
    #[inline(always)]
    pub const fn rx_resource_errors(
        &self,
    ) -> &'static crate::common::Reg<self::RxResourceErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxResourceErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4512usize),
            )
        }
    }

    #[doc = "Receive Overruns"]
    #[inline(always)]
    pub const fn rx_overruns(
        &self,
    ) -> &'static crate::common::Reg<self::RxOverruns_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxOverruns_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4516usize),
            )
        }
    }

    #[doc = "IP Header Checksum Errors"]
    #[inline(always)]
    pub const fn rx_ip_ck_errors(
        &self,
    ) -> &'static crate::common::Reg<self::RxIpCkErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxIpCkErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4520usize),
            )
        }
    }

    #[doc = "TCP Checksum Errors"]
    #[inline(always)]
    pub const fn rx_tcp_ck_errors(
        &self,
    ) -> &'static crate::common::Reg<self::RxTcpCkErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxTcpCkErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4524usize),
            )
        }
    }

    #[doc = "UDP Checksum Errors"]
    #[inline(always)]
    pub const fn rx_udp_ck_errors(
        &self,
    ) -> &'static crate::common::Reg<self::RxUdpCkErrors_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxUdpCkErrors_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4528usize),
            )
        }
    }

    #[doc = "Receive DMA Flushed Packets"]
    #[inline(always)]
    pub const fn auto_flushed_pkts(
        &self,
    ) -> &'static crate::common::Reg<self::AutoFlushedPkts_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::AutoFlushedPkts_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4532usize),
            )
        }
    }

    #[doc = "1588 Timer Increment Register sub nsec"]
    #[inline(always)]
    pub const fn tsu_timer_incr_sub_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuTimerIncrSubNsec_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuTimerIncrSubNsec_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4540usize),
            )
        }
    }

    #[doc = "1588 Timer Seconds Register (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_timer_msb_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuTimerMsbSec_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuTimerMsbSec_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4544usize),
            )
        }
    }

    #[doc = "1588 Timer Sync Strobe Seconds Register (47 to 32 bits)"]
    #[inline(always)]
    pub const fn tsu_strobe_msb_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuStrobeMsbSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuStrobeMsbSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4548usize),
            )
        }
    }

    #[doc = "1588 Timer Sync Strobe Seconds Register (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_strobe_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuStrobeSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuStrobeSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4552usize),
            )
        }
    }

    #[doc = "1588 Timer Sync Strobe Nanoseconds Register"]
    #[inline(always)]
    pub const fn tsu_strobe_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuStrobeNsec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuStrobeNsec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4556usize),
            )
        }
    }

    #[doc = "1588 Timer Seconds Register (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_timer_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuTimerSec_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuTimerSec_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4560usize),
            )
        }
    }

    #[doc = "1588 Timer Nanoseconds Register"]
    #[inline(always)]
    pub const fn tsu_timer_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuTimerNsec_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuTimerNsec_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4564usize),
            )
        }
    }

    #[doc = "This register is used to adjust the value of the timer in the TSU. It allows an integral number of nanoseconds to be added or subtracted from the timer in a one-off operation. This register returns all zeroes when read."]
    #[inline(always)]
    pub const fn tsu_timer_adjust(
        &self,
    ) -> &'static crate::common::Reg<self::TsuTimerAdjust_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::TsuTimerAdjust_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(4568usize),
            )
        }
    }

    #[doc = "1588 Timer Increment Register"]
    #[inline(always)]
    pub const fn tsu_timer_incr(
        &self,
    ) -> &'static crate::common::Reg<self::TsuTimerIncr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TsuTimerIncr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4572usize),
            )
        }
    }

    #[doc = "PTP Event Frame Transmitted Seconds Register (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_ptp_tx_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPtpTxSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPtpTxSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4576usize),
            )
        }
    }

    #[doc = "PTP Event Frame Transmitted Nanoseconds Register"]
    #[inline(always)]
    pub const fn tsu_ptp_tx_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPtpTxNsec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPtpTxNsec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4580usize),
            )
        }
    }

    #[doc = "PTP Event Frame Received Seconds Register (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_ptp_rx_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPtpRxSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPtpRxSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4584usize),
            )
        }
    }

    #[doc = "PTP Event Frame Received Nanoseconds Register"]
    #[inline(always)]
    pub const fn tsu_ptp_rx_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPtpRxNsec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPtpRxNsec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4588usize),
            )
        }
    }

    #[doc = "PTP Peer Event Frame Transmitted Seconds Register (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_peer_tx_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPeerTxSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPeerTxSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4592usize),
            )
        }
    }

    #[doc = "PTP Peer Event Frame Transmitted Nanoseconds Register"]
    #[inline(always)]
    pub const fn tsu_peer_tx_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPeerTxNsec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPeerTxNsec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4596usize),
            )
        }
    }

    #[doc = "PTP Peer Event Frame Received Seconds Register (31 to 0 bits)"]
    #[inline(always)]
    pub const fn tsu_peer_rx_sec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPeerRxSec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPeerRxSec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4600usize),
            )
        }
    }

    #[doc = "PTP Peer Event Frame Received Nanoseconds Register"]
    #[inline(always)]
    pub const fn tsu_peer_rx_nsec(
        &self,
    ) -> &'static crate::common::Reg<self::TsuPeerRxNsec_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TsuPeerRxNsec_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4604usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_control(
        &self,
    ) -> &'static crate::common::Reg<self::PcsControl_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsControl_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4608usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_status(
        &self,
    ) -> &'static crate::common::Reg<self::PcsStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4612usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_an_adv(
        &self,
    ) -> &'static crate::common::Reg<self::PcsAnAdv_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsAnAdv_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4624usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_an_lp_base(
        &self,
    ) -> &'static crate::common::Reg<self::PcsAnLpBase_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsAnLpBase_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4628usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_an_exp(
        &self,
    ) -> &'static crate::common::Reg<self::PcsAnExp_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsAnExp_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4632usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_an_np_tx(
        &self,
    ) -> &'static crate::common::Reg<self::PcsAnNpTx_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsAnNpTx_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4636usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_an_lp_np(
        &self,
    ) -> &'static crate::common::Reg<self::PcsAnLpNp_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsAnLpNp_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4640usize),
            )
        }
    }

    #[doc = "Not presents. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn pcs_an_ext_status(
        &self,
    ) -> &'static crate::common::Reg<self::PcsAnExtStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::PcsAnExtStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4668usize),
            )
        }
    }

    #[doc = "Transmit Pause Quantum Register 1"]
    #[inline(always)]
    pub const fn tx_pause_quantum1(
        &self,
    ) -> &'static crate::common::Reg<self::TxPauseQuantum1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxPauseQuantum1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4704usize),
            )
        }
    }

    #[doc = "Transmit Pause Quantum Register 2"]
    #[inline(always)]
    pub const fn tx_pause_quantum2(
        &self,
    ) -> &'static crate::common::Reg<self::TxPauseQuantum2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxPauseQuantum2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4708usize),
            )
        }
    }

    #[doc = "Transmit Pause Quantum Register 3"]
    #[inline(always)]
    pub const fn tx_pause_quantum3(
        &self,
    ) -> &'static crate::common::Reg<self::TxPauseQuantum3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxPauseQuantum3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4712usize),
            )
        }
    }

    #[doc = "Received LPI transitions"]
    #[inline(always)]
    pub const fn rx_lpi(&self) -> &'static crate::common::Reg<self::RxLpi_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxLpi_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4720usize),
            )
        }
    }

    #[doc = "Received LPI time"]
    #[inline(always)]
    pub const fn rx_lpi_time(
        &self,
    ) -> &'static crate::common::Reg<self::RxLpiTime_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::RxLpiTime_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4724usize),
            )
        }
    }

    #[doc = "Transmit LPI transitions"]
    #[inline(always)]
    pub const fn tx_lpi(&self) -> &'static crate::common::Reg<self::TxLpi_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TxLpi_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4728usize),
            )
        }
    }

    #[doc = "Transmit LPI time"]
    #[inline(always)]
    pub const fn tx_lpi_time(
        &self,
    ) -> &'static crate::common::Reg<self::TxLpiTime_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TxLpiTime_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4732usize),
            )
        }
    }

    #[doc = "Design Configuration Register 1"]
    #[inline(always)]
    pub const fn designcfg_debug1(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug1_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug1_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4736usize),
            )
        }
    }

    #[doc = "Design Configuration Register 2"]
    #[inline(always)]
    pub const fn designcfg_debug2(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug2_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug2_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4740usize),
            )
        }
    }

    #[doc = "Design Configuration Register 3"]
    #[inline(always)]
    pub const fn designcfg_debug3(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4744usize),
            )
        }
    }

    #[doc = "Design Configuration Register 4"]
    #[inline(always)]
    pub const fn designcfg_debug4(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug4_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug4_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4748usize),
            )
        }
    }

    #[doc = "Design Configuration Register 5"]
    #[inline(always)]
    pub const fn designcfg_debug5(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug5_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug5_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4752usize),
            )
        }
    }

    #[doc = "Design Configuration Register 6"]
    #[inline(always)]
    pub const fn designcfg_debug6(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug6_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug6_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4756usize),
            )
        }
    }

    #[doc = "Design Configuration Register 7"]
    #[inline(always)]
    pub const fn designcfg_debug7(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug7_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug7_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4760usize),
            )
        }
    }

    #[doc = "Design Configuration Register 8"]
    #[inline(always)]
    pub const fn designcfg_debug8(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug8_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug8_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4764usize),
            )
        }
    }

    #[doc = "Design Configuration Register 9"]
    #[inline(always)]
    pub const fn designcfg_debug9(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug9_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug9_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4768usize),
            )
        }
    }

    #[doc = "Design Configuration Register 10"]
    #[inline(always)]
    pub const fn designcfg_debug10(
        &self,
    ) -> &'static crate::common::Reg<self::DesigncfgDebug10_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DesigncfgDebug10_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4772usize),
            )
        }
    }

    #[doc = "Specific address registers 5 ~ 36 doesn\'t present. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn spec_add5_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd5Bottom_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SpecAdd5Bottom_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4864usize),
            )
        }
    }

    #[doc = "Specific address registers 5 ~ 36 doesn\'t present. Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn spec_add5_top(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd5Top_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SpecAdd5Top_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4868usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn spec_add36_bottom(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd36Bottom_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SpecAdd36Bottom_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5112usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn spec_add36_top(
        &self,
    ) -> &'static crate::common::Reg<self::SpecAdd36Top_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::SpecAdd36Top_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5116usize),
            )
        }
    }

    #[doc = "Priority queue Interrupt Status Register"]
    #[inline(always)]
    pub const fn int_q1_status(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ1Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ1Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5120usize),
            )
        }
    }

    #[doc = "Priority queue Interrupt Status Register"]
    #[inline(always)]
    pub const fn int_q2_status(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ2Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ2Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5124usize),
            )
        }
    }

    #[doc = "int_q3_status to int_q15_status doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q3_status(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ3Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ3Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5128usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q15_status(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ15Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ15Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5176usize),
            )
        }
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
    #[inline(always)]
    pub const fn transmit_q1_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::TransmitQ1Ptr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TransmitQ1Ptr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5184usize),
            )
        }
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
    #[inline(always)]
    pub const fn transmit_q2_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::TransmitQ2Ptr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TransmitQ2Ptr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5188usize),
            )
        }
    }

    #[doc = "transmit_q3_ptr to transmit_q15_ptr doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn transmit_q3_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::TransmitQ3Ptr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TransmitQ3Ptr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5192usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn transmit_q15_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::TransmitQ15Ptr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TransmitQ15Ptr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5240usize),
            )
        }
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
    #[inline(always)]
    pub const fn receive_q1_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQ1Ptr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ReceiveQ1Ptr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5248usize),
            )
        }
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
    #[inline(always)]
    pub const fn receive_q2_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQ2Ptr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ReceiveQ2Ptr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5252usize),
            )
        }
    }

    #[doc = "Not presents.  Start address register doesn\'t present for queue3 ~ queue7."]
    #[inline(always)]
    pub const fn receive_q3_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQ3Ptr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ReceiveQ3Ptr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5256usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn receive_q7_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQ7Ptr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ReceiveQ7Ptr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5272usize),
            )
        }
    }

    #[doc = "Receive Buffer queue 1 Size"]
    #[inline(always)]
    pub const fn dma_rxbuf_size_q1(
        &self,
    ) -> &'static crate::common::Reg<self::DmaRxbufSizeQ1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DmaRxbufSizeQ1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5280usize),
            )
        }
    }

    #[doc = "Receive Buffer queue 2 Size"]
    #[inline(always)]
    pub const fn dma_rxbuf_size_q2(
        &self,
    ) -> &'static crate::common::Reg<self::DmaRxbufSizeQ2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::DmaRxbufSizeQ2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5284usize),
            )
        }
    }

    #[doc = "dma_rxbuf_size_q3 to dma_rxbuf_size_q7 doesn\'t present."]
    #[inline(always)]
    pub const fn dma_rxbuf_size_q3(
        &self,
    ) -> &'static crate::common::Reg<self::DmaRxbufSizeQ3_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DmaRxbufSizeQ3_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5288usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn dma_rxbuf_size_q7(
        &self,
    ) -> &'static crate::common::Reg<self::DmaRxbufSizeQ7_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DmaRxbufSizeQ7_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5304usize),
            )
        }
    }

    #[doc = "The IdleSlope value is defined as the rate of change of credit when a packet is waiting to be sent. This must not exceed the portTransmitRate which is dependent on the speed of operation, eg, portTranmsitRate. 1Gb/s = 32\'h07735940 (125 Mbytes/s), 100Mb/sec = 32\'h017D7840 (25 Mnibbles/s), 10Mb/sec = 32\'h002625A0 (2.5 Mnibbles/s). If 50 percent of bandwidth was to be allocated to a particular queue in 1Gb/sec mode then the IdleSlope value for that queue would be calculated as 32\'h07735940/2. Note that Credit-Based Shaping should be disabled prior to updating the IdleSlope values. As another example, for a 1722 audio packet with a payload of 6 samples per channel, the packet size would be 7 (preamble) + 1 (SFD) + 50 (packet header) + 6x4x2(payload) + 4 (CRC) = 110 bytes. For a rate of 8000 packets per second, the desired rate would 110 x 8000 bytes per second, so the programmed idleSlope value would be 880000 for a 1Gb/s connection, or 1760000 for a 100Mb/s or 10Mbs connection. See Figure 6.3 in the IEEE 1722 standard. In practice, the actual transmission rate will be vary slightly from that calculated. In this case, the idleSlope value should be recalibrated based on the variance between the measured and expected rate, and in this case very accurate transmission rates can be achieved."]
    #[inline(always)]
    pub const fn cbs_control(
        &self,
    ) -> &'static crate::common::Reg<self::CbsControl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CbsControl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5308usize),
            )
        }
    }

    #[doc = "queue A is the highest priority queue. This would be queue 8 in an 8 queue configuration."]
    #[inline(always)]
    pub const fn cbs_idleslope_q_a(
        &self,
    ) -> &'static crate::common::Reg<self::CbsIdleslopeQA_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CbsIdleslopeQA_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5312usize),
            )
        }
    }

    #[doc = "queue B is the 2nd highest priority queue. This would be queue 7 in an 8 queue configuration."]
    #[inline(always)]
    pub const fn cbs_idleslope_q_b(
        &self,
    ) -> &'static crate::common::Reg<self::CbsIdleslopeQB_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CbsIdleslopeQB_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5316usize),
            )
        }
    }

    #[doc = "Upper 32 bits of transmit buffer descriptor queue base address."]
    #[inline(always)]
    pub const fn upper_tx_q_base_addr(
        &self,
    ) -> &'static crate::common::Reg<self::UpperTxQBaseAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UpperTxQBaseAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5320usize),
            )
        }
    }

    #[doc = "TX BD control register"]
    #[inline(always)]
    pub const fn tx_bd_control(
        &self,
    ) -> &'static crate::common::Reg<self::TxBdControl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxBdControl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5324usize),
            )
        }
    }

    #[doc = "RX BD control register"]
    #[inline(always)]
    pub const fn rx_bd_control(
        &self,
    ) -> &'static crate::common::Reg<self::RxBdControl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RxBdControl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5328usize),
            )
        }
    }

    #[doc = "Upper 32 bits of receive buffer descriptor queue base address."]
    #[inline(always)]
    pub const fn upper_rx_q_base_addr(
        &self,
    ) -> &'static crate::common::Reg<self::UpperRxQBaseAddr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UpperRxQBaseAddr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5332usize),
            )
        }
    }

    #[doc = "Hidden register"]
    #[inline(always)]
    pub const fn hidden_reg0(
        &self,
    ) -> &'static crate::common::Reg<self::HiddenReg0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HiddenReg0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5344usize),
            )
        }
    }

    #[doc = "Hidden register"]
    #[inline(always)]
    pub const fn hidden_reg1(
        &self,
    ) -> &'static crate::common::Reg<self::HiddenReg1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HiddenReg1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5348usize),
            )
        }
    }

    #[doc = "Hidden register"]
    #[inline(always)]
    pub const fn hidden_reg2(
        &self,
    ) -> &'static crate::common::Reg<self::HiddenReg2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HiddenReg2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5352usize),
            )
        }
    }

    #[doc = "Hidden register"]
    #[inline(always)]
    pub const fn hidden_reg3(
        &self,
    ) -> &'static crate::common::Reg<self::HiddenReg3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HiddenReg3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5356usize),
            )
        }
    }

    #[doc = "Hidden register"]
    #[inline(always)]
    pub const fn hidden_reg4(
        &self,
    ) -> &'static crate::common::Reg<self::HiddenReg4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HiddenReg4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5368usize),
            )
        }
    }

    #[doc = "Hidden register"]
    #[inline(always)]
    pub const fn hidden_reg5(
        &self,
    ) -> &'static crate::common::Reg<self::HiddenReg5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::HiddenReg5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5372usize),
            )
        }
    }

    #[doc = "Screening type 1 registers are used to allocate up to 16 priority queues to received frames based on certain IP or UDP fields of incoming frames. Firstly, when DS/TC match enable is set (bit 28), the DS (Differentiated Services) field of the received IPv4 header or TCfield (traffic class) of IPv6 headers are matched against bits 11 to 4. Secondly, when UDP port match enable is set (bit 29), the UDP Destination Port of the received UDP frame is matched against bits 27 to 12. Both UDP and DS/TC matching can be enabled simultaneously or individually. If a match is successful, then the queue value programmed in bits 2 to 0 is allocated to the frame. The required number of Type 1 screening registers is configured in the gem defines file. Up to 16 type 1 screening registers have been allocated APB address space between 0x500 and 0x53C."]
    #[inline(always)]
    pub const fn screening_type_1_register_0(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5376usize),
            )
        }
    }

    #[doc = "screening type 1 register 1, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_1(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5380usize),
            )
        }
    }

    #[doc = "screening type 1 register 2, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_2(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5384usize),
            )
        }
    }

    #[doc = "screening type 1 register 3, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_3(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5388usize),
            )
        }
    }

    #[doc = "screening type 1 register 4, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_4(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5392usize),
            )
        }
    }

    #[doc = "screening type 1 register 5, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_5(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5396usize),
            )
        }
    }

    #[doc = "screening type 1 register 6, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_6(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5400usize),
            )
        }
    }

    #[doc = "screening type 1 register 7, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_7(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5404usize),
            )
        }
    }

    #[doc = "screening type 1 register 8, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_8(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register8_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register8_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5408usize),
            )
        }
    }

    #[doc = "screening type 1 register 9, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_9(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register9_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register9_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5412usize),
            )
        }
    }

    #[doc = "screening type 1 register 10, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_10(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register10_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register10_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5416usize),
            )
        }
    }

    #[doc = "screening type 1 register 11, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_11(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register11_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register11_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5420usize),
            )
        }
    }

    #[doc = "screening type 1 register 12, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_12(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register12_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register12_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5424usize),
            )
        }
    }

    #[doc = "screening type 1 register 13, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_13(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register13_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register13_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5428usize),
            )
        }
    }

    #[doc = "screening type 1 register 14, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_14(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register14_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register14_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5432usize),
            )
        }
    }

    #[doc = "screening type 1 register 15, same as screening_type_1_register_0"]
    #[inline(always)]
    pub const fn screening_type_1_register_15(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType1Register15_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType1Register15_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5436usize),
            )
        }
    }

    #[doc = "Screener Type 2 match registers operate independently of screener type 1 registers and offer additional match capabilities, extending the capabilities into vendor specific protocols."]
    #[inline(always)]
    pub const fn screening_type_2_register_0(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5440usize),
            )
        }
    }

    #[doc = "screening type 2 register 1, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_1(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5444usize),
            )
        }
    }

    #[doc = "screening type 2 register 2, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_2(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register2_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register2_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5448usize),
            )
        }
    }

    #[doc = "screening type 2 register 3, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_3(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5452usize),
            )
        }
    }

    #[doc = "screening type 2 register 4, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_4(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register4_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register4_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5456usize),
            )
        }
    }

    #[doc = "screening type 2 register 5, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_5(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register5_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register5_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5460usize),
            )
        }
    }

    #[doc = "screening type 2 register 6, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_6(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register6_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register6_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5464usize),
            )
        }
    }

    #[doc = "screening type 2 register 7, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_7(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5468usize),
            )
        }
    }

    #[doc = "screening type 2 register 8, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_8(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register8_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register8_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5472usize),
            )
        }
    }

    #[doc = "screening type 2 register 9, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_9(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register9_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register9_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5476usize),
            )
        }
    }

    #[doc = "screening type 2 register 10, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_10(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register10_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register10_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5480usize),
            )
        }
    }

    #[doc = "screening type 2 register 11, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_11(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register11_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register11_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5484usize),
            )
        }
    }

    #[doc = "screening type 2 register 12, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_12(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register12_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register12_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5488usize),
            )
        }
    }

    #[doc = "screening type 2 register 13, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_13(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register13_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register13_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5492usize),
            )
        }
    }

    #[doc = "screening type 2 register 14, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_14(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register14_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register14_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5496usize),
            )
        }
    }

    #[doc = "screening type 2 register 15, same as screening_type_2_register_0"]
    #[inline(always)]
    pub const fn screening_type_2_register_15(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2Register15_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ScreeningType2Register15_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5500usize),
            )
        }
    }

    #[doc = "This register controls the transmit scheduling algorithm the user can select for each active transmit queue. By default all queues are initialized to fixed priority, with the top indexed queue having overall priority"]
    #[inline(always)]
    pub const fn tx_sched_ctrl(
        &self,
    ) -> &'static crate::common::Reg<self::TxSchedCtrl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxSchedCtrl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5504usize),
            )
        }
    }

    #[doc = "This register holds the DWRR weighting value or the ETS bandwidth percentage value used by the transmit scheduler for queues 0 to 3."]
    #[inline(always)]
    pub const fn bw_rate_limit_q0to3(
        &self,
    ) -> &'static crate::common::Reg<self::BwRateLimitQ0To3_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BwRateLimitQ0To3_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5520usize),
            )
        }
    }

    #[doc = "Not presents. EMAC has only 3 queues.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn bw_rate_limit_q4to7(
        &self,
    ) -> &'static crate::common::Reg<self::BwRateLimitQ4To7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BwRateLimitQ4To7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5524usize),
            )
        }
    }

    #[doc = "Not presents. EMAC has only 3 queues.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn bw_rate_limit_q8to11(
        &self,
    ) -> &'static crate::common::Reg<self::BwRateLimitQ8To11_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::BwRateLimitQ8To11_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5528usize),
            )
        }
    }

    #[doc = "Not presents. EMAC has only 3 queues.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn bw_rate_limit_q12to15(
        &self,
    ) -> &'static crate::common::Reg<self::BwRateLimitQ12To15_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::BwRateLimitQ12To15_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5532usize),
            )
        }
    }

    #[doc = "This register allows the user to distribute the Transmit SRAM used by the DMA across the priority queues, for queues 0 to 7. The SRAM itself is split into a number of evenly sized segments (this is defined in the verilog configuration defs file - for the configuration used to generate this register description, the total number of segments was set to \'16\'). Those segments can then be freely distributed across the active queues, in powers of 2. I.e. a value of 0 would mean 1 segment has been allocated to the queue. A value of 1 would mean 2 segments, a value of 2 means 4 segments and so on. The reset values of these registers are defined in the configuration defs file."]
    #[inline(always)]
    pub const fn tx_q_seg_alloc_q0to7(
        &self,
    ) -> &'static crate::common::Reg<self::TxQSegAllocQ0To7_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TxQSegAllocQ0To7_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5536usize),
            )
        }
    }

    #[doc = "Not presents.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn tx_q_seg_alloc_q8to15(
        &self,
    ) -> &'static crate::common::Reg<self::TxQSegAllocQ8To15_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::TxQSegAllocQ8To15_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5540usize),
            )
        }
    }

    #[doc = "receive_q8_ptr to receive_q15_ptr doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn receive_q8_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQ8Ptr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ReceiveQ8Ptr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5568usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn receive_q15_ptr(
        &self,
    ) -> &'static crate::common::Reg<self::ReceiveQ15Ptr_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ReceiveQ15Ptr_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5596usize),
            )
        }
    }

    #[doc = "dma_rxbuf_size_q8 to dma_rxbuf_size_q15 doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn dma_rxbuf_size_q8(
        &self,
    ) -> &'static crate::common::Reg<self::DmaRxbufSizeQ8_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DmaRxbufSizeQ8_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5600usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn dma_rxbuf_size_q15(
        &self,
    ) -> &'static crate::common::Reg<self::DmaRxbufSizeQ15_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DmaRxbufSizeQ15_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5628usize),
            )
        }
    }

    #[doc = "At reset all interrupts are disabled. Writing a one to the relevant bit location enables the required interrupt. This register is write only and when read will return zero."]
    #[inline(always)]
    pub const fn int_q1_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ1Enable_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::IntQ1Enable_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(5632usize),
            )
        }
    }

    #[doc = "At reset all interrupts are disabled. Writing a one to the relevant bit location enables the required interrupt. This register is write only and when read will return zero."]
    #[inline(always)]
    pub const fn int_q2_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ2Enable_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::IntQ2Enable_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(5636usize),
            )
        }
    }

    #[doc = "int_q3_enable to int_q7_enable doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q3_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ3Enable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ3Enable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5640usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q7_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ7Enable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ7Enable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5656usize),
            )
        }
    }

    #[doc = "Writing a 1 to the relevant bit location disables that particular interrupt. This register is write only and when read will return zero."]
    #[inline(always)]
    pub const fn int_q1_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ1Disable_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::IntQ1Disable_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(5664usize),
            )
        }
    }

    #[doc = "Writing a 1 to the relevant bit location disables that particular interrupt. This register is write only and when read will return zero."]
    #[inline(always)]
    pub const fn int_q2_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ2Disable_SPEC, crate::common::W> {
        unsafe {
            crate::common::Reg::<self::IntQ2Disable_SPEC, crate::common::W>::from_ptr(
                self._svd2pac_as_ptr().add(5668usize),
            )
        }
    }

    #[doc = "int_q3_disable to int_q7_disable doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q3_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ3Disable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ3Disable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5672usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q7_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ7Disable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ7Disable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5688usize),
            )
        }
    }

    #[doc = "The interrupt mask register is a read only register indicating which interrupts are masked. All bits are set at reset and can be reset individually by writing to the interrupt enable register or set individually by writing to the interrupt disable register. Having separate address locations for enable and disable saves the need for performing a read modify write when updating the interrupt mask register. For test purposes there is a write-only function to this register that allows the bits in the interrupt status register to be set or cleared, regardless of the state of the mask register."]
    #[inline(always)]
    pub const fn int_q1_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ1Mask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ1Mask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5696usize),
            )
        }
    }

    #[doc = "The interrupt mask register is a read only register indicating which interrupts are masked. All bits are set at reset and can be reset individually by writing to the interrupt enable register or set individually by writing to the interrupt disable register. Having separate address locations for enable and disable saves the need for performing a read modify write when updating the interrupt mask register. For test purposes there is a write-only function to this register that allows the bits in the interrupt status register to be set or cleared, regardless of the state of the mask register."]
    #[inline(always)]
    pub const fn int_q2_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ2Mask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ2Mask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5700usize),
            )
        }
    }

    #[doc = "int_q3_mask to int_q7_mask doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q3_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ3Mask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ3Mask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5704usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q7_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ7Mask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ7Mask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5720usize),
            )
        }
    }

    #[doc = "int_q8_enable to int_q15_enable doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q8_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ8Enable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ8Enable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5728usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q15_enable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ15Enable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ15Enable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5756usize),
            )
        }
    }

    #[doc = "int_q8_disable to int_q15_disable doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q8_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ8Disable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ8Disable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5760usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q15_disable(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ15Disable_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ15Disable_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5788usize),
            )
        }
    }

    #[doc = "int_q8_mask to int_q15_mask doesn\'t present.  Access to the register returns AHB error."]
    #[inline(always)]
    pub const fn int_q8_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ8Mask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ8Mask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5792usize),
            )
        }
    }

    #[doc = "Not presents."]
    #[inline(always)]
    pub const fn int_q15_mask(
        &self,
    ) -> &'static crate::common::Reg<self::IntQ15Mask_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::IntQ15Mask_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5820usize),
            )
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_0(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg0_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg0_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5856usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_1(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg1_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg1_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5860usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_2(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg2_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg2_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5864usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_3(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg3_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg3_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5868usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_4(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg4_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg4_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5872usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_5(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg5_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg5_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5876usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_6(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg6_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg6_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5880usize))
        }
    }

    #[doc = "Ethertype Register"]
    #[inline(always)]
    pub const fn screening_type_2_ethertype_reg_7(
        &self,
    ) -> &'static crate::common::Reg<self::ScreeningType2EthertypeReg7_SPEC, crate::common::RW>
    {
        unsafe {
            crate::common::Reg::<self::ScreeningType2EthertypeReg7_SPEC, crate::common::RW>::from_ptr(self._svd2pac_as_ptr().add(5884usize))
        }
    }

    #[doc = "\'Compare A, B and C fields of the screener type 2 match register are pointers to a pool of up to 32 compare registers. If enabled the compare is true if the data at the OFFSET into the frame, ANDed with the MASK Value if the mask is enabled, is equal to the COMPARE Value. Either a 16 bit comparison or a 32 bit comparison is done. This selection is made via the associated compare word1 register bit 9. If a 16 bit comparison is selected, then a 16 bit mask is also available to the user to select which bits should be compared. If the 32 bit compare option is selected, then no mask is available. The byte at the OFFSET number of bytes from the index start is compared thru bits 7 to 0 of the configured VALUE. The byte at the OFFSET number of bytes + 1 from the index start is compared thru bits 15 to 8 of the configured VALUE and so on. The OFFSET can be configured to be from 0 to 127 bytes from either the start of the frame, the byte following the therType field (last EtherType in the header if the frame is VLAN tagged), the byte following the IP header (IPv4 or IPv6) or from the byte following the start of the TCP/UDP header. The required number of Type 2 screening registers up to a maximum of 32 is configurable in the gem defines file and have been allocated APB address space between 0x700 and 0x7fc. Note. when using RX Partial Store and Forward mode and priority queues, the frame offset must be less than the Partial Store and Forward watermark. If the offset is higher than the watermark value it\'s not possible to identify the priority queue before the frame is sent to the AMBA interface, and an incorrect priority queue may be used. \'"]
    #[inline(always)]
    pub const fn type2_compare_0_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare0Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare0Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5888usize),
            )
        }
    }

    #[doc = "\'Type2 Compare Word 1\'"]
    #[inline(always)]
    pub const fn type2_compare_0_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare0Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare0Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5892usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_1_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare1Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare1Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5896usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_1_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare1Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare1Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5900usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_2_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare2Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare2Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5904usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_2_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare2Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare2Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5908usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_3_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare3Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare3Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5912usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_3_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare3Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare3Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5916usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_4_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare4Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare4Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5920usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_4_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare4Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare4Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5924usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_5_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare5Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare5Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5928usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_5_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare5Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare5Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5932usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_6_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare6Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare6Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5936usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_6_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare6Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare6Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5940usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_7_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare7Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare7Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5944usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_7_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare7Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare7Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5948usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_8_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare8Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare8Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5952usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_8_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare8Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare8Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5956usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_9_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare9Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare9Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5960usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_9_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare9Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare9Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5964usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_10_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare10Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare10Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5968usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_10_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare10Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare10Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5972usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_11_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare11Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare11Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5976usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_11_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare11Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare11Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5980usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_12_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare12Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare12Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5984usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_12_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare12Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare12Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5988usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_13_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare13Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare13Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5992usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_13_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare13Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare13Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5996usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_14_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare14Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare14Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6000usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_14_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare14Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare14Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6004usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_15_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare15Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare15Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6008usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_15_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare15Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare15Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6012usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_16_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare16Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare16Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6016usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_16_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare16Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare16Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6020usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_17_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare17Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare17Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6024usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_17_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare17Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare17Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6028usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_18_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare18Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare18Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6032usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_18_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare18Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare18Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6036usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_19_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare19Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare19Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6040usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_19_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare19Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare19Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6044usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_20_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare20Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare20Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6048usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_20_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare20Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare20Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6052usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_21_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare21Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare21Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6056usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_21_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare21Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare21Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6060usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_22_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare22Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare22Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6064usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_22_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare22Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare22Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6068usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_23_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare23Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare23Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6072usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_23_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare23Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare23Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6076usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_24_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare24Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare24Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6080usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_24_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare24Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare24Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6084usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_25_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare25Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare25Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6088usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_25_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare25Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare25Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6092usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_26_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare26Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare26Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6096usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_26_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare26Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare26Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6100usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_27_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare27Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare27Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6104usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_27_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare27Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare27Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6108usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_28_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare28Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare28Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6112usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_28_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare28Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare28Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6116usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_29_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare29Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare29Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6120usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_29_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare29Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare29Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6124usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_30_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare30Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare30Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6128usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_30_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare30Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare30Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6132usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_0"]
    #[inline(always)]
    pub const fn type2_compare_31_word_0(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare31Word0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare31Word0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6136usize),
            )
        }
    }

    #[doc = "same as type2_compare_0_word_1"]
    #[inline(always)]
    pub const fn type2_compare_31_word_1(
        &self,
    ) -> &'static crate::common::Reg<self::Type2Compare31Word1_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Type2Compare31Word1_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6140usize),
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

#[doc = "EMAC Control Register"]
pub type Ctl = crate::RegValueT<Ctl_SPEC>;

impl Ctl {
    #[doc = "Set ethernet mode. The speed of 10M/100M/1G is selected by programming NETWORK_CONFIG after IP is enabled.\nThe field also specifies the clock source of internal transmit clock and receive clock domain."]
    #[inline(always)]
    pub fn eth_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ctl::EthMode,
        ctl::EthMode,
        Ctl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ctl::EthMode,
            ctl::EthMode,
            Ctl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Select the source for reference clock.\n0: Reference clock comes from ref_clk input port (HSIO).\n1: Reference clock comes from an internal clock source (PLL)."]
    #[inline(always)]
    pub fn refclk_src_sel(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Specify the reference clock divider. Integer division by (1+REFCLK_DIV). Allows for integer divisions in the range \\[1, 256\\]."]
    #[inline(always)]
    pub fn refclk_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Ctl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "EMAC enable:\n\'0\': Disabled.\n\'1\': Enabled."]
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
pub mod ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct EthMode_SPEC;
    pub type EthMode = crate::EnumBitfieldStruct<u8, EthMode_SPEC>;
    impl EthMode {
        #[doc = "MII mode (10/100MHz speed is determined by NETWORK_CONFIG\\[0\\])."]
        pub const MII: Self = Self::new(0);

        #[doc = "GMII mode (NETWORK_CONFIG\\[10\\] must be set to enable 1G operation)."]
        pub const GMII: Self = Self::new(1);

        #[doc = "RGMII mode (10M/100M/1G speed is determined by NETWORK_CONFIG\\[10\\] and NETWORK_CONFIG\\[0\\])."]
        pub const RGMII: Self = Self::new(2);

        #[doc = "RMII mode (10M/100M speed is determined by NETWORK_CONFIG\\[0\\])."]
        pub const RMII: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status_SPEC;
impl crate::sealed::RegSpec for Status_SPEC {
    type DataType = u32;
}

#[doc = "EMAC Status Register"]
pub type Status = crate::RegValueT<Status_SPEC>;

impl Status {
    #[doc = "Identifies that PFC priority based pause flow control has been negotiated.\n0  - No PFC priority based pause frames have yet been received, flow control is being handled using classic 802.3 pause frames.\n1  - At least one PFC priority based pause frames has been received. All subsequent 802.3 pause frames will be dropped."]
    #[inline(always)]
    pub fn pfc_negotiate(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Each bit corresponds to a priority indicated within the PFC priority based pause frame.\nEach bit is set when a PFC priority based pause frame has been received, and the associated priority pause time quantum is non-zero. Each bit is cleared when the associated pause time identified by the received pause time quantum has elapsed."]
    #[inline(always)]
    pub fn rx_pfc_paused(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Status_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Status_SPEC,crate::common::R>::from_register(self,0)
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
pub struct NetworkControl_SPEC;
impl crate::sealed::RegSpec for NetworkControl_SPEC {
    type DataType = u32;
}

#[doc = "The network control register contains general MAC control functions for both receiver and transmitter."]
pub type NetworkControl = crate::RegValueT<NetworkControl_SPEC>;

impl NetworkControl {
    #[doc = "Not used."]
    #[inline(always)]
    pub fn loopback(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Not used."]
    #[inline(always)]
    pub fn loopback_local(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn enable_receive(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn enable_transmit(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn man_port_en(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn clear_all_stats_regs(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn inc_all_stats_regs(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn stats_write_en(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn back_pressure(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_start_pclk(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<9,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_halt_pclk(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<10,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_pause_frame_req(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_pause_frame_zero(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<12,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_13(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, NetworkControl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,NetworkControl_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_14(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, NetworkControl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,NetworkControl_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn store_rx_ts(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<15,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pfc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_pfc_priority_based_pause_frame(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<17,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn flush_rx_pkt_pclk(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, NetworkControl_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<18,1,0,NetworkControl_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_lpi_en(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_unicast_ena(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<20,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn alt_sgmii_mode(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<21,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn store_udp_offset(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<22,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ext_tsu_port_enable(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, NetworkControl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23,1,0,NetworkControl_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn one_step_sync_mode(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pfc_ctrl(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable external selection of receive queue. When this bit is high the ext_match1, ext_match2, ext_match3 and ext_match4 inputs will determine which receive queue a frame is routed to. This will be the case regardless of the state of the external address match enable bit 9 of the network config register. Note that receive frames will be dropped unless they are matched by the internal frame filtering functionality. If the external address match enable bit 9 in the network config register is set frames may be matched by an external address match filter as long as one of the ext_match1, ext_match2, ext_match3 and ext_match4 inputs is asserted early enough. When set EXT_RXQ_SEL_EN takes precedence over the existing screener functionality. This bit is only relevant if priority queuing is configured.\nNote: ext_match1, ext_match2, ext_match_3 and ext_match4 inputs are fixed to 0 internally."]
    #[inline(always)]
    pub fn ext_rxq_sel_en(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn oss_correction_field(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sel_mii_on_rgmii(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn two_pt_five_gig(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ifg_eats_qav_credit(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, NetworkControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,NetworkControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ext_rxq_rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, NetworkControl_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,NetworkControl_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for NetworkControl {
    #[inline(always)]
    fn default() -> NetworkControl {
        <crate::RegValueT<NetworkControl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct NetworkConfig_SPEC;
impl crate::sealed::RegSpec for NetworkConfig_SPEC {
    type DataType = u32;
}

#[doc = "The network configuration register contains functions for setting the mode of operation for the Gigabit Ethernet MAC."]
pub type NetworkConfig = crate::RegValueT<NetworkConfig_SPEC>;

impl NetworkConfig {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn speed(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Full duplex - if set to logic one, the transmit block ignores the state of collision and carrier sense and allows receive while transmitting."]
    #[inline(always)]
    pub fn full_duplex(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn discard_non_vlan_frames(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Jumbo frames - set to one to enable jumbo frames up to 10,240 bytes to be accepted. The default length is 10,240 bytes."]
    #[inline(always)]
    pub fn jumbo_frames(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn copy_all_frames(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn no_broadcast(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn multicast_hash_enable(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn unicast_hash_enable(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_1536_byte_frames(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn external_address_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn gigabit_mode_enable(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pcs_select(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Retry test - must be set to zero for normal operation. If set to one the backoff between collisions will always be one slot time. Setting this bit to one helps test the too many retries condition. Also used in the pause frame tests to reduce the pause counter\'s decrement time from 512 bit times, to every receive clock cycle."]
    #[inline(always)]
    pub fn retry_test(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pause_enable(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_buffer_offset(
        self,
    ) -> crate::common::RegisterField<14, 0x3, 1, 0, u8, u8, NetworkConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<14,0x3,1,0,u8,u8,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn length_field_error_frame_discard(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn fcs_remove(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "MDC clock division - set according to clk_sys speed. These three bits determine the number clk_sys will be divided by to generate MDC. For conformance with the 802.3 specification, MDC must not exceed 2.5 MHz (MDC is only active during MDIO read and write operations).\n 000: divide clk_sys by 8 (clk_sys up to 20 MHz)\n 001: divide clk_sys by 16 (clk_sys up to 40 MHz)\n 010: divide clk_sys by 32 (clk_sys up to 80 MHz)\n 011: divide clk_sys by 48 (clk_sys up to 120MHz)\n 100: divide clk_sys by 64 (clk_sys up to 160 MHz)\n 101: divide clk_sys by 96 (clk_sys up to 240 MHz)\n 110: divide clk_sys by 128 (clk_sys up to 320 MHz)\n 111: divide clk_sys by 224 (clk_sys up to 540 MHz)."]
    #[inline(always)]
    pub fn mdc_clock_division(
        self,
    ) -> crate::common::RegisterField<18, 0x7, 1, 0, u8, u8, NetworkConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<18,0x7,1,0,u8,u8,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Data bus width - set according to AMBA (AXI/AHB) or external FIFO data bus width. Only valid bus widths may be written if the system is configured to a maximum width less than 128-bits. \n 00: 32 bit data bus width\n 01: 64 bit AMBA (AXI/AHB) data bus width \n 10: 128 bit AMBA (AXI/AHB) data bus width\n 11: 128 bit AMBA (AXI/AHB) data bus width. \nNote: \nWhen AXI interface for DMA access is supported, EMAC only supports 64b DMA data bus width, so must set it 1.\nWhen AHB interface for DMA access is supported, EMAC only supports 32b DMA data bus width, so must set it 0.\n(See TRM feature list for AXI/AHB interface)"]
    #[inline(always)]
    pub fn data_bus_width(
        self,
    ) -> crate::common::RegisterField<21, 0x3, 1, 0, u8, u8, NetworkConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<21,0x3,1,0,u8,u8,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Disable copy of pause frames - set to one to prevent pause frames being copied to memory. When set, neither control frames with type id 8808, nor pause frames with destination address 010000c28001 are copied to memory. Note that valid pause frames received will still increment pause statistics and pause the transmission of frames as required."]
    #[inline(always)]
    pub fn disable_copy_of_pause_frames(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<23,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_checksum_offload_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable frames to be received in half-duplex mode while transmitting."]
    #[inline(always)]
    pub fn en_half_duplex_rx(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ignore_rx_fcs(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn sgmii_mode_enable(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ipg_stretch_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn nsp_change(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Ignore IPG rx_er. When set rx_er has no effect on the GEMs operation when rx_ctl is low. Set this when using the RGMII wrapper in half-duplex mode."]
    #[inline(always)]
    pub fn ignore_ipg_rx_er(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, NetworkConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,NetworkConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for NetworkConfig {
    #[inline(always)]
    fn default() -> NetworkConfig {
        <crate::RegValueT<NetworkConfig_SPEC> as RegisterValue<_>>::new(2883584)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct NetworkStatus_SPEC;
impl crate::sealed::RegSpec for NetworkStatus_SPEC {
    type DataType = u32;
}

#[doc = "The network status register returns status information with respect to the PHY management interface."]
pub type NetworkStatus = crate::RegValueT<NetworkStatus_SPEC>;

impl NetworkStatus {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn pcs_link_state(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, NetworkStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Returns status of the mdio pin."]
    #[inline(always)]
    pub fn mdio_in(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, NetworkStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn man_done(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, NetworkStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn mac_full_duplex(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, NetworkStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_5_4(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, NetworkStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pfc_negotiate_pclk(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, NetworkStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn lpi_indicate_pclk(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, NetworkStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,NetworkStatus_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for NetworkStatus {
    #[inline(always)]
    fn default() -> NetworkStatus {
        <crate::RegValueT<NetworkStatus_SPEC> as RegisterValue<_>>::new(6)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UserIoRegister_SPEC;
impl crate::sealed::RegSpec for UserIoRegister_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register will return AHB error."]
pub type UserIoRegister = crate::RegValueT<UserIoRegister_SPEC>;

impl UserIoRegister {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn rsvd_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        UserIoRegister_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            UserIoRegister_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for UserIoRegister {
    #[inline(always)]
    fn default() -> UserIoRegister {
        <crate::RegValueT<UserIoRegister_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaConfig_SPEC;
impl crate::sealed::RegSpec for DmaConfig_SPEC {
    type DataType = u32;
}

#[doc = "DMA Configuration Register"]
pub type DmaConfig = crate::RegValueT<DmaConfig_SPEC>;

impl DmaConfig {
    #[doc = "Selects the burst length to use on the AMBA (AHB/AXI) when transferring frame data. Not used for DMA management operations and only used where space and data size allow and respecting AXI/AHB burst boundary rules. One-hot priority encoding enforced automatically on register writes as follows, where x represents don\'t care:\n 1xxxx: Attempt to use bursts of up to 16.\n 01xxx: Attempt to use bursts of up to 8.\n 001xx: Attempt to use bursts of up to 4.\n 0001x: Always use SINGLE bursts.\n 00001: Always use SINGLE bursts.\n 00000: Attempt to use bursts of up to 256.\nNote: EMAC only supports burst length up to 16."]
    #[inline(always)]
    pub fn amba_burst_length(
        self,
    ) -> crate::common::RegisterField<0, 0x1f, 1, 0, u8, u8, DmaConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1f,1,0,u8,u8,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable header data Splitting. When set, receive frames will be forwarded to main memory using a minimum of two DMA data buffers. The first X data buffers will contain the frame header, consisting of the Ethernet,VLAN,(IPv4 or IPv6),(TCP or UDP). X= (frame header size divided by RX_BUF_SIZE as defined in bits 23:16 of this register). The last Y data buffers will contain the frame payload. Y= (frame payload size divided by RX_BUF_SIZE). Note that for non VLAN/IP/TCP/UDP frames, the header will always be 14 bytes. When this feature is disabled, the frame is forwarded to main memory in blocks of RX_BUF_SIZE.\nNote: This feature can only be set when AXI interface for DMA access is used.\n(See TRM feature list for AXI/AHB interface)"]
    #[inline(always)]
    pub fn hdr_data_splitting_en(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "endian swap mode enable for management descriptor accesses. When set, selects swapped endianism for AMBA (AXI/AHB) transfers. When clear, selects little endian mode."]
    #[inline(always)]
    pub fn endian_swap_management(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "endian swap mode enable for packet data accesses. When set, selects swapped endianism for AMBA (AXI/AHB) transfers. When clear, selects little endian mode."]
    #[inline(always)]
    pub fn endian_swap_packet(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rx_pbuf_size(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_pbuf_size(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<10,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_pbuf_tcp_en(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<11,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn infinite_last_dbuf_size_en(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<12,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn crc_error_report(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<13,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DMA receive buffer size in external AMBA (AXI/AHB) system memory. The value defined by these bits determines the size of buffer to use in main system memory when writing received data. The value is defined in multiples of 64 bytes.\n 0x01 corresponds to buffers of 64 bytes\n 0x02 corresponds to 128 bytes etc. \nFor example:\n 0x02: 128 byte.\n 0x18: 1536 byte (1*max length frame/buffer)\n 0xA0: 10240 byte (1*10K jumbo frame/buffer) \nNote that this value should never be written as zero."]
    #[inline(always)]
    pub fn rx_buf_size(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, DmaConfig_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn force_discard_on_err(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn force_max_amba_burst_rx(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn force_max_amba_burst_tx(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rx_bd_extended_mode_en(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_bd_extended_mode_en(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<29,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "DMA address bus width. 0 = 32b, 1 = 64b.\nNote: EMAC only supports 32b DMA address bus width, so must set it 0."]
    #[inline(always)]
    pub fn dma_addr_bus_width_1(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, DmaConfig_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,DmaConfig_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DmaConfig {
    #[inline(always)]
    fn default() -> DmaConfig {
        <crate::RegValueT<DmaConfig_SPEC> as RegisterValue<_>>::new(1574660)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TransmitStatus_SPEC;
impl crate::sealed::RegSpec for TransmitStatus_SPEC {
    type DataType = u32;
}

#[doc = "This register, when read, provides details of the status of a transmit. Once read, individual bits may be cleared by writing 1 to them. It is not possible to set a bit to 1 by writing to the register."]
pub type TransmitStatus = crate::RegValueT<TransmitStatus_SPEC>;

impl TransmitStatus {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn used_bit_read(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn collision_occurred(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn retry_limit_exceeded(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_go(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, TransmitStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,TransmitStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Transmit frame corruption due to AMBA (AXI/AHB) errors. Set if an error occurs whilst midway through reading transmit frame from external memory including HRESP (read/write response on AHB interface for DMA access), RRESP or BRESP (read/write response on AXI interface for DMA access) errors and buffers exhausted mid frame (if the buffers run out during transmission of a frame then transmission stops, FCS shall be bad and tx_er asserted). Also set in DMA packet buffer mode if single frame is too large for configured packet buffer memory size. Cleared by writing a one to this bit."]
    #[inline(always)]
    pub fn amba_error123(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_complete123(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_under_run123(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn late_collision_occurred(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<7,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "bresp/hresp not OK - set when BRESP (AXI write response) or HRESP (AHB read/write response) is detected as not OK on AXI/AHB interface for DMA access. Cleared by writing a one to this bit."]
    #[inline(always)]
    pub fn resp_not_ok123(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, TransmitStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<8,1,0,TransmitStatus_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TransmitStatus {
    #[inline(always)]
    fn default() -> TransmitStatus {
        <crate::RegValueT<TransmitStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQPtr_SPEC;
impl crate::sealed::RegSpec for ReceiveQPtr_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the start address of the receive buffer queue (receive buffers descriptor list). The receive buffer queue base address must be initialized before receive is enabled through bit 2 of the network control register. Once reception is enabled, any write to the receive buffer queue base address register is ignored. Reading this register returns the location of the descriptor currently being accessed. This value increments as buffers are used. Software should not use this register for determining where to remove received frames from the queue as it constantly changes as new frames are received. Software should instead work its way through the buffer descriptor queue checking the used bits. In terms of AMBA (AXI) operation, the receive descriptors are read from memory using a single 32bit AXI access. When the datapath is configured at 64bit, the receive descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is written to using a single 64bit AXI access."]
pub type ReceiveQPtr = crate::RegValueT<ReceiveQPtr_SPEC>;

impl ReceiveQPtr {
    #[doc = "Disable queue if set to 1. This can be used to reduce the number of active queues and should only be changed while receive is not enabled."]
    #[inline(always)]
    pub fn dma_rx_dis_q(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ReceiveQPtr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ReceiveQPtr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Receive buffer queue base address - written with the address of the start of the receive queue."]
    #[inline(always)]
    pub fn dma_rx_q_ptr(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQPtr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQPtr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQPtr {
    #[inline(always)]
    fn default() -> ReceiveQPtr {
        <crate::RegValueT<ReceiveQPtr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TransmitQPtr_SPEC;
impl crate::sealed::RegSpec for TransmitQPtr_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit, the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
pub type TransmitQPtr = crate::RegValueT<TransmitQPtr_SPEC>;

impl TransmitQPtr {
    #[doc = "Disable queue if set to 1. This can be used to reduce the number of active queues and should only be changed while transmit is not enabled."]
    #[inline(always)]
    pub fn dma_tx_dis_q(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TransmitQPtr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,TransmitQPtr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Transmit buffer queue base address - written with the address of the start of the transmit queue."]
    #[inline(always)]
    pub fn dma_tx_q_ptr(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TransmitQPtr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TransmitQPtr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TransmitQPtr {
    #[inline(always)]
    fn default() -> TransmitQPtr {
        <crate::RegValueT<TransmitQPtr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveStatus_SPEC;
impl crate::sealed::RegSpec for ReceiveStatus_SPEC {
    type DataType = u32;
}

#[doc = "This register, when read provides details of the status of a receive. Once read, individual bits may be cleared by writing 1 to them. It is not possible to set a bit to 1 by writing to the register."]
pub type ReceiveStatus = crate::RegValueT<ReceiveStatus_SPEC>;

impl ReceiveStatus {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn buffer_not_available(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ReceiveStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ReceiveStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ReceiveStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,ReceiveStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_overrun123(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, ReceiveStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,ReceiveStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "bresp/hresp not OK - set when BRESP (AXI write response) or HRESP (AHB read/write response) is detected as not OK on AXI/AHB interface for DMA access. Cleared by writing a one to this bit."]
    #[inline(always)]
    pub fn resp_not_ok1234(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, ReceiveStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,ReceiveStatus_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ReceiveStatus {
    #[inline(always)]
    fn default() -> ReceiveStatus {
        <crate::RegValueT<ReceiveStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntStatus_SPEC;
impl crate::sealed::RegSpec for IntStatus_SPEC {
    type DataType = u32;
}

#[doc = "If not configured for priority queueing, the GEM generates a single interrupt. This register indicates the source of this interrupt. The corresponding bit in the mask register must be clear for a bit to be set. If any bit is set in this register the ethernet_int signal will be asserted. For test purposes each bit can be set or reset by writing to the interrupt mask register. The default configuration is shown below whereby all bits are reset to zero on read. Changing the validity of the `gem_irq_read_clear define will instead require a one to be written to the appropriate bit in order to clear it. In this mode reading has no affect on the status of the bit."]
pub type IntStatus = crate::RegValueT<IntStatus_SPEC>;

impl IntStatus {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn management_frame_sent(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_complete(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rx_used_bit_read(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tx_used_bit_read(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<3,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Transmit under run - this interrupt is set if the transmitter was forced to terminate a frame that it has already began transmitting due to further data being unavailable. If an under run occurs, the transmitter will force bad crc and tx_er high. This interrupt is set if a transmitter status write back has not completed when another status write back is attempted. When using the DMA interface configured for internal FIFO mode, this interrupt is also set when the transmit DMA has written the SOP data into the FIFO and either the AHB bus was not granted in time for further data, or because an AHB/AXI error response was returned by the connected slave, or because a used bit was read. When using the DMA interface configured for packet buffer mode, this bit will never be set. Cleared on read."]
    #[inline(always)]
    pub fn transmit_under_run(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<4,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn retry_limit_exceeded_or_late_collision(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<5,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn amba_error(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntStatus_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<6,1,0,IntStatus_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_complete(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntStatus_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_9(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_overrun(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<10,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "bresp/hresp not OK - set when BRESP (AXI write response) or HRESP (AHB read/write response) is detected as not OK on AXI/AHB interface for DMA access. Cleared on read."]
    #[inline(always)]
    pub fn resp_not_ok(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pause_frame_with_non_zero_pause_quantum_received(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<12,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn pause_time_elapsed(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<13,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Pause frame transmitted - indicates a pause frame has been successfully transmitted after being initiated from the network control register. Cleared on read."]
    #[inline(always)]
    pub fn pause_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<14,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_15(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_16(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16,1,0,IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_17(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17,1,0,IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_delay_req_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<18,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_sync_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<19,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_delay_req_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<20,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_sync_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<21,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_pdelay_req_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<22,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_pdelay_resp_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<23,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_pdelay_req_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<24,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn ptp_pdelay_resp_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<25,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tsu_seconds_register_increment(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<26,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_lpi_indication_status_bit_change(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<27,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_28(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, IntStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28,1,0,IntStatus_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn tsu_timer_comparison_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, IntStatus_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<29,1,0,IntStatus_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for IntStatus {
    #[inline(always)]
    fn default() -> IntStatus {
        <crate::RegValueT<IntStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntEnable_SPEC;
impl crate::sealed::RegSpec for IntEnable_SPEC {
    type DataType = u32;
}

#[doc = "At reset all interrupts are disabled. Writing a one to the relevant bit location enables the required interrupt. This register is write only and when read will return zero."]
pub type IntEnable = crate::RegValueT<IntEnable_SPEC>;

impl IntEnable {
    #[doc = "Enable management done interrupt"]
    #[inline(always)]
    pub fn enable_management_done_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable receive complete interrupt"]
    #[inline(always)]
    pub fn enable_receive_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable receive used bit read interrupt"]
    #[inline(always)]
    pub fn enable_receive_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable transmit used bit read interrupt"]
    #[inline(always)]
    pub fn enable_transmit_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable transmit buffer under run interrupt"]
    #[inline(always)]
    pub fn enable_transmit_buffer_under_run_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable retry limit exceeded or late collision interrupt"]
    #[inline(always)]
    pub fn enable_retry_limit_exceeded_or_late_collision_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable transmit frame corruption due to AMBA (AXI/AHB) error interrupt"]
    #[inline(always)]
    pub fn enable_transmit_frame_corruption_due_to_amba_error_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable transmit complete interrupt"]
    #[inline(always)]
    pub fn enable_transmit_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_8(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_9(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntEnable_SPEC, crate::common::W>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable receive overrun interrupt"]
    #[inline(always)]
    pub fn enable_receive_overrun_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<10,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable bresp/hresp not OK interrupt"]
    #[inline(always)]
    pub fn enable_resp_not_ok_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable pause frame with non-zero pause quantum interrupt"]
    #[inline(always)]
    pub fn enable_pause_frame_with_non_zero_pause_quantum_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<12,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable pause time zero interrupt"]
    #[inline(always)]
    pub fn enable_pause_time_zero_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<13,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable pause frame transmitted interrupt"]
    #[inline(always)]
    pub fn enable_pause_frame_transmitted_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<14,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_15(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<15,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_16(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<16,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_17(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<17,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP delay_req frame received"]
    #[inline(always)]
    pub fn enable_ptp_delay_req_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<18,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP sync frame received"]
    #[inline(always)]
    pub fn enable_ptp_sync_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<19,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP delay_req frame transmitted"]
    #[inline(always)]
    pub fn enable_ptp_delay_req_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<20,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP sync frame transmitted"]
    #[inline(always)]
    pub fn enable_ptp_sync_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<21,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP pdelay_req frame received"]
    #[inline(always)]
    pub fn enable_ptp_pdelay_req_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<22,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP pdelay_resp frame received"]
    #[inline(always)]
    pub fn enable_ptp_pdelay_resp_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<23,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP pdelay_req frame transmitted"]
    #[inline(always)]
    pub fn enable_ptp_pdelay_req_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<24,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable PTP pdelay_resp frame transmitted"]
    #[inline(always)]
    pub fn enable_ptp_pdelay_resp_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<25,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable TSU seconds register increment"]
    #[inline(always)]
    pub fn enable_tsu_seconds_register_increment(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<26,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable RX LPI indication interrupt"]
    #[inline(always)]
    pub fn enable_rx_lpi_indication_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<27,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_28(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<28,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable TSU timer comparison interrupt."]
    #[inline(always)]
    pub fn enable_tsu_timer_comparison_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, IntEnable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<29,1,0,IntEnable_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for IntEnable {
    #[inline(always)]
    fn default() -> IntEnable {
        <crate::RegValueT<IntEnable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntDisable_SPEC;
impl crate::sealed::RegSpec for IntDisable_SPEC {
    type DataType = u32;
}

#[doc = "Writing a 1 to the relevant bit location disables that particular interrupt. This register is write only and when read will return zero."]
pub type IntDisable = crate::RegValueT<IntDisable_SPEC>;

impl IntDisable {
    #[doc = "\'Disable management done interrupt\'"]
    #[inline(always)]
    pub fn disable_management_done_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<0,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable receive complete interrupt\'"]
    #[inline(always)]
    pub fn disable_receive_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<1,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable receive used bit read interrupt\'"]
    #[inline(always)]
    pub fn disable_receive_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<2,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable transmit used bit read interrupt\'"]
    #[inline(always)]
    pub fn disable_transmit_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<3,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable transmit buffer under run interrupt\'"]
    #[inline(always)]
    pub fn disable_transmit_buffer_under_run_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<4,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable retry limit exceeded or late collision interrupt\'"]
    #[inline(always)]
    pub fn disable_retry_limit_exceeded_or_late_collision_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable transmit frame corruption due to AMBA (AHB/AXI) error interrupt\'"]
    #[inline(always)]
    pub fn disable_transmit_frame_corruption_due_to_amba_error_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable transmit complete interrupt\'"]
    #[inline(always)]
    pub fn disable_transmit_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_8(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<8,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_9(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<9,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable receive overrun interrupt\'"]
    #[inline(always)]
    pub fn disable_receive_overrun_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<10,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable bresp/hresp not OK interrupt\'"]
    #[inline(always)]
    pub fn disable_resp_not_ok_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable pause frame with non-zero pause quantum interrupt\'"]
    #[inline(always)]
    pub fn disable_pause_frame_with_non_zero_pause_quantum_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<12,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable pause time zero interrupt\'"]
    #[inline(always)]
    pub fn disable_pause_time_zero_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<13,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable pause frame transmitted interrupt\'"]
    #[inline(always)]
    pub fn disable_pause_frame_transmitted_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<14,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_15(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<15,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_16(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<16,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_17(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<17,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP delay_req frame received\'"]
    #[inline(always)]
    pub fn disable_ptp_delay_req_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<18,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP sync frame received\'"]
    #[inline(always)]
    pub fn disable_ptp_sync_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<19,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP delay_req frame transmitted \'"]
    #[inline(always)]
    pub fn disable_ptp_delay_req_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<20,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP sync frame transmitted \'"]
    #[inline(always)]
    pub fn disable_ptp_sync_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<21,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP pdelay_req frame received\'"]
    #[inline(always)]
    pub fn disable_ptp_pdelay_req_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<22,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP pdelay_resp frame received\'"]
    #[inline(always)]
    pub fn disable_ptp_pdelay_resp_frame_received(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<23,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP pdelay_req frame transmitted\'"]
    #[inline(always)]
    pub fn disable_ptp_pdelay_req_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<24,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable PTP pdelay_resp frame transmitted\'"]
    #[inline(always)]
    pub fn disable_ptp_pdelay_resp_frame_transmitted(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<25,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable TSU seconds register increment\'"]
    #[inline(always)]
    pub fn disable_tsu_seconds_register_increment(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<26,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable RX LPI indication interrupt\'"]
    #[inline(always)]
    pub fn disable_rx_lpi_indication_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<27,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_28(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<28,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "\'Disable TSU timer comparison interrupt.\'"]
    #[inline(always)]
    pub fn disable_tsu_timer_comparison_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, IntDisable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<29,1,0,IntDisable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_30_30(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, IntDisable_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,IntDisable_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, IntDisable_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,IntDisable_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntDisable {
    #[inline(always)]
    fn default() -> IntDisable {
        <crate::RegValueT<IntDisable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntMask_SPEC;
impl crate::sealed::RegSpec for IntMask_SPEC {
    type DataType = u32;
}

#[doc = "The interrupt mask register is a read only register indicating which interrupts are masked. All bits are set at reset and can be reset individually by writing to the interrupt enable register or set individually by writing to the interrupt disable register. Having separate address locations for enable and disable saves the need for performing a read modify write when updating the interrupt mask register. For test purposes there is a write-only function to this register that allows the bits in the interrupt status register to be set or cleared, regardless of the state of the mask register."]
pub type IntMask = crate::RegValueT<IntMask_SPEC>;

impl IntMask {
    #[doc = "management done interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn management_done_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "receive complete interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn receive_complete_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "receive used bit read interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn receive_used_bit_read_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "transmit used bit read interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn transmit_used_bit_read_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "transmit buffer under run interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn transmit_buffer_under_run_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the retry limit exceeded or late collision (gigabit mode only) interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn retry_limit_exceeded_or_late_collision_mask(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "transmit frame corruption due to AMBA (AXI/AHB) error interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn amba_error_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "transmit complete interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn transmit_complete_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_8(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_9(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "receive overrun interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn receive_overrun_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "bresp not OK interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn resp_not_ok_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "pause frame with non-zero pause quantum interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn pause_frame_with_non_zero_pause_quantum_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "pause time zero interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn pause_time_zero_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "pause frame transmitted interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn pause_frame_transmitted_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_15(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_16(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<16, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Not used"]
    #[inline(always)]
    pub fn unused_17(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<17, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP delay_req frame received mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_delay_req_frame_received_mask(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<18, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP sync frame received mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_sync_frame_received_mask(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<19, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP delay_req frame transmitted mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_delay_req_frame_transmitted_mask(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP sync frame transmitted mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_sync_frame_transmitted_mask(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP pdelay_req frame received mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_pdelay_req_frame_received_mask(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<22, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP pdelay_resp frame received mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_pdelay_resp_frame_received_mask(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP pdelay_req frame transmitted mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_pdelay_req_frame_transmitted_mask(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the PTP pdelay_resp frame transmitted mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn ptp_pdelay_resp_frame_transmitted_mask(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the TSU seconds register increment mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn tsu_seconds_register_increment_mask(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the RX LPI indication mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written"]
    #[inline(always)]
    pub fn rx_lpi_indication_mask(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "unused"]
    #[inline(always)]
    pub fn unused_28(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Enable TSU timer comparison interrupt mask."]
    #[inline(always)]
    pub fn tsu_timer_comparison_mask(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, IntMask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<29, 1, 0, IntMask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for IntMask {
    #[inline(always)]
    fn default() -> IntMask {
        <crate::RegValueT<IntMask_SPEC> as RegisterValue<_>>::new(1073741823)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PhyManagement_SPEC;
impl crate::sealed::RegSpec for PhyManagement_SPEC {
    type DataType = u32;
}

#[doc = "The PHY maintenance register is implemented as a shift register. Writing to the register starts a shift operation which is signalled as complete when bit-2 is set in the network status register. It takes about 2000 pclk cycles to complete, when MDC is set for pclk divide by 32 in the network configuration register. An interrupt is generated upon completion. During this time, the MSB of the register is output on the MDIO pin and the LSB updated from the MDIO pin with each MDC cycle. This causes transmission of a PHY management frame on MDIO. See Section 22.2.4.5 of the IEEE 802.3 standard. Reading during the shift operation will return the current contents of the shift register. At the end of management operation, the bits will have shifted back to their original locations. For a read operation, the data bits will be updated with data read from the PHY. It is important to write the correct values to the register to ensure a valid PHY management frame is produced. The MDIO interface can read IEEE 802.3 clause 45 PHYs as well as clause 22 PHYs. To read clause 45 PHYs, bit 30 should be written with a 0 rather than a 1. For a description of MDC generation, see Network Configuration Register."]
pub type PhyManagement = crate::RegValueT<PhyManagement_SPEC>;

impl PhyManagement {
    #[doc = "For a write operation this is written with the data to be written to the PHY. After a read operation this contains the data read from the PHY."]
    #[inline(always)]
    pub fn phy_write_read_data(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        PhyManagement_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            PhyManagement_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Must be written with 10."]
    #[inline(always)]
    pub fn write10(
        self,
    ) -> crate::common::RegisterField<16, 0x3, 1, 0, u8, u8, PhyManagement_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x3,1,0,u8,u8,PhyManagement_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Register address - specifies the register in the PHY to access."]
    #[inline(always)]
    pub fn register_address(
        self,
    ) -> crate::common::RegisterField<18, 0x1f, 1, 0, u8, u8, PhyManagement_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<18,0x1f,1,0,u8,u8,PhyManagement_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "PHY address."]
    #[inline(always)]
    pub fn phy_address(
        self,
    ) -> crate::common::RegisterField<23, 0x1f, 1, 0, u8, u8, PhyManagement_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<23,0x1f,1,0,u8,u8,PhyManagement_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Operation. For a Clause 45 frame: 00 is an addr, 01 is a write, 10 is a post read increment, 11 is a read frame. For a Clause 22 frame: 10 is a read, 01 is a write."]
    #[inline(always)]
    pub fn operation(
        self,
    ) -> crate::common::RegisterField<28, 0x3, 1, 0, u8, u8, PhyManagement_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<28,0x3,1,0,u8,u8,PhyManagement_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Must be written to 1 for a valid Clause 22 frame and to 0 for a valid Clause 45 frame."]
    #[inline(always)]
    pub fn write1(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, PhyManagement_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,PhyManagement_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Must be written with 0."]
    #[inline(always)]
    pub fn write0(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PhyManagement_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PhyManagement_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PhyManagement {
    #[inline(always)]
    fn default() -> PhyManagement {
        <crate::RegValueT<PhyManagement_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PauseTime_SPEC;
impl crate::sealed::RegSpec for PauseTime_SPEC {
    type DataType = u32;
}

#[doc = "Received Pause Quantum Register"]
pub type PauseTime = crate::RegValueT<PauseTime_SPEC>;

impl PauseTime {
    #[doc = "Received pause quantum - stores the current value of the received pause quantum register which is decremented every 512 bit times."]
    #[inline(always)]
    pub fn quantum(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, PauseTime_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,PauseTime_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PauseTime {
    #[inline(always)]
    fn default() -> PauseTime {
        <crate::RegValueT<PauseTime_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxPauseQuantum_SPEC;
impl crate::sealed::RegSpec for TxPauseQuantum_SPEC {
    type DataType = u32;
}

#[doc = "Transmit Pause Quantum Register"]
pub type TxPauseQuantum = crate::RegValueT<TxPauseQuantum_SPEC>;

impl TxPauseQuantum {
    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission."]
    #[inline(always)]
    pub fn quantum(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 1."]
    #[inline(always)]
    pub fn quantum_p1(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxPauseQuantum {
    #[inline(always)]
    fn default() -> TxPauseQuantum {
        <crate::RegValueT<TxPauseQuantum_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PbufTxcutthru_SPEC;
impl crate::sealed::RegSpec for PbufTxcutthru_SPEC {
    type DataType = u32;
}

#[doc = "Partial store and forward is only applicable when using the DMA configured in SRAM based packet buffer mode. It is also not available when using multi buffer frames. TX Partial Store and Forward"]
pub type PbufTxcutthru = crate::RegValueT<PbufTxcutthru_SPEC>;

impl PbufTxcutthru {
    #[doc = "Watermark value. This value must be >= 0x9."]
    #[inline(always)]
    pub fn dma_tx_cutthru_threshold(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, PbufTxcutthru_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x1ff,
            1,
            0,
            u16,
            u16,
            PbufTxcutthru_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn dma_tx_cutthru(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PbufTxcutthru_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PbufTxcutthru_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PbufTxcutthru {
    #[inline(always)]
    fn default() -> PbufTxcutthru {
        <crate::RegValueT<PbufTxcutthru_SPEC> as RegisterValue<_>>::new(511)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PbufRxcutthru_SPEC;
impl crate::sealed::RegSpec for PbufRxcutthru_SPEC {
    type DataType = u32;
}

#[doc = "RX Partial Store and Forward"]
pub type PbufRxcutthru = crate::RegValueT<PbufRxcutthru_SPEC>;

impl PbufRxcutthru {
    #[doc = "Watermark value."]
    #[inline(always)]
    pub fn dma_rx_cutthru_threshold(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, PbufRxcutthru_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,PbufRxcutthru_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn dma_rx_cutthru(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, PbufRxcutthru_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,PbufRxcutthru_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for PbufRxcutthru {
    #[inline(always)]
    fn default() -> PbufRxcutthru {
        <crate::RegValueT<PbufRxcutthru_SPEC> as RegisterValue<_>>::new(255)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct JumboMaxLength_SPEC;
impl crate::sealed::RegSpec for JumboMaxLength_SPEC {
    type DataType = u32;
}

#[doc = "Maximum Jumbo Frame Size."]
pub type JumboMaxLength = crate::RegValueT<JumboMaxLength_SPEC>;

impl JumboMaxLength {
    #[doc = "Maximum Jumbo Frame Size"]
    #[inline(always)]
    pub fn jumbo_max_length(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fff,
        1,
        0,
        u16,
        u16,
        JumboMaxLength_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3fff,
            1,
            0,
            u16,
            u16,
            JumboMaxLength_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for JumboMaxLength {
    #[inline(always)]
    fn default() -> JumboMaxLength {
        <crate::RegValueT<JumboMaxLength_SPEC> as RegisterValue<_>>::new(1536)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExternalFifoInterface_SPEC;
impl crate::sealed::RegSpec for ExternalFifoInterface_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type ExternalFifoInterface = crate::RegValueT<ExternalFifoInterface_SPEC>;

impl ExternalFifoInterface {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        ExternalFifoInterface_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ExternalFifoInterface_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ExternalFifoInterface {
    #[inline(always)]
    fn default() -> ExternalFifoInterface {
        <crate::RegValueT<ExternalFifoInterface_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AxiMaxPipeline_SPEC;
impl crate::sealed::RegSpec for AxiMaxPipeline_SPEC {
    type DataType = u32;
}

#[doc = "Used to set the maximum amount of outstanding transactions on the AXI bus between AR / R channels and AW / W channels. Cannot be more than the depth of the configured AXI pipeline FIFO (defined in verilog defs.v)"]
pub type AxiMaxPipeline = crate::RegValueT<AxiMaxPipeline_SPEC>;

impl AxiMaxPipeline {
    #[doc = "Defines the maximum number of outstanding AXI read requests that can be issued by the DMA via the AR channel."]
    #[inline(always)]
    pub fn ar2r_max_pipeline(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, AxiMaxPipeline_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,AxiMaxPipeline_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Defines the maximum number of outstanding AXI write requests that can be issued by the DMA via the AW channel."]
    #[inline(always)]
    pub fn aw2w_max_pipeline(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, AxiMaxPipeline_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,AxiMaxPipeline_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "For the write issuing capability as defined in bits 15:8 of this register, select whether the max number of transactions operates between the AW to W AXI channel or the AW to B channel. Set to 0 to operate between the AW and W channels. Set to 1 to operate between the AW and B channels."]
    #[inline(always)]
    pub fn use_aw2b_fill(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, AxiMaxPipeline_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,AxiMaxPipeline_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for AxiMaxPipeline {
    #[inline(always)]
    fn default() -> AxiMaxPipeline {
        <crate::RegValueT<AxiMaxPipeline_SPEC> as RegisterValue<_>>::new(257)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RscControl_SPEC;
impl crate::sealed::RegSpec for RscControl_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register will return AHB error."]
pub type RscControl = crate::RegValueT<RscControl_SPEC>;

impl RscControl {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        RscControl_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RscControl_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RscControl {
    #[inline(always)]
    fn default() -> RscControl {
        <crate::RegValueT<RscControl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntModeration_SPEC;
impl crate::sealed::RegSpec for IntModeration_SPEC {
    type DataType = u32;
}

#[doc = "Used to moderate the number of transmit and receive complete interrupts issued. With interrupt moderation enabled receive and transmit interrupts are not generated immediately a frame is transmitted or received. Instead when a receive or transmit event occurs a timer is started and the interrupt is asserted after it times out. This limits the frequency with which the CPU receives interrupts. When interrupt moderation is enabled interrupt status bit one is always used for receive and bit 7 is always used for transmit even when priority queuing is enabled. With interrupt moderation 800ns periods are counted. GEM determines what constitutes an 800ns period by looking at the tbi (bit 11), gigabit bit (10) and speed (bit 0) bits in the network configuration register and counting tx_clk cycles. Bit 0 needs to be set to 1 for 100M operation."]
pub type IntModeration = crate::RegValueT<IntModeration_SPEC>;

impl IntModeration {
    #[doc = "Count of 800ns periods before bit 1 is set in the interrupt status register after a frame is received. A non-zero value indicates receive interrupt moderation will be performed."]
    #[inline(always)]
    pub fn rx_int_moderation(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, IntModeration_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,IntModeration_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Count of 800ns periods before bit 7 is set in the interrupt status register after a frame is transmitted. A non-zero value indicates transmit interrupt moderation will be performed."]
    #[inline(always)]
    pub fn tx_int_moderation(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, IntModeration_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,IntModeration_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for IntModeration {
    #[inline(always)]
    fn default() -> IntModeration {
        <crate::RegValueT<IntModeration_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SysWakeTime_SPEC;
impl crate::sealed::RegSpec for SysWakeTime_SPEC {
    type DataType = u32;
}

#[doc = "Used to pause transmission after deassertion of tx_lpi_en. Each unit in this register corresponds to 64ns in gigabit mode, 320ns in 100M mode and 3200ns at 10M. After tx_lpi_en is deasserted transmission will pause for the set time."]
pub type SysWakeTime = crate::RegValueT<SysWakeTime_SPEC>;

impl SysWakeTime {
    #[doc = "Count of 64ns, 320ns or 3200ns intervals before transmission starts after deassertion of TX_LPI_EN bit field (each interval is equivalent to eight transmit clock periods and so varies with data rate) in the network control register."]
    #[inline(always)]
    pub fn sys_wake_time(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SysWakeTime_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SysWakeTime_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SysWakeTime {
    #[inline(always)]
    fn default() -> SysWakeTime {
        <crate::RegValueT<SysWakeTime_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HashBottom_SPEC;
impl crate::sealed::RegSpec for HashBottom_SPEC {
    type DataType = u32;
}

#[doc = "The unicast hash enable and the multicast hash enable bits in the network configuration register enable the reception of hash matched frames. Hash Register Bottom (31 to 0 bits)"]
pub type HashBottom = crate::RegValueT<HashBottom_SPEC>;

impl HashBottom {
    #[doc = "The first 32 bits of the hash address register."]
    #[inline(always)]
    pub fn address_hash_b(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        HashBottom_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            HashBottom_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for HashBottom {
    #[inline(always)]
    fn default() -> HashBottom {
        <crate::RegValueT<HashBottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HashTop_SPEC;
impl crate::sealed::RegSpec for HashTop_SPEC {
    type DataType = u32;
}

#[doc = "Hash Register Top (63 to 32 bits)"]
pub type HashTop = crate::RegValueT<HashTop_SPEC>;

impl HashTop {
    #[doc = "The remaining 32 bits of the hash address register."]
    #[inline(always)]
    pub fn address_hash_t(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, HashTop_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,HashTop_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for HashTop {
    #[inline(always)]
    fn default() -> HashTop {
        <crate::RegValueT<HashTop_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd1Bottom_SPEC;
impl crate::sealed::RegSpec for SpecAdd1Bottom_SPEC {
    type DataType = u32;
}

#[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
pub type SpecAdd1Bottom = crate::RegValueT<SpecAdd1Bottom_SPEC>;

impl SpecAdd1Bottom {
    #[doc = "\'Least significant 32 bits of the destination address, that is bits 31:0. Bit zero indicates whether the address is multicast or unicast and corresponds to the least significant bit of the first byte received.\'"]
    #[inline(always)]
    pub fn address_add1_b(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd1Bottom_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd1Bottom_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd1Bottom {
    #[inline(always)]
    fn default() -> SpecAdd1Bottom {
        <crate::RegValueT<SpecAdd1Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd1Top_SPEC;
impl crate::sealed::RegSpec for SpecAdd1Top_SPEC {
    type DataType = u32;
}

#[doc = "Specific Address Top"]
pub type SpecAdd1Top = crate::RegValueT<SpecAdd1Top_SPEC>;

impl SpecAdd1Top {
    #[doc = "Specific address 1. The most significant bits of the destination/source address that is to be compared, that is bits 47:32."]
    #[inline(always)]
    pub fn address_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecAdd1Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecAdd1Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This control bit selects whether this filter should be comparing the MAC source address or the MAC destination address of the received Ethernet frame. When set to zero, the filter is a destination address filter. When set to one, the filter is a source address filter. Specific address 1. The most significant bits of the destination address, that is bits 47:32."]
    #[inline(always)]
    pub fn filter_type(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, SpecAdd1Top_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,SpecAdd1Top_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecAdd1Top {
    #[inline(always)]
    fn default() -> SpecAdd1Top {
        <crate::RegValueT<SpecAdd1Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd2Bottom_SPEC;
impl crate::sealed::RegSpec for SpecAdd2Bottom_SPEC {
    type DataType = u32;
}

#[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
pub type SpecAdd2Bottom = crate::RegValueT<SpecAdd2Bottom_SPEC>;

impl SpecAdd2Bottom {
    #[doc = "Least significant 32 bits of the destination address, that is bits 31:0. Bit zero indicates whether the address is multicast or unicast and corresponds to the least significant bit of the first byte received."]
    #[inline(always)]
    pub fn address_bottom(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd2Bottom_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd2Bottom_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd2Bottom {
    #[inline(always)]
    fn default() -> SpecAdd2Bottom {
        <crate::RegValueT<SpecAdd2Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd2Top_SPEC;
impl crate::sealed::RegSpec for SpecAdd2Top_SPEC {
    type DataType = u32;
}

#[doc = "Specific Address Top"]
pub type SpecAdd2Top = crate::RegValueT<SpecAdd2Top_SPEC>;

impl SpecAdd2Top {
    #[doc = "Specific address 1. The most significant bits of the destination/source address that is to be compared, that is bits 47:32."]
    #[inline(always)]
    pub fn address_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecAdd2Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecAdd2Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This control bit selects whether this filter should be comparing the MAC source address or the MAC destination address of the received Ethernet frame. When set to zero, the filter is a destination address filter. When set to one, the filter is a source address filter. Specific address 1. The most significant bits of the destination address, that is bits 47:32."]
    #[inline(always)]
    pub fn filter_type(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, SpecAdd2Top_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,SpecAdd2Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When high, the associated byte of the specific address will not be compared. Bit 24 controls whether the first byte received should be compared. Bit 29 controls whether the last byte received should be compared."]
    #[inline(always)]
    pub fn filter_byte_mask(
        self,
    ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, SpecAdd2Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3f,1,0,u8,u8,SpecAdd2Top_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecAdd2Top {
    #[inline(always)]
    fn default() -> SpecAdd2Top {
        <crate::RegValueT<SpecAdd2Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd3Bottom_SPEC;
impl crate::sealed::RegSpec for SpecAdd3Bottom_SPEC {
    type DataType = u32;
}

#[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
pub type SpecAdd3Bottom = crate::RegValueT<SpecAdd3Bottom_SPEC>;

impl SpecAdd3Bottom {
    #[doc = "Least significant 32 bits of the destination address, that is bits 31:0. Bit zero indicates whether the address is multicast or unicast and corresponds to the least significant bit of the first byte received."]
    #[inline(always)]
    pub fn address_bottom(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd3Bottom_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd3Bottom_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd3Bottom {
    #[inline(always)]
    fn default() -> SpecAdd3Bottom {
        <crate::RegValueT<SpecAdd3Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd3Top_SPEC;
impl crate::sealed::RegSpec for SpecAdd3Top_SPEC {
    type DataType = u32;
}

#[doc = "Specific Address Top"]
pub type SpecAdd3Top = crate::RegValueT<SpecAdd3Top_SPEC>;

impl SpecAdd3Top {
    #[doc = "Specific address 1. The most significant bits of the destination/source address that is to be compared, that is bits 47:32."]
    #[inline(always)]
    pub fn address_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecAdd3Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecAdd3Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This control bit selects whether this filter should be comparing the MAC source address or the MAC destination address of the received Ethernet frame. When set to zero, the filter is a destination address filter. When set to one, the filter is a source address filter. Specific address 1. The most significant bits of the destination address, that is bits 47:32."]
    #[inline(always)]
    pub fn filter_type(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, SpecAdd3Top_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,SpecAdd3Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When high, the associated byte of the specific address will not be compared. Bit 24 controls whether the first byte received should be compared. Bit 29 controls whether the last byte received should be compared."]
    #[inline(always)]
    pub fn filter_byte_mask(
        self,
    ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, SpecAdd3Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3f,1,0,u8,u8,SpecAdd3Top_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecAdd3Top {
    #[inline(always)]
    fn default() -> SpecAdd3Top {
        <crate::RegValueT<SpecAdd3Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd4Bottom_SPEC;
impl crate::sealed::RegSpec for SpecAdd4Bottom_SPEC {
    type DataType = u32;
}

#[doc = "The addresses stored in the specific address registers are deactivated at reset or when their corresponding specific address register bottom is written. They are activated when specific address register top is written."]
pub type SpecAdd4Bottom = crate::RegValueT<SpecAdd4Bottom_SPEC>;

impl SpecAdd4Bottom {
    #[doc = "Least significant 32 bits of the destination address, that is bits 31:0. Bit zero indicates whether the address is multicast or unicast and corresponds to the least significant bit of the first byte received."]
    #[inline(always)]
    pub fn address_bottom(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd4Bottom_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd4Bottom_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd4Bottom {
    #[inline(always)]
    fn default() -> SpecAdd4Bottom {
        <crate::RegValueT<SpecAdd4Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd4Top_SPEC;
impl crate::sealed::RegSpec for SpecAdd4Top_SPEC {
    type DataType = u32;
}

#[doc = "Specific Address Top"]
pub type SpecAdd4Top = crate::RegValueT<SpecAdd4Top_SPEC>;

impl SpecAdd4Top {
    #[doc = "Specific address 1. The most significant bits of the destination/source address that is to be compared, that is bits 47:32."]
    #[inline(always)]
    pub fn address_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecAdd4Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecAdd4Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This control bit selects whether this filter should be comparing the MAC source address or the MAC destination address of the received Ethernet frame. When set to zero, the filter is a destination address filter. When set to one, the filter is a source address filter. Specific address 1. The most significant bits of the destination address, that is bits 47:32."]
    #[inline(always)]
    pub fn filter_type(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, SpecAdd4Top_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,SpecAdd4Top_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "When high, the associated byte of the specific address will not be compared. Bit 24 controls whether the first byte received should be compared. Bit 29 controls whether the last byte received should be compared."]
    #[inline(always)]
    pub fn filter_byte_mask(
        self,
    ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, SpecAdd4Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3f,1,0,u8,u8,SpecAdd4Top_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecAdd4Top {
    #[inline(always)]
    fn default() -> SpecAdd4Top {
        <crate::RegValueT<SpecAdd4Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecType1_SPEC;
impl crate::sealed::RegSpec for SpecType1_SPEC {
    type DataType = u32;
}

#[doc = "Type ID Match 1"]
pub type SpecType1 = crate::RegValueT<SpecType1_SPEC>;

impl SpecType1 {
    #[doc = "Type ID match 1. For use in comparisons with received frames type ID/length field."]
    #[inline(always)]
    pub fn r#match(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecType1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecType1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable copying of type ID match 1 matched frames."]
    #[inline(always)]
    pub fn enable_copy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SpecType1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SpecType1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecType1 {
    #[inline(always)]
    fn default() -> SpecType1 {
        <crate::RegValueT<SpecType1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecType2_SPEC;
impl crate::sealed::RegSpec for SpecType2_SPEC {
    type DataType = u32;
}

#[doc = "Type ID Match 2"]
pub type SpecType2 = crate::RegValueT<SpecType2_SPEC>;

impl SpecType2 {
    #[doc = "Type ID match 2. For use in comparisons with received frames type ID/length field."]
    #[inline(always)]
    pub fn r#match(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecType2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecType2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable copying of type ID match 2 matched frames."]
    #[inline(always)]
    pub fn enable_copy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SpecType2_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SpecType2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecType2 {
    #[inline(always)]
    fn default() -> SpecType2 {
        <crate::RegValueT<SpecType2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecType3_SPEC;
impl crate::sealed::RegSpec for SpecType3_SPEC {
    type DataType = u32;
}

#[doc = "Type ID Match 3"]
pub type SpecType3 = crate::RegValueT<SpecType3_SPEC>;

impl SpecType3 {
    #[doc = "Type ID match 3. For use in comparisons with received frames type ID/length field."]
    #[inline(always)]
    pub fn r#match(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecType3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecType3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable copying of type ID match 3 matched frames."]
    #[inline(always)]
    pub fn enable_copy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SpecType3_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SpecType3_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecType3 {
    #[inline(always)]
    fn default() -> SpecType3 {
        <crate::RegValueT<SpecType3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecType4_SPEC;
impl crate::sealed::RegSpec for SpecType4_SPEC {
    type DataType = u32;
}

#[doc = "Type ID Match 4"]
pub type SpecType4 = crate::RegValueT<SpecType4_SPEC>;

impl SpecType4 {
    #[doc = "Type ID match 4. For use in comparisons with received frames type ID/length field."]
    #[inline(always)]
    pub fn r#match(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, SpecType4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,SpecType4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable copying of type ID match 4 matched frames."]
    #[inline(always)]
    pub fn enable_copy(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SpecType4_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SpecType4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SpecType4 {
    #[inline(always)]
    fn default() -> SpecType4 {
        <crate::RegValueT<SpecType4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct WolRegister_SPEC;
impl crate::sealed::RegSpec for WolRegister_SPEC {
    type DataType = u32;
}

#[doc = "Wake on LAN Register. Presents in design, but feature is not supported."]
pub type WolRegister = crate::RegValueT<WolRegister_SPEC>;

impl WolRegister {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn addr(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, WolRegister_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,WolRegister_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wake on LAN magic packet event enable."]
    #[inline(always)]
    pub fn wol_mask_0(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, WolRegister_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,WolRegister_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wake on LAN ARP request event enable."]
    #[inline(always)]
    pub fn wol_mask_1(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, WolRegister_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,WolRegister_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wake on LAN specific address register 1 event enable."]
    #[inline(always)]
    pub fn wol_mask_2(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, WolRegister_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,WolRegister_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Wake on LAN multicast hash event enable."]
    #[inline(always)]
    pub fn wol_mask_3(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, WolRegister_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<19,1,0,WolRegister_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for WolRegister {
    #[inline(always)]
    fn default() -> WolRegister {
        <crate::RegValueT<WolRegister_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StretchRatio_SPEC;
impl crate::sealed::RegSpec for StretchRatio_SPEC {
    type DataType = u32;
}

#[doc = "IPG stretch register"]
pub type StretchRatio = crate::RegValueT<StretchRatio_SPEC>;

impl StretchRatio {
    #[doc = "IPG Stretch. Bits 7:0 are multiplied with the previously transmitted frame length (including preamble) bits 15:8 +1 divide the frame length. If the resulting number is greater than 96 and bit 28 is set in the network configuration register then the resulting number is used for the transmit inter-packet-gap. 1 is added to bits 15:8 to prevent a divide by zero."]
    #[inline(always)]
    pub fn ipg_stretch(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, StretchRatio_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            StretchRatio_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for StretchRatio {
    #[inline(always)]
    fn default() -> StretchRatio {
        <crate::RegValueT<StretchRatio_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StackedVlan_SPEC;
impl crate::sealed::RegSpec for StackedVlan_SPEC {
    type DataType = u32;
}

#[doc = "Stacked VLAN Register"]
pub type StackedVlan = crate::RegValueT<StackedVlan_SPEC>;

impl StackedVlan {
    #[doc = "User defined VLAN_TYPE field. When Stacked VLAN is enabled, the first VLAN tag in a received frame will only be accepted if the VLAN type field is equal to this user defined VLAN_TYPE OR equal to the standard VLAN type (0x8100). Note that the second VLAN tag of a Stacked VLAN packet will only be matched correctly if its VLAN_TYPE field equals 0x8100."]
    #[inline(always)]
    pub fn r#match(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, StackedVlan_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,StackedVlan_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable stacked VLAN processing mode"]
    #[inline(always)]
    pub fn enable_processing(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, StackedVlan_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,StackedVlan_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for StackedVlan {
    #[inline(always)]
    fn default() -> StackedVlan {
        <crate::RegValueT<StackedVlan_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxPfcPause_SPEC;
impl crate::sealed::RegSpec for TxPfcPause_SPEC {
    type DataType = u32;
}

#[doc = "Transmit PFC Pause Register"]
pub type TxPfcPause = crate::RegValueT<TxPfcPause_SPEC>;

impl TxPfcPause {
    #[doc = "Priority Vector Enable. If bit 17 of the network control register is written with a one then the priority enable vector of the PFC priority based pause frame will be set equal to the value stored in this register \\[7:0\\]."]
    #[inline(always)]
    pub fn vector_enable(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TxPfcPause_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TxPfcPause_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Priority Vector Pause Size. If bit 17 of the network control register is written with a one then for each entry equal to zero in the Transmit PFC Pause Register\\[15:8\\], the PFC pause frame\'s pause quantum field associated with that entry will be taken from the transmit pause quantum register. For each entry equal to one in the Transmit PFC Pause Register \\[15:8\\], the pause quantum associated with that entry will be zero."]
    #[inline(always)]
    pub fn vector(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TxPfcPause_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,TxPfcPause_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TxPfcPause {
    #[inline(always)]
    fn default() -> TxPfcPause {
        <crate::RegValueT<TxPfcPause_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MaskAdd1Bottom_SPEC;
impl crate::sealed::RegSpec for MaskAdd1Bottom_SPEC {
    type DataType = u32;
}

#[doc = "Specific Address Mask 1 Bottom (31 to 0 bits)"]
pub type MaskAdd1Bottom = crate::RegValueT<MaskAdd1Bottom_SPEC>;

impl MaskAdd1Bottom {
    #[doc = "Specific Address Mask. Setting a bit to one masks the corresponding bit in the specific address 1 register (31 to 0 bits)"]
    #[inline(always)]
    pub fn address_mask_bottom(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        MaskAdd1Bottom_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            MaskAdd1Bottom_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for MaskAdd1Bottom {
    #[inline(always)]
    fn default() -> MaskAdd1Bottom {
        <crate::RegValueT<MaskAdd1Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MaskAdd1Top_SPEC;
impl crate::sealed::RegSpec for MaskAdd1Top_SPEC {
    type DataType = u32;
}

#[doc = "Specific Address Mask 1 Top (47 to 32 bits)"]
pub type MaskAdd1Top = crate::RegValueT<MaskAdd1Top_SPEC>;

impl MaskAdd1Top {
    #[doc = "Specific Address Mask. Setting a bit to one masks the corresponding bit in the specific address 1 register (47 to 32 bits)."]
    #[inline(always)]
    pub fn address_mask_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, MaskAdd1Top_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,MaskAdd1Top_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for MaskAdd1Top {
    #[inline(always)]
    fn default() -> MaskAdd1Top {
        <crate::RegValueT<MaskAdd1Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaAddrOrMask_SPEC;
impl crate::sealed::RegSpec for DmaAddrOrMask_SPEC {
    type DataType = u32;
}

#[doc = "Receive DMA Data Buffer Address Mask"]
pub type DmaAddrOrMask = crate::RegValueT<DmaAddrOrMask_SPEC>;

impl DmaAddrOrMask {
    #[doc = "Data Buffer Address Mask Enable. These bits are associated directly with bits\\[31:28\\].When bit 0 is set, the AXI/AHB address bit 28 used for accessing the receive data buffers will be forced to the value stored in bit 28 of this register. When bit 1 is set, the AXI/AHB address bit 29 used for accessing the receive data buffers will be forced to the value stored in bit 29 of this register. When bit 2 is set, the AXI/AHB address bit 30 used for accessing the receive data buffers will be forced to the value stored in bit 30 of this register. When bit 3 is set, the AXI/AHB address bit 31 used for accessing the receive data buffers will be forced to the value stored in bit 31 of this register. When these bits are clear, the associated value stored in bits 31:28 have no effect on the AXI/AHB address used for receive data buffer accesses. Any changes to this register will be ignored while the DMA is currently processing a receive packet. It will only affect the next full packet to be written to external memory."]
    #[inline(always)]
    pub fn mask_enable(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, DmaAddrOrMask_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,DmaAddrOrMask_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Data Buffer Address Mask Value. Values used to force bits 31:28 of the receive data buffer AHB address to a particular value when the associated enable bits stored in this register \\[3:0\\] are set. Any changes to this register will be ignored while the DMA is currently processing a receive packet. It will only affect the next full packet to be written to external system memory."]
    #[inline(always)]
    pub fn mask_value_da(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, DmaAddrOrMask_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,DmaAddrOrMask_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DmaAddrOrMask {
    #[inline(always)]
    fn default() -> DmaAddrOrMask {
        <crate::RegValueT<DmaAddrOrMask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxPtpUnicast_SPEC;
impl crate::sealed::RegSpec for RxPtpUnicast_SPEC {
    type DataType = u32;
}

#[doc = "PTP RX unicast IP destination address"]
pub type RxPtpUnicast = crate::RegValueT<RxPtpUnicast_SPEC>;

impl RxPtpUnicast {
    #[doc = "Unicast IP destination address. Used for detection of PTP frames on receive path."]
    #[inline(always)]
    pub fn address_unicast(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        RxPtpUnicast_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            RxPtpUnicast_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RxPtpUnicast {
    #[inline(always)]
    fn default() -> RxPtpUnicast {
        <crate::RegValueT<RxPtpUnicast_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxPtpUnicast_SPEC;
impl crate::sealed::RegSpec for TxPtpUnicast_SPEC {
    type DataType = u32;
}

#[doc = "PTP TX unicast IP destination address"]
pub type TxPtpUnicast = crate::RegValueT<TxPtpUnicast_SPEC>;

impl TxPtpUnicast {
    #[doc = "Unicast IP destination address. Used for detection of PTP frames on transmit path."]
    #[inline(always)]
    pub fn address_unicast(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TxPtpUnicast_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TxPtpUnicast_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxPtpUnicast {
    #[inline(always)]
    fn default() -> TxPtpUnicast {
        <crate::RegValueT<TxPtpUnicast_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuNsecCmp_SPEC;
impl crate::sealed::RegSpec for TsuNsecCmp_SPEC {
    type DataType = u32;
}

#[doc = "TSU timer comparison value nanoseconds"]
pub type TsuNsecCmp = crate::RegValueT<TsuNsecCmp_SPEC>;

impl TsuNsecCmp {
    #[doc = "TSU timer comparison value (ns). Value is compared to the bits\\[45:24\\] of the TSU timer count value (upper 22 bits of nanosecond value)."]
    #[inline(always)]
    pub fn comparison_nsec(
        self,
    ) -> crate::common::RegisterField<0, 0x3fffff, 1, 0, u32, u32, TsuNsecCmp_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            TsuNsecCmp_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuNsecCmp {
    #[inline(always)]
    fn default() -> TsuNsecCmp {
        <crate::RegValueT<TsuNsecCmp_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuSecCmp_SPEC;
impl crate::sealed::RegSpec for TsuSecCmp_SPEC {
    type DataType = u32;
}

#[doc = "TSU timer comparison value seconds (31 to 0 bits)"]
pub type TsuSecCmp = crate::RegValueT<TsuSecCmp_SPEC>;

impl TsuSecCmp {
    #[doc = "TSU timer comparison value (s). Value is compared to seconds value bits \\[31:0\\] of the TSU timer count value."]
    #[inline(always)]
    pub fn comparison_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuSecCmp_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuSecCmp_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuSecCmp {
    #[inline(always)]
    fn default() -> TsuSecCmp {
        <crate::RegValueT<TsuSecCmp_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuMsbSecCmp_SPEC;
impl crate::sealed::RegSpec for TsuMsbSecCmp_SPEC {
    type DataType = u32;
}

#[doc = "TSU timer comparison value seconds (47 to 32 bits)"]
pub type TsuMsbSecCmp = crate::RegValueT<TsuMsbSecCmp_SPEC>;

impl TsuMsbSecCmp {
    #[doc = "TSU timer comparison value (s). Value is compared to the top 16 bits (most significant 16-bits {47:32\\] of seconds value) of the TSU timer count value."]
    #[inline(always)]
    pub fn comparison_msb_sec(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TsuMsbSecCmp_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuMsbSecCmp_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuMsbSecCmp {
    #[inline(always)]
    fn default() -> TsuMsbSecCmp {
        <crate::RegValueT<TsuMsbSecCmp_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPtpTxMsbSec_SPEC;
impl crate::sealed::RegSpec for TsuPtpTxMsbSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Event Frame Transmitted Seconds Register (47 to 32 bits)"]
pub type TsuPtpTxMsbSec = crate::RegValueT<TsuPtpTxMsbSec_SPEC>;

impl TsuPtpTxMsbSec {
    #[doc = "PTP Event Frame TX Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP transmit primary event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP sync or delay_req frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_seconds(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuPtpTxMsbSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuPtpTxMsbSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPtpTxMsbSec {
    #[inline(always)]
    fn default() -> TsuPtpTxMsbSec {
        <crate::RegValueT<TsuPtpTxMsbSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPtpRxMsbSec_SPEC;
impl crate::sealed::RegSpec for TsuPtpRxMsbSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Event Frame Received Seconds Register (47 to 32 bits)"]
pub type TsuPtpRxMsbSec = crate::RegValueT<TsuPtpRxMsbSec_SPEC>;

impl TsuPtpRxMsbSec {
    #[doc = "PTP Event Frame TX Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP receive primary event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP sync or delay_req frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_seconds(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuPtpRxMsbSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuPtpRxMsbSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPtpRxMsbSec {
    #[inline(always)]
    fn default() -> TsuPtpRxMsbSec {
        <crate::RegValueT<TsuPtpRxMsbSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPeerTxMsbSec_SPEC;
impl crate::sealed::RegSpec for TsuPeerTxMsbSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Peer Event Frame Transmitted Seconds Register (47 to 32 bits)"]
pub type TsuPeerTxMsbSec = crate::RegValueT<TsuPeerTxMsbSec_SPEC>;

impl TsuPeerTxMsbSec {
    #[doc = "PTP Peer Event Frame TX Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP transmit peer event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP pdelay_req or pdelay_resp frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_seconds(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuPeerTxMsbSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuPeerTxMsbSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPeerTxMsbSec {
    #[inline(always)]
    fn default() -> TsuPeerTxMsbSec {
        <crate::RegValueT<TsuPeerTxMsbSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPeerRxMsbSec_SPEC;
impl crate::sealed::RegSpec for TsuPeerRxMsbSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Peer Event Frame Received Seconds Register (47 to 32 bits)"]
pub type TsuPeerRxMsbSec = crate::RegValueT<TsuPeerRxMsbSec_SPEC>;

impl TsuPeerRxMsbSec {
    #[doc = "PTP Peer Event Frame RX Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP receive peer event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP pdelay_req or pdelay_resp frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_seconds(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuPeerRxMsbSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuPeerRxMsbSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPeerRxMsbSec {
    #[inline(always)]
    fn default() -> TsuPeerRxMsbSec {
        <crate::RegValueT<TsuPeerRxMsbSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DpramFillDbg_SPEC;
impl crate::sealed::RegSpec for DpramFillDbg_SPEC {
    type DataType = u32;
}

#[doc = "The fill levels for the TX & RX packet buffers can be read using this register, including the fill level for each queue in the TX direction."]
pub type DpramFillDbg = crate::RegValueT<DpramFillDbg_SPEC>;

impl DpramFillDbg {
    #[doc = "TX/RX Fill Level select - report the fill level for the TX or RX packet buffer."]
    #[inline(always)]
    pub fn dma_tx_rx_fill_level_select(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DpramFillDbg_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,DpramFillDbg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "TX queue fill level select - select what TX queue to report fill levels for."]
    #[inline(always)]
    pub fn dma_tx_q_fill_level_select(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DpramFillDbg_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,DpramFillDbg_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Fill Level - TX or RX packet buffer fill level, selected by the DMA_TX_Q_FILL_LEVEL_SELECT and DMA_TX_RX_FILL_LEVEL_SELECT bit fields. Read this register to determine the fill level."]
    #[inline(always)]
    pub fn dma_tx_rx_fill_level(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, DpramFillDbg_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            DpramFillDbg_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DpramFillDbg {
    #[inline(always)]
    fn default() -> DpramFillDbg {
        <crate::RegValueT<DpramFillDbg_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RevisionReg_SPEC;
impl crate::sealed::RegSpec for RevisionReg_SPEC {
    type DataType = u32;
}

#[doc = "This register indicates a Cadence module identification number and module revision. The value of this register is read only as defined by `gem_revision_reg_value"]
pub type RevisionReg = crate::RegValueT<RevisionReg_SPEC>;

impl RevisionReg {
    #[doc = "Module revision - fixed value specific to the revision of the design which is incremented for each non-fix release of the IP."]
    #[inline(always)]
    pub fn module_revision(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, RevisionReg_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,RevisionReg_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Module identification number - for the GEM, this value is fixed."]
    #[inline(always)]
    pub fn module_identification_number(
        self,
    ) -> crate::common::RegisterField<16, 0xfff, 1, 0, u16, u16, RevisionReg_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xfff,1,0,u16,u16,RevisionReg_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Fix number - incremented for fix releases."]
    #[inline(always)]
    pub fn fix_number(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, RevisionReg_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,RevisionReg_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RevisionReg {
    #[inline(always)]
    fn default() -> RevisionReg {
        <crate::RegValueT<RevisionReg_SPEC> as RegisterValue<_>>::new(459017)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OctetsTxedBottom_SPEC;
impl crate::sealed::RegSpec for OctetsTxedBottom_SPEC {
    type DataType = u32;
}

#[doc = "Octets Transmitted lower bits (31 to 0 bits)"]
pub type OctetsTxedBottom = crate::RegValueT<OctetsTxedBottom_SPEC>;

impl OctetsTxedBottom {
    #[doc = "Transmitted octets in frame without errors \\[31:0\\]. The number of octets transmitted in valid frames of any type. This counter is 48-bits, and is read through two registers. This count does not include octets from automatically generated pause frames."]
    #[inline(always)]
    pub fn count_bottom(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        OctetsTxedBottom_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            OctetsTxedBottom_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for OctetsTxedBottom {
    #[inline(always)]
    fn default() -> OctetsTxedBottom {
        <crate::RegValueT<OctetsTxedBottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OctetsTxedTop_SPEC;
impl crate::sealed::RegSpec for OctetsTxedTop_SPEC {
    type DataType = u32;
}

#[doc = "Octets Transmitted higher bits (47 to 32 bits)"]
pub type OctetsTxedTop = crate::RegValueT<OctetsTxedTop_SPEC>;

impl OctetsTxedTop {
    #[doc = "Transmitted octets in frame without errors \\[47:32\\]. The number of octets transmitted in valid frames of any type. This counter is 48-bits, and is read through two registers. This count does not include octets from automatically generated pause frames."]
    #[inline(always)]
    pub fn count_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, OctetsTxedTop_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            OctetsTxedTop_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for OctetsTxedTop {
    #[inline(always)]
    fn default() -> OctetsTxedTop {
        <crate::RegValueT<OctetsTxedTop_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxedOk_SPEC;
impl crate::sealed::RegSpec for FramesTxedOk_SPEC {
    type DataType = u32;
}

#[doc = "Frames Transmitted"]
pub type FramesTxedOk = crate::RegValueT<FramesTxedOk_SPEC>;

impl FramesTxedOk {
    #[doc = "Frames transmitted without error. A 32 bit register counting the number of frames successfully transmitted, i.e. no under run and not too many retries. Excludes pause frames."]
    #[inline(always)]
    pub fn count_ok(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxedOk_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxedOk_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxedOk {
    #[inline(always)]
    fn default() -> FramesTxedOk {
        <crate::RegValueT<FramesTxedOk_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BroadcastTxed_SPEC;
impl crate::sealed::RegSpec for BroadcastTxed_SPEC {
    type DataType = u32;
}

#[doc = "Broadcast Frames Transmitted"]
pub type BroadcastTxed = crate::RegValueT<BroadcastTxed_SPEC>;

impl BroadcastTxed {
    #[doc = "Broadcast frames transmitted without error. A 32 bit register counting the number of broadcast frames successfully transmitted without error, i.e. no under run and not too many retries. Excludes pause frames."]
    #[inline(always)]
    pub fn count_broadcast(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BroadcastTxed_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BroadcastTxed_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BroadcastTxed {
    #[inline(always)]
    fn default() -> BroadcastTxed {
        <crate::RegValueT<BroadcastTxed_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MulticastTxed_SPEC;
impl crate::sealed::RegSpec for MulticastTxed_SPEC {
    type DataType = u32;
}

#[doc = "Multicast Frames Transmitted"]
pub type MulticastTxed = crate::RegValueT<MulticastTxed_SPEC>;

impl MulticastTxed {
    #[doc = "Multicast frames transmitted without error. A 32 bit register counting the number of multicast frames successfully transmitted without error, i.e. no under run and not too many retries. Excludes pause frames."]
    #[inline(always)]
    pub fn count_multicast(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        MulticastTxed_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            MulticastTxed_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for MulticastTxed {
    #[inline(always)]
    fn default() -> MulticastTxed {
        <crate::RegValueT<MulticastTxed_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PauseFramesTxed_SPEC;
impl crate::sealed::RegSpec for PauseFramesTxed_SPEC {
    type DataType = u32;
}

#[doc = "Pause Frames Transmitted"]
pub type PauseFramesTxed = crate::RegValueT<PauseFramesTxed_SPEC>;

impl PauseFramesTxed {
    #[doc = "Transmitted pause frames - a 16 bit register counting the number of pause frames transmitted. Only pause frames triggered by the register interface or through the external pause pins are counted as pause frames. Pause frames received through the external FIFO interface are counted in the frames transmitted counter."]
    #[inline(always)]
    pub fn count_pause(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        PauseFramesTxed_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            PauseFramesTxed_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PauseFramesTxed {
    #[inline(always)]
    fn default() -> PauseFramesTxed {
        <crate::RegValueT<PauseFramesTxed_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed64_SPEC;
impl crate::sealed::RegSpec for FramesTxed64_SPEC {
    type DataType = u32;
}

#[doc = "64 Byte Frames Transmitted"]
pub type FramesTxed64 = crate::RegValueT<FramesTxed64_SPEC>;

impl FramesTxed64 {
    #[doc = "64 byte frames transmitted without error. A 32 bit register counting the number of 64 byte frames successfully transmitted without error, i.e. no under run and not too many retries. Excludes pause frames."]
    #[inline(always)]
    pub fn count_64(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed64_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed64_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed64 {
    #[inline(always)]
    fn default() -> FramesTxed64 {
        <crate::RegValueT<FramesTxed64_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed65_SPEC;
impl crate::sealed::RegSpec for FramesTxed65_SPEC {
    type DataType = u32;
}

#[doc = "65 to 127 Byte Frames Transmitted"]
pub type FramesTxed65 = crate::RegValueT<FramesTxed65_SPEC>;

impl FramesTxed65 {
    #[doc = "65 to127 byte frames transmitted without error. A 32 bit register counting the number of 65 to127 byte frames successfully transmitted without error, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count_65(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed65_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed65_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed65 {
    #[inline(always)]
    fn default() -> FramesTxed65 {
        <crate::RegValueT<FramesTxed65_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed128_SPEC;
impl crate::sealed::RegSpec for FramesTxed128_SPEC {
    type DataType = u32;
}

#[doc = "128 to 255 Byte Frames Transmitted"]
pub type FramesTxed128 = crate::RegValueT<FramesTxed128_SPEC>;

impl FramesTxed128 {
    #[doc = "128 to 255 byte frames transmitted without error. A 32 bit register counting the number of 128 to 255 byte frames successfully transmitted without error, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count_128(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed128_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed128_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed128 {
    #[inline(always)]
    fn default() -> FramesTxed128 {
        <crate::RegValueT<FramesTxed128_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed256_SPEC;
impl crate::sealed::RegSpec for FramesTxed256_SPEC {
    type DataType = u32;
}

#[doc = "256 to 511 Byte Frames Transmitted"]
pub type FramesTxed256 = crate::RegValueT<FramesTxed256_SPEC>;

impl FramesTxed256 {
    #[doc = "256 to 511 byte frames transmitted without error. A 32 bit register counting the number of 256 to 511 byte frames successfully transmitted without error, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count_256(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed256_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed256_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed256 {
    #[inline(always)]
    fn default() -> FramesTxed256 {
        <crate::RegValueT<FramesTxed256_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed512_SPEC;
impl crate::sealed::RegSpec for FramesTxed512_SPEC {
    type DataType = u32;
}

#[doc = "512 to 1023 Byte Frames Transmitted"]
pub type FramesTxed512 = crate::RegValueT<FramesTxed512_SPEC>;

impl FramesTxed512 {
    #[doc = "512 to 1023 byte frames transmitted without error. A 32 bit register counting the number of 512 to 1023 byte frames successfully transmitted without error, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count_512(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed512_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed512_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed512 {
    #[inline(always)]
    fn default() -> FramesTxed512 {
        <crate::RegValueT<FramesTxed512_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed1024_SPEC;
impl crate::sealed::RegSpec for FramesTxed1024_SPEC {
    type DataType = u32;
}

#[doc = "1024 to 1518 Byte Frames Transmitted"]
pub type FramesTxed1024 = crate::RegValueT<FramesTxed1024_SPEC>;

impl FramesTxed1024 {
    #[doc = "1024 to 1518 byte frames transmitted without error. A 32 bit register counting the number of 1024 to 1518 byte frames successfully transmitted without error, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count_1024(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed1024_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed1024_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed1024 {
    #[inline(always)]
    fn default() -> FramesTxed1024 {
        <crate::RegValueT<FramesTxed1024_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesTxed1519_SPEC;
impl crate::sealed::RegSpec for FramesTxed1519_SPEC {
    type DataType = u32;
}

#[doc = "Greater Than 1518 Byte Frames Transmitted"]
pub type FramesTxed1519 = crate::RegValueT<FramesTxed1519_SPEC>;

impl FramesTxed1519 {
    #[doc = "Greater than 1518 byte frames transmitted without error. A 32 bit register counting the number of 1518 or above byte frames successfully transmitted without error, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count_1519(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesTxed1519_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesTxed1519_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesTxed1519 {
    #[inline(always)]
    fn default() -> FramesTxed1519 {
        <crate::RegValueT<FramesTxed1519_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxUnderruns_SPEC;
impl crate::sealed::RegSpec for TxUnderruns_SPEC {
    type DataType = u32;
}

#[doc = "Transmit Under Runs"]
pub type TxUnderruns = crate::RegValueT<TxUnderruns_SPEC>;

impl TxUnderruns {
    #[doc = "Transmit under runs - a 10 bit register counting the number of frames not transmitted due to a transmit under run. If this register is incremented then no other statistics register is incremented."]
    #[inline(always)]
    pub fn count_un(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, TxUnderruns_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,TxUnderruns_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TxUnderruns {
    #[inline(always)]
    fn default() -> TxUnderruns {
        <crate::RegValueT<TxUnderruns_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SingleCollisions_SPEC;
impl crate::sealed::RegSpec for SingleCollisions_SPEC {
    type DataType = u32;
}

#[doc = "Single Collision Frames. Presents in design but not support."]
pub type SingleCollisions = crate::RegValueT<SingleCollisions_SPEC>;

impl SingleCollisions {
    #[doc = "Single collision frames - an 18 bit register counting the number of frames experiencing a single collision before being successfully transmitted, i.e. no under run."]
    #[inline(always)]
    pub fn count14(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        SingleCollisions_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            SingleCollisions_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SingleCollisions {
    #[inline(always)]
    fn default() -> SingleCollisions {
        <crate::RegValueT<SingleCollisions_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MultipleCollisions_SPEC;
impl crate::sealed::RegSpec for MultipleCollisions_SPEC {
    type DataType = u32;
}

#[doc = "Multiple Collision Frames. Presents in design but not support."]
pub type MultipleCollisions = crate::RegValueT<MultipleCollisions_SPEC>;

impl MultipleCollisions {
    #[doc = "Multiple collision frames - an 18 bit register counting the number of frames experiencing between two and fifteen collisions prior to being successfully transmitted, i.e. no under run and not too many retries."]
    #[inline(always)]
    pub fn count15(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        MultipleCollisions_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            MultipleCollisions_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for MultipleCollisions {
    #[inline(always)]
    fn default() -> MultipleCollisions {
        <crate::RegValueT<MultipleCollisions_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExcessiveCollisions_SPEC;
impl crate::sealed::RegSpec for ExcessiveCollisions_SPEC {
    type DataType = u32;
}

#[doc = "Excessive Collisions.  Presents in design but not support."]
pub type ExcessiveCollisions = crate::RegValueT<ExcessiveCollisions_SPEC>;

impl ExcessiveCollisions {
    #[doc = "Excessive collisions - a 10 bit register counting the number of frames that failed to be transmitted because they experienced 16 collisions."]
    #[inline(always)]
    pub fn count16(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        ExcessiveCollisions_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            ExcessiveCollisions_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ExcessiveCollisions {
    #[inline(always)]
    fn default() -> ExcessiveCollisions {
        <crate::RegValueT<ExcessiveCollisions_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct LateCollisions_SPEC;
impl crate::sealed::RegSpec for LateCollisions_SPEC {
    type DataType = u32;
}

#[doc = "Late Collisions.  Presents in design but not support."]
pub type LateCollisions = crate::RegValueT<LateCollisions_SPEC>;

impl LateCollisions {
    #[doc = "Late collisions - a 10 bit register counting the number of late collision occurring after the slot time (512 bits) has expired. In 10/100 mode, late collisions are counted twice i.e. both as a collision and a late collision. In gigabit mode, a late collision causes the transmission to be aborted, thus the single and multi collision registers are not updated."]
    #[inline(always)]
    pub fn count17(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, LateCollisions_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            LateCollisions_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for LateCollisions {
    #[inline(always)]
    fn default() -> LateCollisions {
        <crate::RegValueT<LateCollisions_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DeferredFrames_SPEC;
impl crate::sealed::RegSpec for DeferredFrames_SPEC {
    type DataType = u32;
}

#[doc = "Deferred Transmission Frames.  Presents in design but not support."]
pub type DeferredFrames = crate::RegValueT<DeferredFrames_SPEC>;

impl DeferredFrames {
    #[doc = "Deferred transmission frames - an 18 bit register counting the number of frames experiencing deferral due to carrier sense being active on their first attempt at transmission. Frames involved in any collision are not counted nor are frames that experienced a transmit under run."]
    #[inline(always)]
    pub fn count18(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        DeferredFrames_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            DeferredFrames_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DeferredFrames {
    #[inline(always)]
    fn default() -> DeferredFrames {
        <crate::RegValueT<DeferredFrames_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrsErrors_SPEC;
impl crate::sealed::RegSpec for CrsErrors_SPEC {
    type DataType = u32;
}

#[doc = "Carrier Sense Errors.  Presents in design but not support."]
pub type CrsErrors = crate::RegValueT<CrsErrors_SPEC>;

impl CrsErrors {
    #[doc = "Carrier sense errors - a 10 bit register counting the number of frames transmitted where carrier sense was not seen during transmission or where carrier sense was deasserted after being asserted in a transmit frame without collision (no under run). Only incremented in half duplex mode. The only effect of a carrier sense error is to increment this register. The behaviour of the other statistics registers is unaffected by the detection of a carrier sense error."]
    #[inline(always)]
    pub fn count19(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, CrsErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,CrsErrors_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for CrsErrors {
    #[inline(always)]
    fn default() -> CrsErrors {
        <crate::RegValueT<CrsErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OctetsRxedBottom_SPEC;
impl crate::sealed::RegSpec for OctetsRxedBottom_SPEC {
    type DataType = u32;
}

#[doc = "Octets Received (31 to 0 bits)"]
pub type OctetsRxedBottom = crate::RegValueT<OctetsRxedBottom_SPEC>;

impl OctetsRxedBottom {
    #[doc = "Received octets in frame without errors \\[31:0\\]. The number of octets received in valid frames of any type. This counter is 48-bits and is read through two registers. This count does not include octets from pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_bottom(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        OctetsRxedBottom_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            OctetsRxedBottom_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for OctetsRxedBottom {
    #[inline(always)]
    fn default() -> OctetsRxedBottom {
        <crate::RegValueT<OctetsRxedBottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OctetsRxedTop_SPEC;
impl crate::sealed::RegSpec for OctetsRxedTop_SPEC {
    type DataType = u32;
}

#[doc = "Octets Received (47 to 32 bits)"]
pub type OctetsRxedTop = crate::RegValueT<OctetsRxedTop_SPEC>;

impl OctetsRxedTop {
    #[doc = "Received octets in frame without errors \\[47:32\\]. The number of octets received in valid frames of any type. This counter is 48-bits and is read through two registers. This count does not include octets from pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_top(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, OctetsRxedTop_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            OctetsRxedTop_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for OctetsRxedTop {
    #[inline(always)]
    fn default() -> OctetsRxedTop {
        <crate::RegValueT<OctetsRxedTop_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxedOk_SPEC;
impl crate::sealed::RegSpec for FramesRxedOk_SPEC {
    type DataType = u32;
}

#[doc = "Frames Received"]
pub type FramesRxedOk = crate::RegValueT<FramesRxedOk_SPEC>;

impl FramesRxedOk {
    #[doc = "Frames received without error. A 32 bit register counting the number of frames successfully received. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_ok(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxedOk_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxedOk_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxedOk {
    #[inline(always)]
    fn default() -> FramesRxedOk {
        <crate::RegValueT<FramesRxedOk_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BroadcastRxed_SPEC;
impl crate::sealed::RegSpec for BroadcastRxed_SPEC {
    type DataType = u32;
}

#[doc = "Broadcast Frames Received"]
pub type BroadcastRxed = crate::RegValueT<BroadcastRxed_SPEC>;

impl BroadcastRxed {
    #[doc = "Broadcast frames received without error. A 32 bit register counting the number of broadcast frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_broadcast(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BroadcastRxed_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BroadcastRxed_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BroadcastRxed {
    #[inline(always)]
    fn default() -> BroadcastRxed {
        <crate::RegValueT<BroadcastRxed_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MulticastRxed_SPEC;
impl crate::sealed::RegSpec for MulticastRxed_SPEC {
    type DataType = u32;
}

#[doc = "Multicast Frames Received"]
pub type MulticastRxed = crate::RegValueT<MulticastRxed_SPEC>;

impl MulticastRxed {
    #[doc = "Multicast frames received without error. A 32 bit register counting the number of multicast frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_multicast(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        MulticastRxed_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            MulticastRxed_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for MulticastRxed {
    #[inline(always)]
    fn default() -> MulticastRxed {
        <crate::RegValueT<MulticastRxed_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PauseFramesRxed_SPEC;
impl crate::sealed::RegSpec for PauseFramesRxed_SPEC {
    type DataType = u32;
}

#[doc = "Pause Frames Received"]
pub type PauseFramesRxed = crate::RegValueT<PauseFramesRxed_SPEC>;

impl PauseFramesRxed {
    #[doc = "Received pause frames - a 16 bit register counting the number of pause frames received without error."]
    #[inline(always)]
    pub fn count_pause(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        PauseFramesRxed_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            PauseFramesRxed_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PauseFramesRxed {
    #[inline(always)]
    fn default() -> PauseFramesRxed {
        <crate::RegValueT<PauseFramesRxed_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed64_SPEC;
impl crate::sealed::RegSpec for FramesRxed64_SPEC {
    type DataType = u32;
}

#[doc = "64 Byte Frames Received"]
pub type FramesRxed64 = crate::RegValueT<FramesRxed64_SPEC>;

impl FramesRxed64 {
    #[doc = "64 byte frames received without error. A 32 bit register counting the number of 64 byte frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_64(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed64_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed64_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed64 {
    #[inline(always)]
    fn default() -> FramesRxed64 {
        <crate::RegValueT<FramesRxed64_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed65_SPEC;
impl crate::sealed::RegSpec for FramesRxed65_SPEC {
    type DataType = u32;
}

#[doc = "65 to 127 Byte Frames Received"]
pub type FramesRxed65 = crate::RegValueT<FramesRxed65_SPEC>;

impl FramesRxed65 {
    #[doc = "65 to 127 byte frames received without error. A 32 bit register counting the number of 65 to 127 byte frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_65(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed65_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed65_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed65 {
    #[inline(always)]
    fn default() -> FramesRxed65 {
        <crate::RegValueT<FramesRxed65_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed128_SPEC;
impl crate::sealed::RegSpec for FramesRxed128_SPEC {
    type DataType = u32;
}

#[doc = "128 to 255 Byte Frames Received"]
pub type FramesRxed128 = crate::RegValueT<FramesRxed128_SPEC>;

impl FramesRxed128 {
    #[doc = "128 to 255 byte frames received without error. A 32 bit register counting the number of 128 to 255 byte frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_128(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed128_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed128_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed128 {
    #[inline(always)]
    fn default() -> FramesRxed128 {
        <crate::RegValueT<FramesRxed128_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed256_SPEC;
impl crate::sealed::RegSpec for FramesRxed256_SPEC {
    type DataType = u32;
}

#[doc = "256 to 511 Byte Frames Received"]
pub type FramesRxed256 = crate::RegValueT<FramesRxed256_SPEC>;

impl FramesRxed256 {
    #[doc = "256 to 511 byte frames received without error. A 32 bit register counting the number of 256 to 511 byte frames successfully transmitted without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_256(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed256_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed256_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed256 {
    #[inline(always)]
    fn default() -> FramesRxed256 {
        <crate::RegValueT<FramesRxed256_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed512_SPEC;
impl crate::sealed::RegSpec for FramesRxed512_SPEC {
    type DataType = u32;
}

#[doc = "512 to 1023 Byte Frames Received"]
pub type FramesRxed512 = crate::RegValueT<FramesRxed512_SPEC>;

impl FramesRxed512 {
    #[doc = "512 to 1023 byte frames received without error. A 32 bit register counting the number of 512 to 1023 byte frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_512(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed512_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed512_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed512 {
    #[inline(always)]
    fn default() -> FramesRxed512 {
        <crate::RegValueT<FramesRxed512_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed1024_SPEC;
impl crate::sealed::RegSpec for FramesRxed1024_SPEC {
    type DataType = u32;
}

#[doc = "1024 to 1518 Byte Frames Received"]
pub type FramesRxed1024 = crate::RegValueT<FramesRxed1024_SPEC>;

impl FramesRxed1024 {
    #[doc = "1024 to 1518 byte frames received without error. A 32 bit register counting the number of 1024 to 1518 byte frames successfully received without error. Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_1024(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed1024_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed1024_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed1024 {
    #[inline(always)]
    fn default() -> FramesRxed1024 {
        <crate::RegValueT<FramesRxed1024_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FramesRxed1519_SPEC;
impl crate::sealed::RegSpec for FramesRxed1519_SPEC {
    type DataType = u32;
}

#[doc = "1519 to maximum Byte Frames Received"]
pub type FramesRxed1519 = crate::RegValueT<FramesRxed1519_SPEC>;

impl FramesRxed1519 {
    #[doc = "1519 to maximum byte frames received without error. A 32 bit register counting the number of 1519 byte or above frames successfully received without error. Maximum frame size is determined by the network configuration register bit 8 (1536 maximum frame size) or bit 3 (jumbo frame size). Excludes pause frames, and is only incremented if the frame is successfully filtered."]
    #[inline(always)]
    pub fn count_1519(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        FramesRxed1519_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            FramesRxed1519_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for FramesRxed1519 {
    #[inline(always)]
    fn default() -> FramesRxed1519 {
        <crate::RegValueT<FramesRxed1519_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UndersizeFrames_SPEC;
impl crate::sealed::RegSpec for UndersizeFrames_SPEC {
    type DataType = u32;
}

#[doc = "Undersized Frames Received"]
pub type UndersizeFrames = crate::RegValueT<UndersizeFrames_SPEC>;

impl UndersizeFrames {
    #[doc = "Undersize frames received - a 10 bit register counting the number of frames received less than 64 bytes in length (10/100 mode or gigabit mode, full duplex) that do not have either a CRC error or an alignment error. In gigabit mode, half duplex, this register counts either frames not conforming to the minimum slot time of 512 bytes or frames not conforming to the minimum frame size once bursting is active."]
    #[inline(always)]
    pub fn count_undersize(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        UndersizeFrames_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            UndersizeFrames_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for UndersizeFrames {
    #[inline(always)]
    fn default() -> UndersizeFrames {
        <crate::RegValueT<UndersizeFrames_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExcessiveRxLength_SPEC;
impl crate::sealed::RegSpec for ExcessiveRxLength_SPEC {
    type DataType = u32;
}

#[doc = "Oversize Frames Received"]
pub type ExcessiveRxLength = crate::RegValueT<ExcessiveRxLength_SPEC>;

impl ExcessiveRxLength {
    #[doc = "Oversize frames received - a 10 bit register counting the number of frames received exceeding 1518 bytes (1536 bytes if bit 8 is set in network configuration register, 10,240 bytes if bit 3 is set in the network configuration register) in length but do not have either a CRC error, an alignment error nor a receive symbol error."]
    #[inline(always)]
    pub fn count_oversize(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        ExcessiveRxLength_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            ExcessiveRxLength_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ExcessiveRxLength {
    #[inline(always)]
    fn default() -> ExcessiveRxLength {
        <crate::RegValueT<ExcessiveRxLength_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxJabbers_SPEC;
impl crate::sealed::RegSpec for RxJabbers_SPEC {
    type DataType = u32;
}

#[doc = "Jabbers Received"]
pub type RxJabbers = crate::RegValueT<RxJabbers_SPEC>;

impl RxJabbers {
    #[doc = "Jabbers received - a 10 bit register counting the number of frames received exceeding 1518 bytes (1536 if bit 8 set in network configuration register, 10,240 bytes if bit 3 is set in the network configuration register) in length and have either a CRC error, an alignment error or a receive symbol error."]
    #[inline(always)]
    pub fn count_jabbers(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, RxJabbers_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,RxJabbers_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxJabbers {
    #[inline(always)]
    fn default() -> RxJabbers {
        <crate::RegValueT<RxJabbers_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FcsErrors_SPEC;
impl crate::sealed::RegSpec for FcsErrors_SPEC {
    type DataType = u32;
}

#[doc = "Frame Check Sequence Errors"]
pub type FcsErrors = crate::RegValueT<FcsErrors_SPEC>;

impl FcsErrors {
    #[doc = "Frame check sequence errors - a 10 bit register counting frames that are an integral number of bytes, have bad CRC and are between 64 and 1518 bytes in length (1536 if bit 8 set in network configuration register, 10,240 bytes if bit 3 is set in the network configuration register). This register is also incremented if a symbol error is detected and the frame is of valid length and has an integral number of bytes. This register is incremented for a frame with bad FCS, regardless of whether it is copied to memory due to ignore FCS mode being enabled in bit 26 of the network configuration register."]
    #[inline(always)]
    pub fn count_fcs_err(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, FcsErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,FcsErrors_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for FcsErrors {
    #[inline(always)]
    fn default() -> FcsErrors {
        <crate::RegValueT<FcsErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxLengthErrors_SPEC;
impl crate::sealed::RegSpec for RxLengthErrors_SPEC {
    type DataType = u32;
}

#[doc = "Length Field Frame Errors"]
pub type RxLengthErrors = crate::RegValueT<RxLengthErrors_SPEC>;

impl RxLengthErrors {
    #[doc = "Length field frame errors - this 10-bit register counts the number of frames received that have a measured length shorter than that extracted from the length field (bytes 13 and 14). This condition is only counted if the value of the length field is less than 0x0600, the frame is not of excessive length and checking is enabled through bit 16 of the network configuration register."]
    #[inline(always)]
    pub fn count_length_err(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, RxLengthErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            RxLengthErrors_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RxLengthErrors {
    #[inline(always)]
    fn default() -> RxLengthErrors {
        <crate::RegValueT<RxLengthErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxSymbolErrors_SPEC;
impl crate::sealed::RegSpec for RxSymbolErrors_SPEC {
    type DataType = u32;
}

#[doc = "Receive Symbol Errors"]
pub type RxSymbolErrors = crate::RegValueT<RxSymbolErrors_SPEC>;

impl RxSymbolErrors {
    #[doc = "Receive symbol errors - a 10-bit register counting the number of frames that had rx_er asserted during reception. For 10/100 mode symbol errors are counted regardless of frame length checks. For gigabit mode the frame must satisfy slot time requirements in order to count a symbol error. Additionally, in gigabit half duplex mode, carrier extension errors are also recorded. Receive symbol errors will also be counted as an FCS or alignment error if the frame is between 64 and 1518 bytes (1536 bytes if bit 8 is set in the network configuration register, 10240 bytes if bit 3 is set in the network configuration register). If the frame is larger it will be recorded as a jabber error."]
    #[inline(always)]
    pub fn count_symbol_err(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, RxSymbolErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            RxSymbolErrors_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RxSymbolErrors {
    #[inline(always)]
    fn default() -> RxSymbolErrors {
        <crate::RegValueT<RxSymbolErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AlignmentErrors_SPEC;
impl crate::sealed::RegSpec for AlignmentErrors_SPEC {
    type DataType = u32;
}

#[doc = "Alignment Errors"]
pub type AlignmentErrors = crate::RegValueT<AlignmentErrors_SPEC>;

impl AlignmentErrors {
    #[doc = "Alignment errors - a 10 bit register counting frames that are not an integral number of bytes long and have bad CRC when their length is truncated to an integral number of bytes and are between 64 and 1518 bytes in length (1536 if bit 8 set in network configuration register, 10,240 bytes if bit 3 is set in the network configuration register). This register is also incremented if a symbol error is detected and the frame is of valid length and does not have an integral number of bytes."]
    #[inline(always)]
    pub fn count_alignment_error(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        AlignmentErrors_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            AlignmentErrors_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for AlignmentErrors {
    #[inline(always)]
    fn default() -> AlignmentErrors {
        <crate::RegValueT<AlignmentErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxResourceErrors_SPEC;
impl crate::sealed::RegSpec for RxResourceErrors_SPEC {
    type DataType = u32;
}

#[doc = "Receive Resource Errors"]
pub type RxResourceErrors = crate::RegValueT<RxResourceErrors_SPEC>;

impl RxResourceErrors {
    #[doc = "Receive resource errors - an 18 bit register counting the number of frames that were successfully received by the MAC (correct address matched frame and adequate slot time) but could not be copied to memory because no receive buffer was available. This occurs when the GEM reads a buffer descriptor with its ownership (or used) bit set."]
    #[inline(always)]
    pub fn count_resource_err(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ffff,
        1,
        0,
        u32,
        u32,
        RxResourceErrors_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3ffff,
            1,
            0,
            u32,
            u32,
            RxResourceErrors_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RxResourceErrors {
    #[inline(always)]
    fn default() -> RxResourceErrors {
        <crate::RegValueT<RxResourceErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxOverruns_SPEC;
impl crate::sealed::RegSpec for RxOverruns_SPEC {
    type DataType = u32;
}

#[doc = "Receive Overruns"]
pub type RxOverruns = crate::RegValueT<RxOverruns_SPEC>;

impl RxOverruns {
    #[doc = "Receive overruns - a 10 bit register counting the number of frames that are address recognized but were not copied to memory due to a receive overrun."]
    #[inline(always)]
    pub fn count_overrun(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, RxOverruns_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,RxOverruns_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxOverruns {
    #[inline(always)]
    fn default() -> RxOverruns {
        <crate::RegValueT<RxOverruns_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxIpCkErrors_SPEC;
impl crate::sealed::RegSpec for RxIpCkErrors_SPEC {
    type DataType = u32;
}

#[doc = "IP Header Checksum Errors"]
pub type RxIpCkErrors = crate::RegValueT<RxIpCkErrors_SPEC>;

impl RxIpCkErrors {
    #[doc = "IP header checksum errors - an 8-bit register counting the number of frames discarded due to an incorrect IP header checksum, but are between 64 and 1518 bytes (1536 bytes if bit 8 is set in the network configuration register or 10240 bytes if bit 3 is in the network configuration register) and do not have a CRC error, an alignment error, nor a symbol error."]
    #[inline(always)]
    pub fn count_ipck_err(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RxIpCkErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,RxIpCkErrors_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxIpCkErrors {
    #[inline(always)]
    fn default() -> RxIpCkErrors {
        <crate::RegValueT<RxIpCkErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxTcpCkErrors_SPEC;
impl crate::sealed::RegSpec for RxTcpCkErrors_SPEC {
    type DataType = u32;
}

#[doc = "TCP Checksum Errors"]
pub type RxTcpCkErrors = crate::RegValueT<RxTcpCkErrors_SPEC>;

impl RxTcpCkErrors {
    #[doc = "TCP checksum errors - an 8-bit register counting the number of frames discarded due to an incorrect TCP checksum, but are between 64 and 1518 bytes (1536 bytes if bit 8 is set in the network configuration register or 10240 bytes if bit 3 is in the network configuration register) and do not have a CRC error, an alignment error, nor a symbol error."]
    #[inline(always)]
    pub fn count_tcpck_err(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RxTcpCkErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,RxTcpCkErrors_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxTcpCkErrors {
    #[inline(always)]
    fn default() -> RxTcpCkErrors {
        <crate::RegValueT<RxTcpCkErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxUdpCkErrors_SPEC;
impl crate::sealed::RegSpec for RxUdpCkErrors_SPEC {
    type DataType = u32;
}

#[doc = "UDP Checksum Errors"]
pub type RxUdpCkErrors = crate::RegValueT<RxUdpCkErrors_SPEC>;

impl RxUdpCkErrors {
    #[doc = "UDP checksum errors - an 8-bit register counting the number of frames discarded due to an incorrect UDP checksum, but are between 64 and 1518 bytes (1536 bytes if bit 8 is set in the network configuration register or 10240 bytes if bit 3 is in the network configuration register) and do not have a CRC error, an alignment error, nor a symbol error."]
    #[inline(always)]
    pub fn count_udpck_err(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, RxUdpCkErrors_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,RxUdpCkErrors_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxUdpCkErrors {
    #[inline(always)]
    fn default() -> RxUdpCkErrors {
        <crate::RegValueT<RxUdpCkErrors_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AutoFlushedPkts_SPEC;
impl crate::sealed::RegSpec for AutoFlushedPkts_SPEC {
    type DataType = u32;
}

#[doc = "Receive DMA Flushed Packets"]
pub type AutoFlushedPkts = crate::RegValueT<AutoFlushedPkts_SPEC>;

impl AutoFlushedPkts {
    #[doc = "Flushed RX packets counter. A 16 bit register counting the number of frames that have been flushed from the receive SRAM based packet buffer due to one of the following reasons .1. When partial store and forward mode is enabled or bit 24 of the DMA configuration register is enabled, a packet is received while there is no AMBA (AXI/AHB) resource. 2. When partial store and forward mode is enabled and an AMBA (AXI/AHB) error is encountered while writing the packet data to external memory. When bit 18 of the network control register(software action to flush a packet from the head of the PBUF queue) is pulsed and the GEM DMA is not currently busy."]
    #[inline(always)]
    pub fn count_flushed(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        AutoFlushedPkts_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            AutoFlushedPkts_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for AutoFlushedPkts {
    #[inline(always)]
    fn default() -> AutoFlushedPkts {
        <crate::RegValueT<AutoFlushedPkts_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuTimerIncrSubNsec_SPEC;
impl crate::sealed::RegSpec for TsuTimerIncrSubNsec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Increment Register sub nsec"]
pub type TsuTimerIncrSubNsec = crate::RegValueT<TsuTimerIncrSubNsec_SPEC>;

impl TsuTimerIncrSubNsec {
    #[doc = "These are the most significant bits \\[23:8\\] of the sub-ns value by which the 1588 timer will be incremented each clock cycle. 24 bits of sub nanosecond precision gives resolution of approximately 5.86E-17 seconds (16 bits gives 15.2 femtoseconds)."]
    #[inline(always)]
    pub fn sub_ns_incr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuTimerIncrSubNsec_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuTimerIncrSubNsec_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "These are the least significant bits \\[7:0\\] of the sub-ns value by which the 1588 timer will be incremented each clock cycle."]
    #[inline(always)]
    pub fn sub_ns_incr_lsb(
        self,
    ) -> crate::common::RegisterField<
        24,
        0xff,
        1,
        0,
        u8,
        u8,
        TsuTimerIncrSubNsec_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            TsuTimerIncrSubNsec_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuTimerIncrSubNsec {
    #[inline(always)]
    fn default() -> TsuTimerIncrSubNsec {
        <crate::RegValueT<TsuTimerIncrSubNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuTimerMsbSec_SPEC;
impl crate::sealed::RegSpec for TsuTimerMsbSec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Seconds Register (47 to 32 bits)"]
pub type TsuTimerMsbSec = crate::RegValueT<TsuTimerMsbSec_SPEC>;

impl TsuTimerMsbSec {
    #[doc = "TSU timer value (s). Most significant 16 bits of seconds timer count. The register is writeable. The 48-bit counter increments by one when the 1588 nanoseconds counter counts to one second. It may also be incremented or decremented when the timer adjust register is written (if decremented from zero the 48-bit combined count would roll back to 0xFFFFFFFFFFFF). Note: The value of this register is used only when the lower 32 bit register is written to. This is to ensure a single update of the 48 bit seconds value"]
    #[inline(always)]
    pub fn timer_msb_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuTimerMsbSec_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuTimerMsbSec_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuTimerMsbSec {
    #[inline(always)]
    fn default() -> TsuTimerMsbSec {
        <crate::RegValueT<TsuTimerMsbSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuStrobeMsbSec_SPEC;
impl crate::sealed::RegSpec for TsuStrobeMsbSec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Sync Strobe Seconds Register (47 to 32 bits)"]
pub type TsuStrobeMsbSec = crate::RegValueT<TsuStrobeMsbSec_SPEC>;

impl TsuStrobeMsbSec {
    #[doc = "Not used."]
    #[inline(always)]
    pub fn strobe_msb_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TsuStrobeMsbSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TsuStrobeMsbSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuStrobeMsbSec {
    #[inline(always)]
    fn default() -> TsuStrobeMsbSec {
        <crate::RegValueT<TsuStrobeMsbSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuStrobeSec_SPEC;
impl crate::sealed::RegSpec for TsuStrobeSec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Sync Strobe Seconds Register (31 to 0 bits)"]
pub type TsuStrobeSec = crate::RegValueT<TsuStrobeSec_SPEC>;

impl TsuStrobeSec {
    #[doc = "Not used."]
    #[inline(always)]
    pub fn strobe_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuStrobeSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuStrobeSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuStrobeSec {
    #[inline(always)]
    fn default() -> TsuStrobeSec {
        <crate::RegValueT<TsuStrobeSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuStrobeNsec_SPEC;
impl crate::sealed::RegSpec for TsuStrobeNsec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Sync Strobe Nanoseconds Register"]
pub type TsuStrobeNsec = crate::RegValueT<TsuStrobeNsec_SPEC>;

impl TsuStrobeNsec {
    #[doc = "Not used."]
    #[inline(always)]
    pub fn strobe_nsec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuStrobeNsec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuStrobeNsec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuStrobeNsec {
    #[inline(always)]
    fn default() -> TsuStrobeNsec {
        <crate::RegValueT<TsuStrobeNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuTimerSec_SPEC;
impl crate::sealed::RegSpec for TsuTimerSec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Seconds Register (31 to 0 bits)"]
pub type TsuTimerSec = crate::RegValueT<TsuTimerSec_SPEC>;

impl TsuTimerSec {
    #[doc = "1588 Timer Seconds Register. TSU timer value (s). Least significant 32 bits of seconds timer count. This register is writeable. The 48-bit counter increments by one when the 1588 nanoseconds counter counts to one second. It may also be incremented or decremented when the timer adjust register is written (if decremented from zero the 48-bit combined count would roll back to 0xFFFFFFFFFFFF)."]
    #[inline(always)]
    pub fn timer_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuTimerSec_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuTimerSec_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuTimerSec {
    #[inline(always)]
    fn default() -> TsuTimerSec {
        <crate::RegValueT<TsuTimerSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuTimerNsec_SPEC;
impl crate::sealed::RegSpec for TsuTimerNsec_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Nanoseconds Register"]
pub type TsuTimerNsec = crate::RegValueT<TsuTimerNsec_SPEC>;

impl TsuTimerNsec {
    #[doc = "Timer count in nanoseconds. This register is writeable. It can also be adjusted by writes to the 1588 timer adjust register. It increments by the value of the 1588 timer increment register each clock cycle (if this register is close to zero and a write to the timer adjust register causes a decrement the seconds register will be decremented if necessary and the nanoseconds register will roll back to 9999999xx(decimal))."]
    #[inline(always)]
    pub fn timer_nsec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuTimerNsec_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuTimerNsec_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuTimerNsec {
    #[inline(always)]
    fn default() -> TsuTimerNsec {
        <crate::RegValueT<TsuTimerNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuTimerAdjust_SPEC;
impl crate::sealed::RegSpec for TsuTimerAdjust_SPEC {
    type DataType = u32;
}

#[doc = "This register is used to adjust the value of the timer in the TSU. It allows an integral number of nanoseconds to be added or subtracted from the timer in a one-off operation. This register returns all zeroes when read."]
pub type TsuTimerAdjust = crate::RegValueT<TsuTimerAdjust_SPEC>;

impl TsuTimerAdjust {
    #[doc = "Timer increment value. The number of nanoseconds to increment or decrement the 1588 timer nanoseconds register. If necessary the 1588 seconds register will be incremented or decremented."]
    #[inline(always)]
    pub fn increment_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuTimerAdjust_SPEC,
        crate::common::W,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuTimerAdjust_SPEC,
            crate::common::W,
        >::from_register(self, 0)
    }

    #[doc = "Write as one to subtract from the 1588 timer. Write as zero to add to it."]
    #[inline(always)]
    pub fn add_subtract(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TsuTimerAdjust_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<31,1,0,TsuTimerAdjust_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for TsuTimerAdjust {
    #[inline(always)]
    fn default() -> TsuTimerAdjust {
        <crate::RegValueT<TsuTimerAdjust_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuTimerIncr_SPEC;
impl crate::sealed::RegSpec for TsuTimerIncr_SPEC {
    type DataType = u32;
}

#[doc = "1588 Timer Increment Register"]
pub type TsuTimerIncr = crate::RegValueT<TsuTimerIncr_SPEC>;

impl TsuTimerIncr {
    #[doc = "A count of nanoseconds by which the 1588 timer nanoseconds register will be incremented each clock cycle. These are the most significant 8 bits of the 32 bit timer_increment counter. The TSU_TIMER_INCR_SUB_NSEC register holds the least significant 24 bits of the increment."]
    #[inline(always)]
    pub fn ns_increment(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, TsuTimerIncr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,TsuTimerIncr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Alternative nanoseconds count. Alternative count of nanoseconds by which the 1588 timer nanoseconds register will be incremented each clock cycle."]
    #[inline(always)]
    pub fn alt_ns_incr(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, TsuTimerIncr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,TsuTimerIncr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Number of incs before alt inc. The number of increments after which the alternative increment is used."]
    #[inline(always)]
    pub fn num_incs(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, TsuTimerIncr_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,TsuTimerIncr_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TsuTimerIncr {
    #[inline(always)]
    fn default() -> TsuTimerIncr {
        <crate::RegValueT<TsuTimerIncr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPtpTxSec_SPEC;
impl crate::sealed::RegSpec for TsuPtpTxSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Event Frame Transmitted Seconds Register (31 to 0 bits)"]
pub type TsuPtpTxSec = crate::RegValueT<TsuPtpTxSec_SPEC>;

impl TsuPtpTxSec {
    #[doc = "PTP Event Frame Transmitted Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP transmit primary event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP sync or delay_req frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_ptp_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuPtpTxSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuPtpTxSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPtpTxSec {
    #[inline(always)]
    fn default() -> TsuPtpTxSec {
        <crate::RegValueT<TsuPtpTxSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPtpTxNsec_SPEC;
impl crate::sealed::RegSpec for TsuPtpTxNsec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Event Frame Transmitted Nanoseconds Register"]
pub type TsuPtpTxNsec = crate::RegValueT<TsuPtpTxNsec_SPEC>;

impl TsuPtpTxNsec {
    #[doc = "PTP Event Frame Transmitted Nanoseconds. The register is updated with the value that the 1588 timer nanoseconds register held when the SFD of a PTP transmit primary event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP sync or delay_req frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_ptp_nsec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuPtpTxNsec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuPtpTxNsec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPtpTxNsec {
    #[inline(always)]
    fn default() -> TsuPtpTxNsec {
        <crate::RegValueT<TsuPtpTxNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPtpRxSec_SPEC;
impl crate::sealed::RegSpec for TsuPtpRxSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Event Frame Received Seconds Register (31 to 0 bits)"]
pub type TsuPtpRxSec = crate::RegValueT<TsuPtpRxSec_SPEC>;

impl TsuPtpRxSec {
    #[doc = "PTP Event Frame Received Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP receive primary event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP sync or delay_req frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_ptp_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuPtpRxSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuPtpRxSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPtpRxSec {
    #[inline(always)]
    fn default() -> TsuPtpRxSec {
        <crate::RegValueT<TsuPtpRxSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPtpRxNsec_SPEC;
impl crate::sealed::RegSpec for TsuPtpRxNsec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Event Frame Received Nanoseconds Register"]
pub type TsuPtpRxNsec = crate::RegValueT<TsuPtpRxNsec_SPEC>;

impl TsuPtpRxNsec {
    #[doc = "PTP Event Frame Received Nanoseconds. The register is updated with the value that the 1588 timer nanoseconds register held when the SFD of a PTP receive primary event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP sync or delay_req frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_ptp_nsec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuPtpRxNsec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuPtpRxNsec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPtpRxNsec {
    #[inline(always)]
    fn default() -> TsuPtpRxNsec {
        <crate::RegValueT<TsuPtpRxNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPeerTxSec_SPEC;
impl crate::sealed::RegSpec for TsuPeerTxSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Peer Event Frame Transmitted Seconds Register (31 to 0 bits)"]
pub type TsuPeerTxSec = crate::RegValueT<TsuPeerTxSec_SPEC>;

impl TsuPeerTxSec {
    #[doc = "PTP Peer Event Frame Received Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP transmit peer event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP pdelay_req or pdelay_resp frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_peer_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuPeerTxSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuPeerTxSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPeerTxSec {
    #[inline(always)]
    fn default() -> TsuPeerTxSec {
        <crate::RegValueT<TsuPeerTxSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPeerTxNsec_SPEC;
impl crate::sealed::RegSpec for TsuPeerTxNsec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Peer Event Frame Transmitted Nanoseconds Register"]
pub type TsuPeerTxNsec = crate::RegValueT<TsuPeerTxNsec_SPEC>;

impl TsuPeerTxNsec {
    #[doc = "PTP Peer Event Frame Transmitted Nanoseconds. The register is updated with the value that the 1588 timer nanoseconds register held when the SFD of a PTP transmit peer event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP pdelay_req or pdelay_resp frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_peer_nsec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuPeerTxNsec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuPeerTxNsec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPeerTxNsec {
    #[inline(always)]
    fn default() -> TsuPeerTxNsec {
        <crate::RegValueT<TsuPeerTxNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPeerRxSec_SPEC;
impl crate::sealed::RegSpec for TsuPeerRxSec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Peer Event Frame Received Seconds Register (31 to 0 bits)"]
pub type TsuPeerRxSec = crate::RegValueT<TsuPeerRxSec_SPEC>;

impl TsuPeerRxSec {
    #[doc = "PTP Peer Event Frame Received Seconds. The register is updated with the value that the 1588 timer seconds register held when the SFD of a PTP receive peer event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP pdelay_req or pdelay_resp frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_peer_sec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TsuPeerRxSec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TsuPeerRxSec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPeerRxSec {
    #[inline(always)]
    fn default() -> TsuPeerRxSec {
        <crate::RegValueT<TsuPeerRxSec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TsuPeerRxNsec_SPEC;
impl crate::sealed::RegSpec for TsuPeerRxNsec_SPEC {
    type DataType = u32;
}

#[doc = "PTP Peer Event Frame Received Nanoseconds Register"]
pub type TsuPeerRxNsec = crate::RegValueT<TsuPeerRxNsec_SPEC>;

impl TsuPeerRxNsec {
    #[doc = "PTP Peer Event Frame Received Nanoseconds. The register is updated with the value that the 1588 timer nanoseconds register held when the SFD of a PTP receive peer event crosses the MII interface. The actual update occurs when the GEM recognizes the frame as a PTP pdelay_req or pdelay_resp frame. An interrupt is issued when the register is updated."]
    #[inline(always)]
    pub fn timer_peer_nsec(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TsuPeerRxNsec_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TsuPeerRxNsec_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TsuPeerRxNsec {
    #[inline(always)]
    fn default() -> TsuPeerRxNsec {
        <crate::RegValueT<TsuPeerRxNsec_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsControl_SPEC;
impl crate::sealed::RegSpec for PcsControl_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsControl = crate::RegValueT<PcsControl_SPEC>;

impl PcsControl {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        PcsControl_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcsControl_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PcsControl {
    #[inline(always)]
    fn default() -> PcsControl {
        <crate::RegValueT<PcsControl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsStatus_SPEC;
impl crate::sealed::RegSpec for PcsStatus_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsStatus = crate::RegValueT<PcsStatus_SPEC>;

impl PcsStatus {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PcsStatus_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcsStatus_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PcsStatus {
    #[inline(always)]
    fn default() -> PcsStatus {
        <crate::RegValueT<PcsStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsAnAdv_SPEC;
impl crate::sealed::RegSpec for PcsAnAdv_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsAnAdv = crate::RegValueT<PcsAnAdv_SPEC>;

impl PcsAnAdv {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PcsAnAdv_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,PcsAnAdv_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PcsAnAdv {
    #[inline(always)]
    fn default() -> PcsAnAdv {
        <crate::RegValueT<PcsAnAdv_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsAnLpBase_SPEC;
impl crate::sealed::RegSpec for PcsAnLpBase_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsAnLpBase = crate::RegValueT<PcsAnLpBase_SPEC>;

impl PcsAnLpBase {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        PcsAnLpBase_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcsAnLpBase_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PcsAnLpBase {
    #[inline(always)]
    fn default() -> PcsAnLpBase {
        <crate::RegValueT<PcsAnLpBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsAnExp_SPEC;
impl crate::sealed::RegSpec for PcsAnExp_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsAnExp = crate::RegValueT<PcsAnExp_SPEC>;

impl PcsAnExp {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PcsAnExp_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffffff,1,0,u32,u32,PcsAnExp_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for PcsAnExp {
    #[inline(always)]
    fn default() -> PcsAnExp {
        <crate::RegValueT<PcsAnExp_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsAnNpTx_SPEC;
impl crate::sealed::RegSpec for PcsAnNpTx_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsAnNpTx = crate::RegValueT<PcsAnNpTx_SPEC>;

impl PcsAnNpTx {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PcsAnNpTx_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcsAnNpTx_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PcsAnNpTx {
    #[inline(always)]
    fn default() -> PcsAnNpTx {
        <crate::RegValueT<PcsAnNpTx_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsAnLpNp_SPEC;
impl crate::sealed::RegSpec for PcsAnLpNp_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsAnLpNp = crate::RegValueT<PcsAnLpNp_SPEC>;

impl PcsAnLpNp {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, PcsAnLpNp_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcsAnLpNp_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PcsAnLpNp {
    #[inline(always)]
    fn default() -> PcsAnLpNp {
        <crate::RegValueT<PcsAnLpNp_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PcsAnExtStatus_SPEC;
impl crate::sealed::RegSpec for PcsAnExtStatus_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. Access to the register returns AHB error."]
pub type PcsAnExtStatus = crate::RegValueT<PcsAnExtStatus_SPEC>;

impl PcsAnExtStatus {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        PcsAnExtStatus_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            PcsAnExtStatus_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for PcsAnExtStatus {
    #[inline(always)]
    fn default() -> PcsAnExtStatus {
        <crate::RegValueT<PcsAnExtStatus_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxPauseQuantum1_SPEC;
impl crate::sealed::RegSpec for TxPauseQuantum1_SPEC {
    type DataType = u32;
}

#[doc = "Transmit Pause Quantum Register 1"]
pub type TxPauseQuantum1 = crate::RegValueT<TxPauseQuantum1_SPEC>;

impl TxPauseQuantum1 {
    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 2."]
    #[inline(always)]
    pub fn quantum_p2(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 3."]
    #[inline(always)]
    pub fn quantum_p3(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxPauseQuantum1 {
    #[inline(always)]
    fn default() -> TxPauseQuantum1 {
        <crate::RegValueT<TxPauseQuantum1_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxPauseQuantum2_SPEC;
impl crate::sealed::RegSpec for TxPauseQuantum2_SPEC {
    type DataType = u32;
}

#[doc = "Transmit Pause Quantum Register 2"]
pub type TxPauseQuantum2 = crate::RegValueT<TxPauseQuantum2_SPEC>;

impl TxPauseQuantum2 {
    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 4."]
    #[inline(always)]
    pub fn quantum_p4(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 5."]
    #[inline(always)]
    pub fn quantum_p5(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxPauseQuantum2 {
    #[inline(always)]
    fn default() -> TxPauseQuantum2 {
        <crate::RegValueT<TxPauseQuantum2_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxPauseQuantum3_SPEC;
impl crate::sealed::RegSpec for TxPauseQuantum3_SPEC {
    type DataType = u32;
}

#[doc = "Transmit Pause Quantum Register 3"]
pub type TxPauseQuantum3 = crate::RegValueT<TxPauseQuantum3_SPEC>;

impl TxPauseQuantum3 {
    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 6."]
    #[inline(always)]
    pub fn quantum_p6(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Transmit pause quantum - written with the pause quantum value for pause frame transmission of priority 7."]
    #[inline(always)]
    pub fn quantum_p7(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        TxPauseQuantum3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            TxPauseQuantum3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxPauseQuantum3 {
    #[inline(always)]
    fn default() -> TxPauseQuantum3 {
        <crate::RegValueT<TxPauseQuantum3_SPEC> as RegisterValue<_>>::new(4294967295)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxLpi_SPEC;
impl crate::sealed::RegSpec for RxLpi_SPEC {
    type DataType = u32;
}

#[doc = "Received LPI transitions"]
pub type RxLpi = crate::RegValueT<RxLpi_SPEC>;

impl RxLpi {
    #[doc = "Count of RX LPI transitions. A count of the number of times there is a transition from receiving normal idle to receiving low power idle. Cleared on read."]
    #[inline(always)]
    pub fn count_lpi(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, RxLpi_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,RxLpi_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxLpi {
    #[inline(always)]
    fn default() -> RxLpi {
        <crate::RegValueT<RxLpi_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxLpiTime_SPEC;
impl crate::sealed::RegSpec for RxLpiTime_SPEC {
    type DataType = u32;
}

#[doc = "Received LPI time"]
pub type RxLpiTime = crate::RegValueT<RxLpiTime_SPEC>;

impl RxLpiTime {
    #[doc = "Time in LPI. This register increments once every 16 clk_sys cycles when the LPI indication bit 20 is set in the receive configuration register. Cleared on read."]
    #[inline(always)]
    pub fn lpi_time(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, RxLpiTime_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,RxLpiTime_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for RxLpiTime {
    #[inline(always)]
    fn default() -> RxLpiTime {
        <crate::RegValueT<RxLpiTime_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxLpi_SPEC;
impl crate::sealed::RegSpec for TxLpi_SPEC {
    type DataType = u32;
}

#[doc = "Transmit LPI transitions"]
pub type TxLpi = crate::RegValueT<TxLpi_SPEC>;

impl TxLpi {
    #[doc = "Count of LPI transmissions. A count of the number of times the enable LPI transmission bit 20 goes from low to high in the transmit control register."]
    #[inline(always)]
    pub fn count_lpi(
        self,
    ) -> crate::common::RegisterField<0, 0xffff, 1, 0, u16, u16, TxLpi_SPEC, crate::common::R> {
        crate::common::RegisterField::<0,0xffff,1,0,u16,u16,TxLpi_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TxLpi {
    #[inline(always)]
    fn default() -> TxLpi {
        <crate::RegValueT<TxLpi_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxLpiTime_SPEC;
impl crate::sealed::RegSpec for TxLpiTime_SPEC {
    type DataType = u32;
}

#[doc = "Transmit LPI time"]
pub type TxLpiTime = crate::RegValueT<TxLpiTime_SPEC>;

impl TxLpiTime {
    #[doc = "Time in LPI. This register increments once every 16 clk_sys cycles when the enable LPI transmission bit 20 is set in the transmit control register. Cleared on read."]
    #[inline(always)]
    pub fn lpi_time(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, TxLpiTime_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xffffff,1,0,u32,u32,TxLpiTime_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TxLpiTime {
    #[inline(always)]
    fn default() -> TxLpiTime {
        <crate::RegValueT<TxLpiTime_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug1_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug1_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 1"]
pub type DesigncfgDebug1 = crate::RegValueT<DesigncfgDebug1_SPEC>;

impl DesigncfgDebug1 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn no_pcs(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn exclude_qbv(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rsvd_2(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, DesigncfgDebug1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn int_loopback(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rsvd_5(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn ext_fifo_interface(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rsvd_8(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn user_io(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn user_out_width(
        self,
    ) -> crate::common::RegisterField<10, 0x1f, 1, 0, u8, u8, DesigncfgDebug1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<10,0x1f,1,0,u8,u8,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn user_in_width(
        self,
    ) -> crate::common::RegisterField<15, 0x1f, 1, 0, u8, u8, DesigncfgDebug1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<15,0x1f,1,0,u8,u8,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rsvd_20(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn no_stats(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn no_snapshot(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<22,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn irq_read_clear(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn exclude_cbs(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, DesigncfgDebug1_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_bus_width(
        self,
    ) -> crate::common::RegisterField<25, 0x7, 1, 0, u8, u8, DesigncfgDebug1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<25,0x7,1,0,u8,u8,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_cache_value(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, DesigncfgDebug1_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,DesigncfgDebug1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug1 {
    #[inline(always)]
    fn default() -> DesigncfgDebug1 {
        <crate::RegValueT<DesigncfgDebug1_SPEC> as RegisterValue<_>>::new(5276931)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug2_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug2_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 2"]
pub type DesigncfgDebug2 = crate::RegValueT<DesigncfgDebug2_SPEC>;

impl DesigncfgDebug2 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn jumbo_max_length(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3fff,
        1,
        0,
        u16,
        u16,
        DesigncfgDebug2_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0x3fff,
            1,
            0,
            u16,
            u16,
            DesigncfgDebug2_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn hprot_value(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, DesigncfgDebug2_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rx_pkt_buffer(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, DesigncfgDebug2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pkt_buffer(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, DesigncfgDebug2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21,1,0,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rx_pbuf_addr(
        self,
    ) -> crate::common::RegisterField<22, 0xf, 1, 0, u8, u8, DesigncfgDebug2_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<22,0xf,1,0,u8,u8,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_addr(
        self,
    ) -> crate::common::RegisterField<26, 0xf, 1, 0, u8, u8, DesigncfgDebug2_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<26,0xf,1,0,u8,u8,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, DesigncfgDebug2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<30,1,0,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn spram(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, DesigncfgDebug2_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,DesigncfgDebug2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug2 {
    #[inline(always)]
    fn default() -> DesigncfgDebug2 {
        <crate::RegValueT<DesigncfgDebug2_SPEC> as RegisterValue<_>>::new(2788230656)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug3_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug3_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 3"]
pub type DesigncfgDebug3 = crate::RegValueT<DesigncfgDebug3_SPEC>;

impl DesigncfgDebug3 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn num_spec_add_filters(
        self,
    ) -> crate::common::RegisterField<24, 0x3f, 1, 0, u8, u8, DesigncfgDebug3_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0x3f,1,0,u8,u8,DesigncfgDebug3_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug3 {
    #[inline(always)]
    fn default() -> DesigncfgDebug3 {
        <crate::RegValueT<DesigncfgDebug3_SPEC> as RegisterValue<_>>::new(67108864)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug4_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug4_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 4"]
pub type DesigncfgDebug4 = crate::RegValueT<DesigncfgDebug4_SPEC>;

impl DesigncfgDebug4 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rsvd_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DesigncfgDebug4_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DesigncfgDebug4_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DesigncfgDebug4 {
    #[inline(always)]
    fn default() -> DesigncfgDebug4 {
        <crate::RegValueT<DesigncfgDebug4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug5_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug5_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 5"]
pub type DesigncfgDebug5 = crate::RegValueT<DesigncfgDebug5_SPEC>;

impl DesigncfgDebug5 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rx_fifo_cnt_width(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_fifo_cnt_width(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tsu(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, DesigncfgDebug5_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn phy_ident(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, DesigncfgDebug5_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_bus_width_def(
        self,
    ) -> crate::common::RegisterField<10, 0x3, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<10,0x3,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn mdc_clock_div(
        self,
    ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<12,0x7,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn endian_swap_def(
        self,
    ) -> crate::common::RegisterField<15, 0x3, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<15,0x3,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rx_pbuf_size_def(
        self,
    ) -> crate::common::RegisterField<17, 0x3, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<17,0x3,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_size_def(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, DesigncfgDebug5_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<19,1,0,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rx_buffer_length_def(
        self,
    ) -> crate::common::RegisterField<20, 0xff, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<20,0xff,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tsu_clk(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, DesigncfgDebug5_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<28,1,0,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_prot_value(
        self,
    ) -> crate::common::RegisterField<29, 0x7, 1, 0, u8, u8, DesigncfgDebug5_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<29,0x7,1,0,u8,u8,DesigncfgDebug5_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug5 {
    #[inline(always)]
    fn default() -> DesigncfgDebug5 {
        <crate::RegValueT<DesigncfgDebug5_SPEC> as RegisterValue<_>>::new(1368274756)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug6_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug6_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 6"]
pub type DesigncfgDebug6 = crate::RegValueT<DesigncfgDebug6_SPEC>;

impl DesigncfgDebug6 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue1(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue2(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue3(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue4(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue5(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue6(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue8(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<8,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue9(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<9,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue10(
        self,
    ) -> crate::common::RegisterFieldBool<10, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<10,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue11(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue12(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<12,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue13(
        self,
    ) -> crate::common::RegisterFieldBool<13, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<13,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue14(
        self,
    ) -> crate::common::RegisterFieldBool<14, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<14,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_priority_queue15(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_queue_segment_size(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, DesigncfgDebug6_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn ext_tsu_timer(
        self,
    ) -> crate::common::RegisterFieldBool<20, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<20,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_add_fifo_if(
        self,
    ) -> crate::common::RegisterFieldBool<21, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<21,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn host_if_soft_select(
        self,
    ) -> crate::common::RegisterFieldBool<22, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<22,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn dma_addr_width_is_64b(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn pfc_multi_quantum(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<24,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn pbuf_cutthru(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<25,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn pbuf_rsc(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<26,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn pbuf_lso(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, DesigncfgDebug6_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27,1,0,DesigncfgDebug6_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug6 {
    #[inline(always)]
    fn default() -> DesigncfgDebug6 {
        <crate::RegValueT<DesigncfgDebug6_SPEC> as RegisterValue<_>>::new(50462726)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug7_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug7_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 7"]
pub type DesigncfgDebug7 = crate::RegValueT<DesigncfgDebug7_SPEC>;

impl DesigncfgDebug7 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q0(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q1(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q2(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q3(
        self,
    ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<12,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q4(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q5(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q6(
        self,
    ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn x_pbuf_num_segments_q7(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, DesigncfgDebug7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,DesigncfgDebug7_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug7 {
    #[inline(always)]
    fn default() -> DesigncfgDebug7 {
        <crate::RegValueT<DesigncfgDebug7_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug8_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug8_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 8"]
pub type DesigncfgDebug8 = crate::RegValueT<DesigncfgDebug8_SPEC>;

impl DesigncfgDebug8 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn num_scr2_compare_regs(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DesigncfgDebug8_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,DesigncfgDebug8_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn num_scr2_ethtype_regs(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, DesigncfgDebug8_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,DesigncfgDebug8_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn num_type2_screeners(
        self,
    ) -> crate::common::RegisterField<16, 0xff, 1, 0, u8, u8, DesigncfgDebug8_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xff,1,0,u8,u8,DesigncfgDebug8_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn num_type1_screeners(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, DesigncfgDebug8_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,DesigncfgDebug8_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug8 {
    #[inline(always)]
    fn default() -> DesigncfgDebug8 {
        <crate::RegValueT<DesigncfgDebug8_SPEC> as RegisterValue<_>>::new(269486112)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug9_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug9_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 9"]
pub type DesigncfgDebug9 = crate::RegValueT<DesigncfgDebug9_SPEC>;

impl DesigncfgDebug9 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q8(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q9(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q10(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q11(
        self,
    ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<12,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q12(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q13(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q14(
        self,
    ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_num_segments_q15(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, DesigncfgDebug9_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,DesigncfgDebug9_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug9 {
    #[inline(always)]
    fn default() -> DesigncfgDebug9 {
        <crate::RegValueT<DesigncfgDebug9_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DesigncfgDebug10_SPEC;
impl crate::sealed::RegSpec for DesigncfgDebug10_SPEC {
    type DataType = u32;
}

#[doc = "Design Configuration Register 10"]
pub type DesigncfgDebug10 = crate::RegValueT<DesigncfgDebug10_SPEC>;

impl DesigncfgDebug10 {
    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_rx_descr_wr_buff_bits(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_tx_descr_wr_buff_bits(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_rx_descr_rd_buff_bits(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_tx_descr_rd_buff_bits(
        self,
    ) -> crate::common::RegisterField<12, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<12,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn axi_access_pipeline_bits(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn rx_pbuf_data(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn tx_pbuf_data(
        self,
    ) -> crate::common::RegisterField<24, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read the default value"]
    #[inline(always)]
    pub fn emac_bus_width(
        self,
    ) -> crate::common::RegisterField<28, 0xf, 1, 0, u8, u8, DesigncfgDebug10_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<28,0xf,1,0,u8,u8,DesigncfgDebug10_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for DesigncfgDebug10 {
    #[inline(always)]
    fn default() -> DesigncfgDebug10 {
        <crate::RegValueT<DesigncfgDebug10_SPEC> as RegisterValue<_>>::new(71373073)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd5Bottom_SPEC;
impl crate::sealed::RegSpec for SpecAdd5Bottom_SPEC {
    type DataType = u32;
}

#[doc = "Specific address registers 5 ~ 36 doesn\'t present. Access to the register returns AHB error."]
pub type SpecAdd5Bottom = crate::RegValueT<SpecAdd5Bottom_SPEC>;

impl SpecAdd5Bottom {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn rsvd_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd5Bottom_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd5Bottom_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd5Bottom {
    #[inline(always)]
    fn default() -> SpecAdd5Bottom {
        <crate::RegValueT<SpecAdd5Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd5Top_SPEC;
impl crate::sealed::RegSpec for SpecAdd5Top_SPEC {
    type DataType = u32;
}

#[doc = "Specific address registers 5 ~ 36 doesn\'t present. Access to the register returns AHB error."]
pub type SpecAdd5Top = crate::RegValueT<SpecAdd5Top_SPEC>;

impl SpecAdd5Top {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn rsvd_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd5Top_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd5Top_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd5Top {
    #[inline(always)]
    fn default() -> SpecAdd5Top {
        <crate::RegValueT<SpecAdd5Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd36Bottom_SPEC;
impl crate::sealed::RegSpec for SpecAdd36Bottom_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type SpecAdd36Bottom = crate::RegValueT<SpecAdd36Bottom_SPEC>;

impl SpecAdd36Bottom {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn rsvd_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd36Bottom_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd36Bottom_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd36Bottom {
    #[inline(always)]
    fn default() -> SpecAdd36Bottom {
        <crate::RegValueT<SpecAdd36Bottom_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SpecAdd36Top_SPEC;
impl crate::sealed::RegSpec for SpecAdd36Top_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type SpecAdd36Top = crate::RegValueT<SpecAdd36Top_SPEC>;

impl SpecAdd36Top {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn rsvd_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        SpecAdd36Top_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            SpecAdd36Top_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for SpecAdd36Top {
    #[inline(always)]
    fn default() -> SpecAdd36Top {
        <crate::RegValueT<SpecAdd36Top_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ1Status_SPEC;
impl crate::sealed::RegSpec for IntQ1Status_SPEC {
    type DataType = u32;
}

#[doc = "Priority queue Interrupt Status Register"]
pub type IntQ1Status = crate::RegValueT<IntQ1Status_SPEC>;

impl IntQ1Status {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_complete(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntQ1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rx_used_bit_read(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntQ1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn retry_limit_exceeded_or_late_collision(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntQ1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Transmit frame corruption due to AMBA (AXI/AHB) error set if an error occurs whilst midway through reading transmit frame from the external memory, including HRESP (read/write response on AHB interface for DMA access), RRESP or BRESP (read/write response on AXI interface for DMA access) errors and buffers exhausted mid frame."]
    #[inline(always)]
    pub fn amba_error(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntQ1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_complete(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntQ1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn resp_not_ok(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ1Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ1Status {
    #[inline(always)]
    fn default() -> IntQ1Status {
        <crate::RegValueT<IntQ1Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ2Status_SPEC;
impl crate::sealed::RegSpec for IntQ2Status_SPEC {
    type DataType = u32;
}

#[doc = "Priority queue Interrupt Status Register"]
pub type IntQ2Status = crate::RegValueT<IntQ2Status_SPEC>;

impl IntQ2Status {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn receive_complete(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1,1,0,IntQ2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rx_used_bit_read(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2,1,0,IntQ2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn retry_limit_exceeded_or_late_collision(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5,1,0,IntQ2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Transmit frame corruption due to AMBA (AXI/AHB) error set if an error occurs whilst midway through reading transmit frame from the external memory, including HRESP (read/write response on AHB interface for DMA access), RRESP or BRESP (read/write response on AXI interface for DMA access) errors and buffers exhausted mid frame."]
    #[inline(always)]
    pub fn amba_error(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6,1,0,IntQ2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn transmit_complete(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,IntQ2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn resp_not_ok(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ2Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ2Status {
    #[inline(always)]
    fn default() -> IntQ2Status {
        <crate::RegValueT<IntQ2Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ3Status_SPEC;
impl crate::sealed::RegSpec for IntQ3Status_SPEC {
    type DataType = u32;
}

#[doc = "int_q3_status to int_q15_status doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ3Status = crate::RegValueT<IntQ3Status_SPEC>;

impl IntQ3Status {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ3Status_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ3Status_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ3Status {
    #[inline(always)]
    fn default() -> IntQ3Status {
        <crate::RegValueT<IntQ3Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ15Status_SPEC;
impl crate::sealed::RegSpec for IntQ15Status_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ15Status = crate::RegValueT<IntQ15Status_SPEC>;

impl IntQ15Status {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ15Status_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ15Status_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ15Status {
    #[inline(always)]
    fn default() -> IntQ15Status {
        <crate::RegValueT<IntQ15Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TransmitQ1Ptr_SPEC;
impl crate::sealed::RegSpec for TransmitQ1Ptr_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
pub type TransmitQ1Ptr = crate::RegValueT<TransmitQ1Ptr_SPEC>;

impl TransmitQ1Ptr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn dma_tx_dis_q(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TransmitQ1Ptr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,TransmitQ1Ptr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four clk_sys cycles from the writing of the transmit start bit before the transmitter is active.\nWriting to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AHB/AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit or 128bit, the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AHB/AXI access. For 32bit datapaths, the descriptors should be aligned at 32-bit boundaries and the descriptors are read from memory using two individual 32-bit non sequential accesses."]
    #[inline(always)]
    pub fn dma_tx_q_ptr(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TransmitQ1Ptr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TransmitQ1Ptr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TransmitQ1Ptr {
    #[inline(always)]
    fn default() -> TransmitQ1Ptr {
        <crate::RegValueT<TransmitQ1Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TransmitQ2Ptr_SPEC;
impl crate::sealed::RegSpec for TransmitQ2Ptr_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
pub type TransmitQ2Ptr = crate::RegValueT<TransmitQ2Ptr_SPEC>;

impl TransmitQ2Ptr {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn dma_tx_dis_q(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, TransmitQ2Ptr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,TransmitQ2Ptr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four clk_sys cycles from the writing of the transmit start bit before the transmitter is active.\nWriting to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AHB/AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit or 128bit, the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AHB/AXI access. For 32bit datapaths, the descriptors should be aligned at 32-bit boundaries and the descriptors are read from memory using two individual 32-bit non sequential accesses"]
    #[inline(always)]
    pub fn dma_tx_q_ptr(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        TransmitQ2Ptr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            TransmitQ2Ptr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TransmitQ2Ptr {
    #[inline(always)]
    fn default() -> TransmitQ2Ptr {
        <crate::RegValueT<TransmitQ2Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TransmitQ3Ptr_SPEC;
impl crate::sealed::RegSpec for TransmitQ3Ptr_SPEC {
    type DataType = u32;
}

#[doc = "transmit_q3_ptr to transmit_q15_ptr doesn\'t present.  Access to the register returns AHB error."]
pub type TransmitQ3Ptr = crate::RegValueT<TransmitQ3Ptr_SPEC>;

impl TransmitQ3Ptr {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TransmitQ3Ptr_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TransmitQ3Ptr_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TransmitQ3Ptr {
    #[inline(always)]
    fn default() -> TransmitQ3Ptr {
        <crate::RegValueT<TransmitQ3Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TransmitQ15Ptr_SPEC;
impl crate::sealed::RegSpec for TransmitQ15Ptr_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type TransmitQ15Ptr = crate::RegValueT<TransmitQ15Ptr_SPEC>;

impl TransmitQ15Ptr {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TransmitQ15Ptr_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TransmitQ15Ptr_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TransmitQ15Ptr {
    #[inline(always)]
    fn default() -> TransmitQ15Ptr {
        <crate::RegValueT<TransmitQ15Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQ1Ptr_SPEC;
impl crate::sealed::RegSpec for ReceiveQ1Ptr_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
pub type ReceiveQ1Ptr = crate::RegValueT<ReceiveQ1Ptr_SPEC>;

impl ReceiveQ1Ptr {
    #[doc = "Disable queue if set to 1. This can be used to reduce the number of active queues and should only be changed while receive is not enabled."]
    #[inline(always)]
    pub fn dma_rx_dis_q(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ReceiveQ1Ptr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ReceiveQ1Ptr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Receive buffer queue base address - written with the address of the start of the receive queue."]
    #[inline(always)]
    pub fn dma_rx_q_ptr(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQ1Ptr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQ1Ptr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQ1Ptr {
    #[inline(always)]
    fn default() -> ReceiveQ1Ptr {
        <crate::RegValueT<ReceiveQ1Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQ2Ptr_SPEC;
impl crate::sealed::RegSpec for ReceiveQ2Ptr_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the start address of the transmit buffer queue (transmit buffers descriptor list). The transmit buffer queue base address register must be initialized before transmit is started through bit 9 of the network control register. Once transmission has started, any write to the transmit buffer queue base address register is illegal and therefore ignored. Note that due to clock boundary synchronization, it takes a maximum of four pclk cycles from the writing of the transmit start bit before the transmitter is active. Writing to the transmit buffer queue base address register during this time may produce unpredictable results. Reading this register returns the location of the descriptor currently being accessed. Because the DMA can store data for multiple frames at once, this may not necessarily be pointing to the current frame being transmitted. In terms of AMBA AXI operation, the transmit descriptors are written to memory using a single 32bit AHB access. When the datapath is configured as 64bit , the transmit descriptors should be aligned at 64-bit boundaries and each pair of 32-bit descriptors is read from memory using a single AXI access."]
pub type ReceiveQ2Ptr = crate::RegValueT<ReceiveQ2Ptr_SPEC>;

impl ReceiveQ2Ptr {
    #[doc = "Disable queue if set to 1. This can be used to reduce the number of active queues and should only be changed while receive is not enabled."]
    #[inline(always)]
    pub fn dma_rx_dis_q(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ReceiveQ2Ptr_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,ReceiveQ2Ptr_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Receive buffer queue base address - written with the address of the start of the receive queue."]
    #[inline(always)]
    pub fn dma_rx_q_ptr(
        self,
    ) -> crate::common::RegisterField<
        2,
        0x3fffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQ2Ptr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            2,
            0x3fffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQ2Ptr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQ2Ptr {
    #[inline(always)]
    fn default() -> ReceiveQ2Ptr {
        <crate::RegValueT<ReceiveQ2Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQ3Ptr_SPEC;
impl crate::sealed::RegSpec for ReceiveQ3Ptr_SPEC {
    type DataType = u32;
}

#[doc = "Not presents.  Start address register doesn\'t present for queue3 ~ queue7."]
pub type ReceiveQ3Ptr = crate::RegValueT<ReceiveQ3Ptr_SPEC>;

impl ReceiveQ3Ptr {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQ3Ptr_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQ3Ptr_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQ3Ptr {
    #[inline(always)]
    fn default() -> ReceiveQ3Ptr {
        <crate::RegValueT<ReceiveQ3Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQ7Ptr_SPEC;
impl crate::sealed::RegSpec for ReceiveQ7Ptr_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type ReceiveQ7Ptr = crate::RegValueT<ReceiveQ7Ptr_SPEC>;

impl ReceiveQ7Ptr {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQ7Ptr_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQ7Ptr_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQ7Ptr {
    #[inline(always)]
    fn default() -> ReceiveQ7Ptr {
        <crate::RegValueT<ReceiveQ7Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaRxbufSizeQ1_SPEC;
impl crate::sealed::RegSpec for DmaRxbufSizeQ1_SPEC {
    type DataType = u32;
}

#[doc = "Receive Buffer queue 1 Size"]
pub type DmaRxbufSizeQ1 = crate::RegValueT<DmaRxbufSizeQ1_SPEC>;

impl DmaRxbufSizeQ1 {
    #[doc = "DMA receive buffer size in system memory. The value defined by these bits determines the size of buffer to use in main system memory when writing received data. The value is defined in multiples of 64 bytes.\n 0x01 corresponds to buffers of 64 bytes.\n 0x02 corresponds to 128 bytes etc. \nFor example:\n 0x02: 128 byte\n 0x18: 1536 byte (1*max length frame/buffer)\n 0xA0: 10240 byte (1*10K jumbo frame/buffer) \nNote that this value should never be written as zero."]
    #[inline(always)]
    pub fn dma_rx_q_buf_size(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DmaRxbufSizeQ1_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,DmaRxbufSizeQ1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DmaRxbufSizeQ1 {
    #[inline(always)]
    fn default() -> DmaRxbufSizeQ1 {
        <crate::RegValueT<DmaRxbufSizeQ1_SPEC> as RegisterValue<_>>::new(24)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaRxbufSizeQ2_SPEC;
impl crate::sealed::RegSpec for DmaRxbufSizeQ2_SPEC {
    type DataType = u32;
}

#[doc = "Receive Buffer queue 2 Size"]
pub type DmaRxbufSizeQ2 = crate::RegValueT<DmaRxbufSizeQ2_SPEC>;

impl DmaRxbufSizeQ2 {
    #[doc = "DMA receive buffer size in system memory. The value defined by these bits determines the size of buffer to use in main system memory when writing received data. The value is defined in multiples of 64 bytes.\n 0x01 corresponds to buffers of 64 bytes.\n 0x02 corresponds to 128 bytes etc. \nFor example:\n 0x02: 128 byte\n 0x18: 1536 byte (1*max length frame/buffer)\n 0xA0: 10240 byte (1*10K jumbo frame/buffer) \nNote that this value should never be written as zero."]
    #[inline(always)]
    pub fn dma_rx_q_buf_size(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, DmaRxbufSizeQ2_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xff,1,0,u8,u8,DmaRxbufSizeQ2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for DmaRxbufSizeQ2 {
    #[inline(always)]
    fn default() -> DmaRxbufSizeQ2 {
        <crate::RegValueT<DmaRxbufSizeQ2_SPEC> as RegisterValue<_>>::new(24)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaRxbufSizeQ3_SPEC;
impl crate::sealed::RegSpec for DmaRxbufSizeQ3_SPEC {
    type DataType = u32;
}

#[doc = "dma_rxbuf_size_q3 to dma_rxbuf_size_q7 doesn\'t present."]
pub type DmaRxbufSizeQ3 = crate::RegValueT<DmaRxbufSizeQ3_SPEC>;

impl DmaRxbufSizeQ3 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DmaRxbufSizeQ3_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DmaRxbufSizeQ3_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DmaRxbufSizeQ3 {
    #[inline(always)]
    fn default() -> DmaRxbufSizeQ3 {
        <crate::RegValueT<DmaRxbufSizeQ3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaRxbufSizeQ7_SPEC;
impl crate::sealed::RegSpec for DmaRxbufSizeQ7_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type DmaRxbufSizeQ7 = crate::RegValueT<DmaRxbufSizeQ7_SPEC>;

impl DmaRxbufSizeQ7 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DmaRxbufSizeQ7_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DmaRxbufSizeQ7_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DmaRxbufSizeQ7 {
    #[inline(always)]
    fn default() -> DmaRxbufSizeQ7 {
        <crate::RegValueT<DmaRxbufSizeQ7_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CbsControl_SPEC;
impl crate::sealed::RegSpec for CbsControl_SPEC {
    type DataType = u32;
}

#[doc = "The IdleSlope value is defined as the rate of change of credit when a packet is waiting to be sent. This must not exceed the portTransmitRate which is dependent on the speed of operation, eg, portTranmsitRate. 1Gb/s = 32\'h07735940 (125 Mbytes/s), 100Mb/sec = 32\'h017D7840 (25 Mnibbles/s), 10Mb/sec = 32\'h002625A0 (2.5 Mnibbles/s). If 50 percent of bandwidth was to be allocated to a particular queue in 1Gb/sec mode then the IdleSlope value for that queue would be calculated as 32\'h07735940/2. Note that Credit-Based Shaping should be disabled prior to updating the IdleSlope values. As another example, for a 1722 audio packet with a payload of 6 samples per channel, the packet size would be 7 (preamble) + 1 (SFD) + 50 (packet header) + 6x4x2(payload) + 4 (CRC) = 110 bytes. For a rate of 8000 packets per second, the desired rate would 110 x 8000 bytes per second, so the programmed idleSlope value would be 880000 for a 1Gb/s connection, or 1760000 for a 100Mb/s or 10Mbs connection. See Figure 6.3 in the IEEE 1722 standard. In practice, the actual transmission rate will be vary slightly from that calculated. In this case, the idleSlope value should be recalibrated based on the variance between the measured and expected rate, and in this case very accurate transmission rates can be achieved."]
pub type CbsControl = crate::RegValueT<CbsControl_SPEC>;

impl CbsControl {
    #[doc = "Enable Credit-Based Shaping on the highest priority queue (queue A). Write 1 to enable"]
    #[inline(always)]
    pub fn cbs_enable_queue_a(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, CbsControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0,1,0,CbsControl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable Credit-Based shaping on the 2nd highest priority queue (queue B). Write 1 to enable"]
    #[inline(always)]
    pub fn cbs_enable_queue_b(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, CbsControl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1,1,0,CbsControl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for CbsControl {
    #[inline(always)]
    fn default() -> CbsControl {
        <crate::RegValueT<CbsControl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CbsIdleslopeQA_SPEC;
impl crate::sealed::RegSpec for CbsIdleslopeQA_SPEC {
    type DataType = u32;
}

#[doc = "queue A is the highest priority queue. This would be queue 8 in an 8 queue configuration."]
pub type CbsIdleslopeQA = crate::RegValueT<CbsIdleslopeQA_SPEC>;

impl CbsIdleslopeQA {
    #[doc = "IdleSlope value for queue A in bytes/sec for gigabit operation and nibbles/sec for 10/100 operation"]
    #[inline(always)]
    pub fn idleslope_a(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        CbsIdleslopeQA_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CbsIdleslopeQA_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CbsIdleslopeQA {
    #[inline(always)]
    fn default() -> CbsIdleslopeQA {
        <crate::RegValueT<CbsIdleslopeQA_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CbsIdleslopeQB_SPEC;
impl crate::sealed::RegSpec for CbsIdleslopeQB_SPEC {
    type DataType = u32;
}

#[doc = "queue B is the 2nd highest priority queue. This would be queue 7 in an 8 queue configuration."]
pub type CbsIdleslopeQB = crate::RegValueT<CbsIdleslopeQB_SPEC>;

impl CbsIdleslopeQB {
    #[doc = "IdleSlope value for queue B in bytes/sec for gigabit operation and nibbles/sec for 10/100 operation"]
    #[inline(always)]
    pub fn idleslope_b(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        CbsIdleslopeQB_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CbsIdleslopeQB_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CbsIdleslopeQB {
    #[inline(always)]
    fn default() -> CbsIdleslopeQB {
        <crate::RegValueT<CbsIdleslopeQB_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UpperTxQBaseAddr_SPEC;
impl crate::sealed::RegSpec for UpperTxQBaseAddr_SPEC {
    type DataType = u32;
}

#[doc = "Upper 32 bits of transmit buffer descriptor queue base address."]
pub type UpperTxQBaseAddr = crate::RegValueT<UpperTxQBaseAddr_SPEC>;

impl UpperTxQBaseAddr {
    #[doc = "Upper 32 bits of transmit buffer descriptor queue base address. Used when 64 bit addressing is enabled."]
    #[inline(always)]
    pub fn upper_tx_q_base_addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        UpperTxQBaseAddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            UpperTxQBaseAddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for UpperTxQBaseAddr {
    #[inline(always)]
    fn default() -> UpperTxQBaseAddr {
        <crate::RegValueT<UpperTxQBaseAddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxBdControl_SPEC;
impl crate::sealed::RegSpec for TxBdControl_SPEC {
    type DataType = u32;
}

#[doc = "TX BD control register"]
pub type TxBdControl = crate::RegValueT<TxBdControl_SPEC>;

impl TxBdControl {
    #[doc = "TX Descriptor Timestamp Insertion mode, 00: TS insertion disable, 01: TS inserted for PTP Event Frames only, 10: TS inserted for All PTP Frames only, 11: TS insertion for All Frames"]
    #[inline(always)]
    pub fn tx_bd_ts_mode(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, TxBdControl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,TxBdControl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for TxBdControl {
    #[inline(always)]
    fn default() -> TxBdControl {
        <crate::RegValueT<TxBdControl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RxBdControl_SPEC;
impl crate::sealed::RegSpec for RxBdControl_SPEC {
    type DataType = u32;
}

#[doc = "RX BD control register"]
pub type RxBdControl = crate::RegValueT<RxBdControl_SPEC>;

impl RxBdControl {
    #[doc = "RX Descriptor Timestamp Insertion mode, 00: TS insertion disable, 01: TS inserted for PTP Event Frames only, 10: TS inserted for All PTP Frames only, 11: TS insertion for All Frames"]
    #[inline(always)]
    pub fn rx_bd_ts_mode(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, RxBdControl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,RxBdControl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for RxBdControl {
    #[inline(always)]
    fn default() -> RxBdControl {
        <crate::RegValueT<RxBdControl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UpperRxQBaseAddr_SPEC;
impl crate::sealed::RegSpec for UpperRxQBaseAddr_SPEC {
    type DataType = u32;
}

#[doc = "Upper 32 bits of receive buffer descriptor queue base address."]
pub type UpperRxQBaseAddr = crate::RegValueT<UpperRxQBaseAddr_SPEC>;

impl UpperRxQBaseAddr {
    #[doc = "Upper 32 bits of receive buffer descriptor queue base address. Used when 64 bit addressing is enabled."]
    #[inline(always)]
    pub fn upper_rx_q_base_addr(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        UpperRxQBaseAddr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            UpperRxQBaseAddr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for UpperRxQBaseAddr {
    #[inline(always)]
    fn default() -> UpperRxQBaseAddr {
        <crate::RegValueT<UpperRxQBaseAddr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HiddenReg0_SPEC;
impl crate::sealed::RegSpec for HiddenReg0_SPEC {
    type DataType = u32;
}

#[doc = "Hidden register"]
pub type HiddenReg0 = crate::RegValueT<HiddenReg0_SPEC>;

impl HiddenReg0 {
    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden0_field(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        HiddenReg0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            HiddenReg0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for HiddenReg0 {
    #[inline(always)]
    fn default() -> HiddenReg0 {
        <crate::RegValueT<HiddenReg0_SPEC> as RegisterValue<_>>::new(2500000)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HiddenReg1_SPEC;
impl crate::sealed::RegSpec for HiddenReg1_SPEC {
    type DataType = u32;
}

#[doc = "Hidden register"]
pub type HiddenReg1 = crate::RegValueT<HiddenReg1_SPEC>;

impl HiddenReg1 {
    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden1_field(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        HiddenReg1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            HiddenReg1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for HiddenReg1 {
    #[inline(always)]
    fn default() -> HiddenReg1 {
        <crate::RegValueT<HiddenReg1_SPEC> as RegisterValue<_>>::new(25000000)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HiddenReg2_SPEC;
impl crate::sealed::RegSpec for HiddenReg2_SPEC {
    type DataType = u32;
}

#[doc = "Hidden register"]
pub type HiddenReg2 = crate::RegValueT<HiddenReg2_SPEC>;

impl HiddenReg2 {
    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden2_field(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        HiddenReg2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            HiddenReg2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for HiddenReg2 {
    #[inline(always)]
    fn default() -> HiddenReg2 {
        <crate::RegValueT<HiddenReg2_SPEC> as RegisterValue<_>>::new(125000000)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HiddenReg3_SPEC;
impl crate::sealed::RegSpec for HiddenReg3_SPEC {
    type DataType = u32;
}

#[doc = "Hidden register"]
pub type HiddenReg3 = crate::RegValueT<HiddenReg3_SPEC>;

impl HiddenReg3 {
    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden3_field(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, HiddenReg3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,HiddenReg3_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for HiddenReg3 {
    #[inline(always)]
    fn default() -> HiddenReg3 {
        <crate::RegValueT<HiddenReg3_SPEC> as RegisterValue<_>>::new(7)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HiddenReg4_SPEC;
impl crate::sealed::RegSpec for HiddenReg4_SPEC {
    type DataType = u32;
}

#[doc = "Hidden register"]
pub type HiddenReg4 = crate::RegValueT<HiddenReg4_SPEC>;

impl HiddenReg4 {
    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden4_field_l(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, HiddenReg4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,HiddenReg4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden4_field_h(
        self,
    ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, HiddenReg4_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x1ff,1,0,u16,u16,HiddenReg4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for HiddenReg4 {
    #[inline(always)]
    fn default() -> HiddenReg4 {
        <crate::RegValueT<HiddenReg4_SPEC> as RegisterValue<_>>::new(393224)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HiddenReg5_SPEC;
impl crate::sealed::RegSpec for HiddenReg5_SPEC {
    type DataType = u32;
}

#[doc = "Hidden register"]
pub type HiddenReg5 = crate::RegValueT<HiddenReg5_SPEC>;

impl HiddenReg5 {
    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden5_field_l(
        self,
    ) -> crate::common::RegisterField<0, 0x1ff, 1, 0, u16, u16, HiddenReg5_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1ff,1,0,u16,u16,HiddenReg5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Writing is prohibited."]
    #[inline(always)]
    pub fn hidden5_field_h(
        self,
    ) -> crate::common::RegisterField<16, 0x1ff, 1, 0, u16, u16, HiddenReg5_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<16,0x1ff,1,0,u16,u16,HiddenReg5_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for HiddenReg5 {
    #[inline(always)]
    fn default() -> HiddenReg5 {
        <crate::RegValueT<HiddenReg5_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register0_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register0_SPEC {
    type DataType = u32;
}

#[doc = "Screening type 1 registers are used to allocate up to 16 priority queues to received frames based on certain IP or UDP fields of incoming frames. Firstly, when DS/TC match enable is set (bit 28), the DS (Differentiated Services) field of the received IPv4 header or TCfield (traffic class) of IPv6 headers are matched against bits 11 to 4. Secondly, when UDP port match enable is set (bit 29), the UDP Destination Port of the received UDP frame is matched against bits 27 to 12. Both UDP and DS/TC matching can be enabled simultaneously or individually. If a match is successful, then the queue value programmed in bits 2 to 0 is allocated to the frame. The required number of Type 1 screening registers is configured in the gem defines file. Up to 16 type 1 screening registers have been allocated APB address space between 0x500 and 0x53C."]
pub type ScreeningType1Register0 = crate::RegValueT<ScreeningType1Register0_SPEC>;

impl ScreeningType1Register0 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register0 {
    #[inline(always)]
    fn default() -> ScreeningType1Register0 {
        <crate::RegValueT<ScreeningType1Register0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register1_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register1_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 1, same as screening_type_1_register_0"]
pub type ScreeningType1Register1 = crate::RegValueT<ScreeningType1Register1_SPEC>;

impl ScreeningType1Register1 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register1_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register1 {
    #[inline(always)]
    fn default() -> ScreeningType1Register1 {
        <crate::RegValueT<ScreeningType1Register1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register2_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register2_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 2, same as screening_type_1_register_0"]
pub type ScreeningType1Register2 = crate::RegValueT<ScreeningType1Register2_SPEC>;

impl ScreeningType1Register2 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register2_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register2 {
    #[inline(always)]
    fn default() -> ScreeningType1Register2 {
        <crate::RegValueT<ScreeningType1Register2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register3_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register3_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 3, same as screening_type_1_register_0"]
pub type ScreeningType1Register3 = crate::RegValueT<ScreeningType1Register3_SPEC>;

impl ScreeningType1Register3 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register3_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register3 {
    #[inline(always)]
    fn default() -> ScreeningType1Register3 {
        <crate::RegValueT<ScreeningType1Register3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register4_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register4_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 4, same as screening_type_1_register_0"]
pub type ScreeningType1Register4 = crate::RegValueT<ScreeningType1Register4_SPEC>;

impl ScreeningType1Register4 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register4_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register4 {
    #[inline(always)]
    fn default() -> ScreeningType1Register4 {
        <crate::RegValueT<ScreeningType1Register4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register5_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register5_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 5, same as screening_type_1_register_0"]
pub type ScreeningType1Register5 = crate::RegValueT<ScreeningType1Register5_SPEC>;

impl ScreeningType1Register5 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register5_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register5 {
    #[inline(always)]
    fn default() -> ScreeningType1Register5 {
        <crate::RegValueT<ScreeningType1Register5_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register6_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register6_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 6, same as screening_type_1_register_0"]
pub type ScreeningType1Register6 = crate::RegValueT<ScreeningType1Register6_SPEC>;

impl ScreeningType1Register6 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register6_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register6 {
    #[inline(always)]
    fn default() -> ScreeningType1Register6 {
        <crate::RegValueT<ScreeningType1Register6_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register7_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register7_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 7, same as screening_type_1_register_0"]
pub type ScreeningType1Register7 = crate::RegValueT<ScreeningType1Register7_SPEC>;

impl ScreeningType1Register7 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register7_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register7 {
    #[inline(always)]
    fn default() -> ScreeningType1Register7 {
        <crate::RegValueT<ScreeningType1Register7_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register8_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register8_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 8, same as screening_type_1_register_0"]
pub type ScreeningType1Register8 = crate::RegValueT<ScreeningType1Register8_SPEC>;

impl ScreeningType1Register8 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register8_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register8 {
    #[inline(always)]
    fn default() -> ScreeningType1Register8 {
        <crate::RegValueT<ScreeningType1Register8_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register9_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register9_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 9, same as screening_type_1_register_0"]
pub type ScreeningType1Register9 = crate::RegValueT<ScreeningType1Register9_SPEC>;

impl ScreeningType1Register9 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register9_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register9 {
    #[inline(always)]
    fn default() -> ScreeningType1Register9 {
        <crate::RegValueT<ScreeningType1Register9_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register10_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register10_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 10, same as screening_type_1_register_0"]
pub type ScreeningType1Register10 = crate::RegValueT<ScreeningType1Register10_SPEC>;

impl ScreeningType1Register10 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register10_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register10 {
    #[inline(always)]
    fn default() -> ScreeningType1Register10 {
        <crate::RegValueT<ScreeningType1Register10_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register11_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register11_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 11, same as screening_type_1_register_0"]
pub type ScreeningType1Register11 = crate::RegValueT<ScreeningType1Register11_SPEC>;

impl ScreeningType1Register11 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register11_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register11 {
    #[inline(always)]
    fn default() -> ScreeningType1Register11 {
        <crate::RegValueT<ScreeningType1Register11_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register12_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register12_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 12, same as screening_type_1_register_0"]
pub type ScreeningType1Register12 = crate::RegValueT<ScreeningType1Register12_SPEC>;

impl ScreeningType1Register12 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register12_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register12 {
    #[inline(always)]
    fn default() -> ScreeningType1Register12 {
        <crate::RegValueT<ScreeningType1Register12_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register13_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register13_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 13, same as screening_type_1_register_0"]
pub type ScreeningType1Register13 = crate::RegValueT<ScreeningType1Register13_SPEC>;

impl ScreeningType1Register13 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register13_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register13 {
    #[inline(always)]
    fn default() -> ScreeningType1Register13 {
        <crate::RegValueT<ScreeningType1Register13_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register14_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register14_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 14, same as screening_type_1_register_0"]
pub type ScreeningType1Register14 = crate::RegValueT<ScreeningType1Register14_SPEC>;

impl ScreeningType1Register14 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register14_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register14 {
    #[inline(always)]
    fn default() -> ScreeningType1Register14 {
        <crate::RegValueT<ScreeningType1Register14_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType1Register15_SPEC;
impl crate::sealed::RegSpec for ScreeningType1Register15_SPEC {
    type DataType = u32;
}

#[doc = "screening type 1 register 15, same as screening_type_1_register_0"]
pub type ScreeningType1Register15 = crate::RegValueT<ScreeningType1Register15_SPEC>;

impl ScreeningType1Register15 {
    #[doc = "Queue Number (0 to 15)"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Match"]
    #[inline(always)]
    pub fn dstc_match(
        self,
    ) -> crate::common::RegisterField<
        4,
        0xff,
        1,
        0,
        u8,
        u8,
        ScreeningType1Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0xff,
            1,
            0,
            u8,
            u8,
            ScreeningType1Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "UDP Port Match"]
    #[inline(always)]
    pub fn udp_port_match(
        self,
    ) -> crate::common::RegisterField<
        12,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType1Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            12,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType1Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "DS/TC Enable"]
    #[inline(always)]
    pub fn dstc_enable(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, ScreeningType1Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<28,1,0,ScreeningType1Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "UDP port match enable"]
    #[inline(always)]
    pub fn udp_port_match_enable(
        self,
    ) -> crate::common::RegisterFieldBool<29, 1, 0, ScreeningType1Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<29,1,0,ScreeningType1Register15_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType1Register15 {
    #[inline(always)]
    fn default() -> ScreeningType1Register15 {
        <crate::RegValueT<ScreeningType1Register15_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register0_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register0_SPEC {
    type DataType = u32;
}

#[doc = "Screener Type 2 match registers operate independently of screener type 1 registers and offer additional match capabilities, extending the capabilities into vendor specific protocols."]
pub type ScreeningType2Register0 = crate::RegValueT<ScreeningType2Register0_SPEC>;

impl ScreeningType2Register0 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register0_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register0_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register0_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register0 {
    #[inline(always)]
    fn default() -> ScreeningType2Register0 {
        <crate::RegValueT<ScreeningType2Register0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register1_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register1_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 1, same as screening_type_2_register_0"]
pub type ScreeningType2Register1 = crate::RegValueT<ScreeningType2Register1_SPEC>;

impl ScreeningType2Register1 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register1_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register1_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register1 {
    #[inline(always)]
    fn default() -> ScreeningType2Register1 {
        <crate::RegValueT<ScreeningType2Register1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register2_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register2_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 2, same as screening_type_2_register_0"]
pub type ScreeningType2Register2 = crate::RegValueT<ScreeningType2Register2_SPEC>;

impl ScreeningType2Register2 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register2_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register2_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register2_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register2_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register2 {
    #[inline(always)]
    fn default() -> ScreeningType2Register2 {
        <crate::RegValueT<ScreeningType2Register2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register3_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register3_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 3, same as screening_type_2_register_0"]
pub type ScreeningType2Register3 = crate::RegValueT<ScreeningType2Register3_SPEC>;

impl ScreeningType2Register3 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register3_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register3_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register3_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register3_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register3 {
    #[inline(always)]
    fn default() -> ScreeningType2Register3 {
        <crate::RegValueT<ScreeningType2Register3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register4_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register4_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 4, same as screening_type_2_register_0"]
pub type ScreeningType2Register4 = crate::RegValueT<ScreeningType2Register4_SPEC>;

impl ScreeningType2Register4 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register4_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register4_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register4_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register4_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register4 {
    #[inline(always)]
    fn default() -> ScreeningType2Register4 {
        <crate::RegValueT<ScreeningType2Register4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register5_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register5_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 5, same as screening_type_2_register_0"]
pub type ScreeningType2Register5 = crate::RegValueT<ScreeningType2Register5_SPEC>;

impl ScreeningType2Register5 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register5_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register5_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register5_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register5_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register5 {
    #[inline(always)]
    fn default() -> ScreeningType2Register5 {
        <crate::RegValueT<ScreeningType2Register5_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register6_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register6_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 6, same as screening_type_2_register_0"]
pub type ScreeningType2Register6 = crate::RegValueT<ScreeningType2Register6_SPEC>;

impl ScreeningType2Register6 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register6_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register6_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register6_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register6_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register6 {
    #[inline(always)]
    fn default() -> ScreeningType2Register6 {
        <crate::RegValueT<ScreeningType2Register6_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register7_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register7_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 7, same as screening_type_2_register_0"]
pub type ScreeningType2Register7 = crate::RegValueT<ScreeningType2Register7_SPEC>;

impl ScreeningType2Register7 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register7_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register7_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register7_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register7 {
    #[inline(always)]
    fn default() -> ScreeningType2Register7 {
        <crate::RegValueT<ScreeningType2Register7_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register8_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register8_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 8, same as screening_type_2_register_0"]
pub type ScreeningType2Register8 = crate::RegValueT<ScreeningType2Register8_SPEC>;

impl ScreeningType2Register8 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register8_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register8_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register8_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register8_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register8_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register8_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register8 {
    #[inline(always)]
    fn default() -> ScreeningType2Register8 {
        <crate::RegValueT<ScreeningType2Register8_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register9_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register9_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 9, same as screening_type_2_register_0"]
pub type ScreeningType2Register9 = crate::RegValueT<ScreeningType2Register9_SPEC>;

impl ScreeningType2Register9 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register9_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register9_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register9_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register9_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register9_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register9_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register9 {
    #[inline(always)]
    fn default() -> ScreeningType2Register9 {
        <crate::RegValueT<ScreeningType2Register9_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register10_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register10_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 10, same as screening_type_2_register_0"]
pub type ScreeningType2Register10 = crate::RegValueT<ScreeningType2Register10_SPEC>;

impl ScreeningType2Register10 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register10_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register10_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register10_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register10_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register10_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register10_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register10 {
    #[inline(always)]
    fn default() -> ScreeningType2Register10 {
        <crate::RegValueT<ScreeningType2Register10_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register11_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register11_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 11, same as screening_type_2_register_0"]
pub type ScreeningType2Register11 = crate::RegValueT<ScreeningType2Register11_SPEC>;

impl ScreeningType2Register11 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register11_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register11_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register11_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register11_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register11_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register11_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register11 {
    #[inline(always)]
    fn default() -> ScreeningType2Register11 {
        <crate::RegValueT<ScreeningType2Register11_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register12_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register12_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 12, same as screening_type_2_register_0"]
pub type ScreeningType2Register12 = crate::RegValueT<ScreeningType2Register12_SPEC>;

impl ScreeningType2Register12 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register12_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register12_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register12_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register12_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register12_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register12_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register12 {
    #[inline(always)]
    fn default() -> ScreeningType2Register12 {
        <crate::RegValueT<ScreeningType2Register12_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register13_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register13_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 13, same as screening_type_2_register_0"]
pub type ScreeningType2Register13 = crate::RegValueT<ScreeningType2Register13_SPEC>;

impl ScreeningType2Register13 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register13_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register13_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register13_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register13_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register13_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register13_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register13 {
    #[inline(always)]
    fn default() -> ScreeningType2Register13 {
        <crate::RegValueT<ScreeningType2Register13_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register14_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register14_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 14, same as screening_type_2_register_0"]
pub type ScreeningType2Register14 = crate::RegValueT<ScreeningType2Register14_SPEC>;

impl ScreeningType2Register14 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register14_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register14_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register14_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register14_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register14_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register14_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register14 {
    #[inline(always)]
    fn default() -> ScreeningType2Register14 {
        <crate::RegValueT<ScreeningType2Register14_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2Register15_SPEC;
impl crate::sealed::RegSpec for ScreeningType2Register15_SPEC {
    type DataType = u32;
}

#[doc = "screening type 2 register 15, same as screening_type_2_register_0"]
pub type ScreeningType2Register15 = crate::RegValueT<ScreeningType2Register15_SPEC>;

impl ScreeningType2Register15 {
    #[doc = "\'Queue Number (0 to 15)\'"]
    #[inline(always)]
    pub fn queue_number(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xf,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xf,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'VLAN Priority\'"]
    #[inline(always)]
    pub fn vlan_priority(
        self,
    ) -> crate::common::RegisterField<
        4,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            4,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, ScreeningType2Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<7,1,0,ScreeningType2Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'VLAN Enable\'"]
    #[inline(always)]
    pub fn vlan_enable(
        self,
    ) -> crate::common::RegisterFieldBool<8, 1, 0, ScreeningType2Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<8,1,0,ScreeningType2Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Index to screener type 2 EtherType register\'"]
    #[inline(always)]
    pub fn index(
        self,
    ) -> crate::common::RegisterField<
        9,
        0x7,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            9,
            0x7,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'EtherType Enable\'"]
    #[inline(always)]
    pub fn ethertype_enable(
        self,
    ) -> crate::common::RegisterFieldBool<12, 1, 0, ScreeningType2Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<12,1,0,ScreeningType2Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare A - Index to screener type 2 Compare register \'"]
    #[inline(always)]
    pub fn compare_a(
        self,
    ) -> crate::common::RegisterField<
        13,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            13,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare A Enable\'"]
    #[inline(always)]
    pub fn compare_a_enable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ScreeningType2Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<18,1,0,ScreeningType2Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare B - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_b(
        self,
    ) -> crate::common::RegisterField<
        19,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            19,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare B Enable\'"]
    #[inline(always)]
    pub fn compare_b_enable(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, ScreeningType2Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<24,1,0,ScreeningType2Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Compare C - Index to screener type 2 Compare register\'"]
    #[inline(always)]
    pub fn compare_c(
        self,
    ) -> crate::common::RegisterField<
        25,
        0x1f,
        1,
        0,
        u8,
        u8,
        ScreeningType2Register15_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            25,
            0x1f,
            1,
            0,
            u8,
            u8,
            ScreeningType2Register15_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare C Enable\'"]
    #[inline(always)]
    pub fn compare_c_enable(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, ScreeningType2Register15_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<30,1,0,ScreeningType2Register15_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, ScreeningType2Register15_SPEC, crate::common::R>
    {
        crate::common::RegisterFieldBool::<31,1,0,ScreeningType2Register15_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ScreeningType2Register15 {
    #[inline(always)]
    fn default() -> ScreeningType2Register15 {
        <crate::RegValueT<ScreeningType2Register15_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxSchedCtrl_SPEC;
impl crate::sealed::RegSpec for TxSchedCtrl_SPEC {
    type DataType = u32;
}

#[doc = "This register controls the transmit scheduling algorithm the user can select for each active transmit queue. By default all queues are initialized to fixed priority, with the top indexed queue having overall priority"]
pub type TxSchedCtrl = crate::RegValueT<TxSchedCtrl_SPEC>;

impl TxSchedCtrl {
    #[doc = "\'Queue 0 selection.\n 00 : Fixed Priority\n 01 : CBS Enabled only valid for top two enabled queues and if CBS capability selected.\n 10 : DWRR Enabled\n 11 : ETS Enabled\'"]
    #[inline(always)]
    pub fn tx_sched_q0(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, TxSchedCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,TxSchedCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Queue 1 selection.\n 00 : Fixed Priority\n 01 : CBS Enabled only valid for top two enabled queues and if CBS capability selected.\n 10 : DWRR Enabled\n 11 : ETS Enabled\'"]
    #[inline(always)]
    pub fn tx_sched_q1(
        self,
    ) -> crate::common::RegisterField<2, 0x3, 1, 0, u8, u8, TxSchedCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<2,0x3,1,0,u8,u8,TxSchedCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "\'Queue 2 selection.\n 00 : Fixed Priority\n 01 : CBS Enabled only valid for top two enabled queues and if CBS capability selected.\n 10 : DWRR Enabled\n 11 : ETS Enabled"]
    #[inline(always)]
    pub fn tx_sched_q2(
        self,
    ) -> crate::common::RegisterField<4, 0x3, 1, 0, u8, u8, TxSchedCtrl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x3,1,0,u8,u8,TxSchedCtrl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn tx_sched_q3(
        self,
    ) -> crate::common::RegisterField<6, 0x3, 1, 0, u8, u8, TxSchedCtrl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<6,0x3,1,0,u8,u8,TxSchedCtrl_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_8(
        self,
    ) -> crate::common::RegisterField<8, 0xffffff, 1, 0, u32, u32, TxSchedCtrl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            8,
            0xffffff,
            1,
            0,
            u32,
            u32,
            TxSchedCtrl_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxSchedCtrl {
    #[inline(always)]
    fn default() -> TxSchedCtrl {
        <crate::RegValueT<TxSchedCtrl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BwRateLimitQ0To3_SPEC;
impl crate::sealed::RegSpec for BwRateLimitQ0To3_SPEC {
    type DataType = u32;
}

#[doc = "This register holds the DWRR weighting value or the ETS bandwidth percentage value used by the transmit scheduler for queues 0 to 3."]
pub type BwRateLimitQ0To3 = crate::RegValueT<BwRateLimitQ0To3_SPEC>;

impl BwRateLimitQ0To3 {
    #[doc = "\'DWRR Weighting / ETS Bandwidth Allocation for queue 0\'"]
    #[inline(always)]
    pub fn dwrr_ets_weight_q0(
        self,
    ) -> crate::common::RegisterField<0, 0xff, 1, 0, u8, u8, BwRateLimitQ0To3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xff,
            1,
            0,
            u8,
            u8,
            BwRateLimitQ0To3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'DWRR Weighting / ETS Bandwidth Allocation for queue 1\'"]
    #[inline(always)]
    pub fn dwrr_ets_weight_q1(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, BwRateLimitQ0To3_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            8,
            0xff,
            1,
            0,
            u8,
            u8,
            BwRateLimitQ0To3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'DWRR Weighting / ETS Bandwidth Allocation for queue 2\'"]
    #[inline(always)]
    pub fn dwrr_ets_weight_q2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xff,
        1,
        0,
        u8,
        u8,
        BwRateLimitQ0To3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xff,
            1,
            0,
            u8,
            u8,
            BwRateLimitQ0To3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn dwrr_ets_weight_q3(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, BwRateLimitQ0To3_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            24,
            0xff,
            1,
            0,
            u8,
            u8,
            BwRateLimitQ0To3_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BwRateLimitQ0To3 {
    #[inline(always)]
    fn default() -> BwRateLimitQ0To3 {
        <crate::RegValueT<BwRateLimitQ0To3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BwRateLimitQ4To7_SPEC;
impl crate::sealed::RegSpec for BwRateLimitQ4To7_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. EMAC has only 3 queues.  Access to the register returns AHB error."]
pub type BwRateLimitQ4To7 = crate::RegValueT<BwRateLimitQ4To7_SPEC>;

impl BwRateLimitQ4To7 {
    #[doc = "\'DWRR Weighting / ETS Bandwidth Allocation for queue 0\'"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BwRateLimitQ4To7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BwRateLimitQ4To7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BwRateLimitQ4To7 {
    #[inline(always)]
    fn default() -> BwRateLimitQ4To7 {
        <crate::RegValueT<BwRateLimitQ4To7_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BwRateLimitQ8To11_SPEC;
impl crate::sealed::RegSpec for BwRateLimitQ8To11_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. EMAC has only 3 queues.  Access to the register returns AHB error."]
pub type BwRateLimitQ8To11 = crate::RegValueT<BwRateLimitQ8To11_SPEC>;

impl BwRateLimitQ8To11 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BwRateLimitQ8To11_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BwRateLimitQ8To11_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BwRateLimitQ8To11 {
    #[inline(always)]
    fn default() -> BwRateLimitQ8To11 {
        <crate::RegValueT<BwRateLimitQ8To11_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BwRateLimitQ12To15_SPEC;
impl crate::sealed::RegSpec for BwRateLimitQ12To15_SPEC {
    type DataType = u32;
}

#[doc = "Not presents. EMAC has only 3 queues.  Access to the register returns AHB error."]
pub type BwRateLimitQ12To15 = crate::RegValueT<BwRateLimitQ12To15_SPEC>;

impl BwRateLimitQ12To15 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        BwRateLimitQ12To15_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            BwRateLimitQ12To15_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for BwRateLimitQ12To15 {
    #[inline(always)]
    fn default() -> BwRateLimitQ12To15 {
        <crate::RegValueT<BwRateLimitQ12To15_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxQSegAllocQ0To7_SPEC;
impl crate::sealed::RegSpec for TxQSegAllocQ0To7_SPEC {
    type DataType = u32;
}

#[doc = "This register allows the user to distribute the Transmit SRAM used by the DMA across the priority queues, for queues 0 to 7. The SRAM itself is split into a number of evenly sized segments (this is defined in the verilog configuration defs file - for the configuration used to generate this register description, the total number of segments was set to \'16\'). Those segments can then be freely distributed across the active queues, in powers of 2. I.e. a value of 0 would mean 1 segment has been allocated to the queue. A value of 1 would mean 2 segments, a value of 2 means 4 segments and so on. The reset values of these registers are defined in the configuration defs file."]
pub type TxQSegAllocQ0To7 = crate::RegValueT<TxQSegAllocQ0To7_SPEC>;

impl TxQSegAllocQ0To7 {
    #[doc = "Number of segments allocated to q0. This should be entered as a log 2, for example entering a value of 2 would grant 4 segments. A maximum of 32 segments can be granted."]
    #[inline(always)]
    pub fn segment_alloc_q0(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_3_3(
        self,
    ) -> crate::common::RegisterFieldBool<3, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<3,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn segment_alloc_q1(
        self,
    ) -> crate::common::RegisterField<4, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<4,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_7_7(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn segment_alloc_q2(
        self,
    ) -> crate::common::RegisterField<8, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_11_11(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_14_12(
        self,
    ) -> crate::common::RegisterField<12, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<12,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_15_15(
        self,
    ) -> crate::common::RegisterFieldBool<15, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<15,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_18_16(
        self,
    ) -> crate::common::RegisterField<16, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_19_19(
        self,
    ) -> crate::common::RegisterFieldBool<19, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<19,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_22_20(
        self,
    ) -> crate::common::RegisterField<20, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<20,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_23(
        self,
    ) -> crate::common::RegisterFieldBool<23, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<23,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_26_24(
        self,
    ) -> crate::common::RegisterField<24, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<24,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_27_27(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<27,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn removed_30_28(
        self,
    ) -> crate::common::RegisterField<28, 0x7, 1, 0, u8, u8, TxQSegAllocQ0To7_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<28,0x7,1,0,u8,u8,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_31(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, TxQSegAllocQ0To7_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,TxQSegAllocQ0To7_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for TxQSegAllocQ0To7 {
    #[inline(always)]
    fn default() -> TxQSegAllocQ0To7 {
        <crate::RegValueT<TxQSegAllocQ0To7_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TxQSegAllocQ8To15_SPEC;
impl crate::sealed::RegSpec for TxQSegAllocQ8To15_SPEC {
    type DataType = u32;
}

#[doc = "Not presents.  Access to the register returns AHB error."]
pub type TxQSegAllocQ8To15 = crate::RegValueT<TxQSegAllocQ8To15_SPEC>;

impl TxQSegAllocQ8To15 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TxQSegAllocQ8To15_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TxQSegAllocQ8To15_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TxQSegAllocQ8To15 {
    #[inline(always)]
    fn default() -> TxQSegAllocQ8To15 {
        <crate::RegValueT<TxQSegAllocQ8To15_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQ8Ptr_SPEC;
impl crate::sealed::RegSpec for ReceiveQ8Ptr_SPEC {
    type DataType = u32;
}

#[doc = "receive_q8_ptr to receive_q15_ptr doesn\'t present.  Access to the register returns AHB error."]
pub type ReceiveQ8Ptr = crate::RegValueT<ReceiveQ8Ptr_SPEC>;

impl ReceiveQ8Ptr {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQ8Ptr_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQ8Ptr_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQ8Ptr {
    #[inline(always)]
    fn default() -> ReceiveQ8Ptr {
        <crate::RegValueT<ReceiveQ8Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ReceiveQ15Ptr_SPEC;
impl crate::sealed::RegSpec for ReceiveQ15Ptr_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type ReceiveQ15Ptr = crate::RegValueT<ReceiveQ15Ptr_SPEC>;

impl ReceiveQ15Ptr {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        ReceiveQ15Ptr_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            ReceiveQ15Ptr_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ReceiveQ15Ptr {
    #[inline(always)]
    fn default() -> ReceiveQ15Ptr {
        <crate::RegValueT<ReceiveQ15Ptr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaRxbufSizeQ8_SPEC;
impl crate::sealed::RegSpec for DmaRxbufSizeQ8_SPEC {
    type DataType = u32;
}

#[doc = "dma_rxbuf_size_q8 to dma_rxbuf_size_q15 doesn\'t present.  Access to the register returns AHB error."]
pub type DmaRxbufSizeQ8 = crate::RegValueT<DmaRxbufSizeQ8_SPEC>;

impl DmaRxbufSizeQ8 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DmaRxbufSizeQ8_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DmaRxbufSizeQ8_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DmaRxbufSizeQ8 {
    #[inline(always)]
    fn default() -> DmaRxbufSizeQ8 {
        <crate::RegValueT<DmaRxbufSizeQ8_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaRxbufSizeQ15_SPEC;
impl crate::sealed::RegSpec for DmaRxbufSizeQ15_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type DmaRxbufSizeQ15 = crate::RegValueT<DmaRxbufSizeQ15_SPEC>;

impl DmaRxbufSizeQ15 {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        DmaRxbufSizeQ15_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            DmaRxbufSizeQ15_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for DmaRxbufSizeQ15 {
    #[inline(always)]
    fn default() -> DmaRxbufSizeQ15 {
        <crate::RegValueT<DmaRxbufSizeQ15_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ1Enable_SPEC;
impl crate::sealed::RegSpec for IntQ1Enable_SPEC {
    type DataType = u32;
}

#[doc = "At reset all interrupts are disabled. Writing a one to the relevant bit location enables the required interrupt. This register is write only and when read will return zero."]
pub type IntQ1Enable = crate::RegValueT<IntQ1Enable_SPEC>;

impl IntQ1Enable {
    #[doc = "Enable Receive complete interrupt"]
    #[inline(always)]
    pub fn enable_receive_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ1Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<1,1,0,IntQ1Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable RX used bit read interrupt"]
    #[inline(always)]
    pub fn enable_rx_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ1Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<2,1,0,IntQ1Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable Retry limit exceeded or late collision interrupt"]
    #[inline(always)]
    pub fn enable_retry_limit_exceeded_or_late_collision_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ1Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5,1,0,IntQ1Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable Transmit frame corruption due to AMBA (AXI/AHB) error interrupt"]
    #[inline(always)]
    pub fn enable_transmit_frame_corruption_due_to_amba_error_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ1Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6,1,0,IntQ1Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable Transmit complete interrupt"]
    #[inline(always)]
    pub fn enable_transmit_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ1Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7,1,0,IntQ1Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable bresp not OK interrupt"]
    #[inline(always)]
    pub fn enable_resp_not_ok_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ1Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ1Enable_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ1Enable {
    #[inline(always)]
    fn default() -> IntQ1Enable {
        <crate::RegValueT<IntQ1Enable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ2Enable_SPEC;
impl crate::sealed::RegSpec for IntQ2Enable_SPEC {
    type DataType = u32;
}

#[doc = "At reset all interrupts are disabled. Writing a one to the relevant bit location enables the required interrupt. This register is write only and when read will return zero."]
pub type IntQ2Enable = crate::RegValueT<IntQ2Enable_SPEC>;

impl IntQ2Enable {
    #[doc = "Enable Receive complete interrupt"]
    #[inline(always)]
    pub fn enable_receive_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ2Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<1,1,0,IntQ2Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable RX used bit read interrupt"]
    #[inline(always)]
    pub fn enable_rx_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ2Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<2,1,0,IntQ2Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable Retry limit exceeded or late collision interrupt"]
    #[inline(always)]
    pub fn enable_retry_limit_exceeded_or_late_collision_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ2Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5,1,0,IntQ2Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable Transmit frame corruption due to AMBA (AXI/AHB) error interrupt"]
    #[inline(always)]
    pub fn enable_transmit_frame_corruption_due_to_amba_error_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ2Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6,1,0,IntQ2Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable Transmit complete interrupt"]
    #[inline(always)]
    pub fn enable_transmit_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ2Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7,1,0,IntQ2Enable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Enable bresp not OK interrupt"]
    #[inline(always)]
    pub fn enable_resp_not_ok_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ2Enable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ2Enable_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ2Enable {
    #[inline(always)]
    fn default() -> IntQ2Enable {
        <crate::RegValueT<IntQ2Enable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ3Enable_SPEC;
impl crate::sealed::RegSpec for IntQ3Enable_SPEC {
    type DataType = u32;
}

#[doc = "int_q3_enable to int_q7_enable doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ3Enable = crate::RegValueT<IntQ3Enable_SPEC>;

impl IntQ3Enable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ3Enable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ3Enable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ3Enable {
    #[inline(always)]
    fn default() -> IntQ3Enable {
        <crate::RegValueT<IntQ3Enable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ7Enable_SPEC;
impl crate::sealed::RegSpec for IntQ7Enable_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ7Enable = crate::RegValueT<IntQ7Enable_SPEC>;

impl IntQ7Enable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ7Enable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ7Enable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ7Enable {
    #[inline(always)]
    fn default() -> IntQ7Enable {
        <crate::RegValueT<IntQ7Enable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ1Disable_SPEC;
impl crate::sealed::RegSpec for IntQ1Disable_SPEC {
    type DataType = u32;
}

#[doc = "Writing a 1 to the relevant bit location disables that particular interrupt. This register is write only and when read will return zero."]
pub type IntQ1Disable = crate::RegValueT<IntQ1Disable_SPEC>;

impl IntQ1Disable {
    #[doc = "Disable Receive complete interrupt"]
    #[inline(always)]
    pub fn disable_receive_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ1Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<1,1,0,IntQ1Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable RX used bit read interrupt"]
    #[inline(always)]
    pub fn disable_rx_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ1Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<2,1,0,IntQ1Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable Retry limit exceeded or late collision interrupt"]
    #[inline(always)]
    pub fn disable_retry_limit_exceeded_or_late_collision_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ1Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5,1,0,IntQ1Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable Transmit frame corruption due to AMBA (AXI/AHB) error interrupt"]
    #[inline(always)]
    pub fn disable_transmit_frame_corruption_due_to_amba_error_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ1Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6,1,0,IntQ1Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable Transmit complete interrupt"]
    #[inline(always)]
    pub fn disable_transmit_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ1Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7,1,0,IntQ1Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable bresp not OK interrupt"]
    #[inline(always)]
    pub fn disable_resp_not_ok_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ1Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ1Disable_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ1Disable {
    #[inline(always)]
    fn default() -> IntQ1Disable {
        <crate::RegValueT<IntQ1Disable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ2Disable_SPEC;
impl crate::sealed::RegSpec for IntQ2Disable_SPEC {
    type DataType = u32;
}

#[doc = "Writing a 1 to the relevant bit location disables that particular interrupt. This register is write only and when read will return zero."]
pub type IntQ2Disable = crate::RegValueT<IntQ2Disable_SPEC>;

impl IntQ2Disable {
    #[doc = "Disable Receive complete interrupt"]
    #[inline(always)]
    pub fn disable_receive_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ2Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<1,1,0,IntQ2Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable RX used bit read interrupt"]
    #[inline(always)]
    pub fn disable_rx_used_bit_read_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ2Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<2,1,0,IntQ2Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable Retry limit exceeded or late collision interrupt"]
    #[inline(always)]
    pub fn disable_retry_limit_exceeded_or_late_collision_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ2Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<5,1,0,IntQ2Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable Transmit frame corruption due to AMBA (AXI/AHB) error interrupt"]
    #[inline(always)]
    pub fn disable_transmit_frame_corruption_due_to_amba_error_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ2Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<6,1,0,IntQ2Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable Transmit complete interrupt"]
    #[inline(always)]
    pub fn disable_transmit_complete_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ2Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<7,1,0,IntQ2Disable_SPEC,crate::common::W>::from_register(self,0)
    }

    #[doc = "Disable bresp not OK interrupt"]
    #[inline(always)]
    pub fn disable_resp_not_ok_interrupt(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ2Disable_SPEC, crate::common::W> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ2Disable_SPEC,crate::common::W>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ2Disable {
    #[inline(always)]
    fn default() -> IntQ2Disable {
        <crate::RegValueT<IntQ2Disable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ3Disable_SPEC;
impl crate::sealed::RegSpec for IntQ3Disable_SPEC {
    type DataType = u32;
}

#[doc = "int_q3_disable to int_q7_disable doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ3Disable = crate::RegValueT<IntQ3Disable_SPEC>;

impl IntQ3Disable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ3Disable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ3Disable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ3Disable {
    #[inline(always)]
    fn default() -> IntQ3Disable {
        <crate::RegValueT<IntQ3Disable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ7Disable_SPEC;
impl crate::sealed::RegSpec for IntQ7Disable_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ7Disable = crate::RegValueT<IntQ7Disable_SPEC>;

impl IntQ7Disable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ7Disable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ7Disable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ7Disable {
    #[inline(always)]
    fn default() -> IntQ7Disable {
        <crate::RegValueT<IntQ7Disable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ1Mask_SPEC;
impl crate::sealed::RegSpec for IntQ1Mask_SPEC {
    type DataType = u32;
}

#[doc = "The interrupt mask register is a read only register indicating which interrupts are masked. All bits are set at reset and can be reset individually by writing to the interrupt enable register or set individually by writing to the interrupt disable register. Having separate address locations for enable and disable saves the need for performing a read modify write when updating the interrupt mask register. For test purposes there is a write-only function to this register that allows the bits in the interrupt status register to be set or cleared, regardless of the state of the mask register."]
pub type IntQ1Mask = crate::RegValueT<IntQ1Mask_SPEC>;

impl IntQ1Mask {
    #[doc = "receive complete interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn receive_complete_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ1Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntQ1Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the RX Used interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn rx_used_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ1Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntQ1Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "retry limit exceeded or late collision interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn retry_limit_exceeded_or_late_collision_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ1Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntQ1Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the AMBA (AXI/AHB) error interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn amba_error_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ1Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntQ1Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "transmit complete interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn transmit_complete_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ1Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntQ1Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "bresp not OK interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn resp_not_ok_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ1Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ1Mask_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ1Mask {
    #[inline(always)]
    fn default() -> IntQ1Mask {
        <crate::RegValueT<IntQ1Mask_SPEC> as RegisterValue<_>>::new(2278)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ2Mask_SPEC;
impl crate::sealed::RegSpec for IntQ2Mask_SPEC {
    type DataType = u32;
}

#[doc = "The interrupt mask register is a read only register indicating which interrupts are masked. All bits are set at reset and can be reset individually by writing to the interrupt enable register or set individually by writing to the interrupt disable register. Having separate address locations for enable and disable saves the need for performing a read modify write when updating the interrupt mask register. For test purposes there is a write-only function to this register that allows the bits in the interrupt status register to be set or cleared, regardless of the state of the mask register."]
pub type IntQ2Mask = crate::RegValueT<IntQ2Mask_SPEC>;

impl IntQ2Mask {
    #[doc = "receive complete interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn receive_complete_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, IntQ2Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, IntQ2Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the RX Used interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn rx_used_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, IntQ2Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, IntQ2Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "retry limit exceeded or late collision interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn retry_limit_exceeded_or_late_collision_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<5, 1, 0, IntQ2Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<5, 1, 0, IntQ2Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "A read of this register returns the value of the AMBA (AXI/AHB) error interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn amba_error_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<6, 1, 0, IntQ2Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<6, 1, 0, IntQ2Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "transmit complete interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn transmit_complete_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<7, 1, 0, IntQ2Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<7, 1, 0, IntQ2Mask_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "bresp not OK interrupt mask.\n 0: Interrupt is enabled.\n 1: Interrupt is disabled. \nA write to this register directly affects the state of the corresponding bit in the interrupt status register, causing an interrupt to be generated if a 1 is written."]
    #[inline(always)]
    pub fn resp_not_ok_interrupt_mask(
        self,
    ) -> crate::common::RegisterFieldBool<11, 1, 0, IntQ2Mask_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<11,1,0,IntQ2Mask_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for IntQ2Mask {
    #[inline(always)]
    fn default() -> IntQ2Mask {
        <crate::RegValueT<IntQ2Mask_SPEC> as RegisterValue<_>>::new(2278)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ3Mask_SPEC;
impl crate::sealed::RegSpec for IntQ3Mask_SPEC {
    type DataType = u32;
}

#[doc = "int_q3_mask to int_q7_mask doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ3Mask = crate::RegValueT<IntQ3Mask_SPEC>;

impl IntQ3Mask {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, IntQ3Mask_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ3Mask_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ3Mask {
    #[inline(always)]
    fn default() -> IntQ3Mask {
        <crate::RegValueT<IntQ3Mask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ7Mask_SPEC;
impl crate::sealed::RegSpec for IntQ7Mask_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ7Mask = crate::RegValueT<IntQ7Mask_SPEC>;

impl IntQ7Mask {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, IntQ7Mask_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ7Mask_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ7Mask {
    #[inline(always)]
    fn default() -> IntQ7Mask {
        <crate::RegValueT<IntQ7Mask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ8Enable_SPEC;
impl crate::sealed::RegSpec for IntQ8Enable_SPEC {
    type DataType = u32;
}

#[doc = "int_q8_enable to int_q15_enable doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ8Enable = crate::RegValueT<IntQ8Enable_SPEC>;

impl IntQ8Enable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ8Enable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ8Enable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ8Enable {
    #[inline(always)]
    fn default() -> IntQ8Enable {
        <crate::RegValueT<IntQ8Enable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ15Enable_SPEC;
impl crate::sealed::RegSpec for IntQ15Enable_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ15Enable = crate::RegValueT<IntQ15Enable_SPEC>;

impl IntQ15Enable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ15Enable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ15Enable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ15Enable {
    #[inline(always)]
    fn default() -> IntQ15Enable {
        <crate::RegValueT<IntQ15Enable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ8Disable_SPEC;
impl crate::sealed::RegSpec for IntQ8Disable_SPEC {
    type DataType = u32;
}

#[doc = "int_q8_disable to int_q15_disable doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ8Disable = crate::RegValueT<IntQ8Disable_SPEC>;

impl IntQ8Disable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ8Disable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ8Disable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ8Disable {
    #[inline(always)]
    fn default() -> IntQ8Disable {
        <crate::RegValueT<IntQ8Disable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ15Disable_SPEC;
impl crate::sealed::RegSpec for IntQ15Disable_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ15Disable = crate::RegValueT<IntQ15Disable_SPEC>;

impl IntQ15Disable {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ15Disable_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ15Disable_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ15Disable {
    #[inline(always)]
    fn default() -> IntQ15Disable {
        <crate::RegValueT<IntQ15Disable_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ8Mask_SPEC;
impl crate::sealed::RegSpec for IntQ8Mask_SPEC {
    type DataType = u32;
}

#[doc = "int_q8_mask to int_q15_mask doesn\'t present.  Access to the register returns AHB error."]
pub type IntQ8Mask = crate::RegValueT<IntQ8Mask_SPEC>;

impl IntQ8Mask {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<0, 0xffffffff, 1, 0, u32, u32, IntQ8Mask_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ8Mask_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ8Mask {
    #[inline(always)]
    fn default() -> IntQ8Mask {
        <crate::RegValueT<IntQ8Mask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntQ15Mask_SPEC;
impl crate::sealed::RegSpec for IntQ15Mask_SPEC {
    type DataType = u32;
}

#[doc = "Not presents."]
pub type IntQ15Mask = crate::RegValueT<IntQ15Mask_SPEC>;

impl IntQ15Mask {
    #[doc = "Write ignore, read 0"]
    #[inline(always)]
    pub fn removed_31_0(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        IntQ15Mask_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            IntQ15Mask_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for IntQ15Mask {
    #[inline(always)]
    fn default() -> IntQ15Mask {
        <crate::RegValueT<IntQ15Mask_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg0_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg0_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg0 = crate::RegValueT<ScreeningType2EthertypeReg0_SPEC>;

impl ScreeningType2EthertypeReg0 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg0_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg0_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg0 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg0 {
        <crate::RegValueT<ScreeningType2EthertypeReg0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg1_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg1_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg1 = crate::RegValueT<ScreeningType2EthertypeReg1_SPEC>;

impl ScreeningType2EthertypeReg1 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg1 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg1 {
        <crate::RegValueT<ScreeningType2EthertypeReg1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg2_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg2_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg2 = crate::RegValueT<ScreeningType2EthertypeReg2_SPEC>;

impl ScreeningType2EthertypeReg2 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg2_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg2_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg2_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg2_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg2 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg2 {
        <crate::RegValueT<ScreeningType2EthertypeReg2_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg3_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg3_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg3 = crate::RegValueT<ScreeningType2EthertypeReg3_SPEC>;

impl ScreeningType2EthertypeReg3 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg3_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg3_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg3_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg3_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg3 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg3 {
        <crate::RegValueT<ScreeningType2EthertypeReg3_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg4_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg4_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg4 = crate::RegValueT<ScreeningType2EthertypeReg4_SPEC>;

impl ScreeningType2EthertypeReg4 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg4_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg4_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg4_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg4_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg4 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg4 {
        <crate::RegValueT<ScreeningType2EthertypeReg4_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg5_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg5_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg5 = crate::RegValueT<ScreeningType2EthertypeReg5_SPEC>;

impl ScreeningType2EthertypeReg5 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg5_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg5_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg5_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg5_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg5 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg5 {
        <crate::RegValueT<ScreeningType2EthertypeReg5_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg6_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg6_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg6 = crate::RegValueT<ScreeningType2EthertypeReg6_SPEC>;

impl ScreeningType2EthertypeReg6 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg6_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg6_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg6_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg6_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg6 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg6 {
        <crate::RegValueT<ScreeningType2EthertypeReg6_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ScreeningType2EthertypeReg7_SPEC;
impl crate::sealed::RegSpec for ScreeningType2EthertypeReg7_SPEC {
    type DataType = u32;
}

#[doc = "Ethertype Register"]
pub type ScreeningType2EthertypeReg7 = crate::RegValueT<ScreeningType2EthertypeReg7_SPEC>;

impl ScreeningType2EthertypeReg7 {
    #[doc = "\'EtherType compare value\'"]
    #[inline(always)]
    pub fn compare_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg7_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg7_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_16(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        ScreeningType2EthertypeReg7_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            ScreeningType2EthertypeReg7_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for ScreeningType2EthertypeReg7 {
    #[inline(always)]
    fn default() -> ScreeningType2EthertypeReg7 {
        <crate::RegValueT<ScreeningType2EthertypeReg7_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare0Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare0Word0_SPEC {
    type DataType = u32;
}

#[doc = "\'Compare A, B and C fields of the screener type 2 match register are pointers to a pool of up to 32 compare registers. If enabled the compare is true if the data at the OFFSET into the frame, ANDed with the MASK Value if the mask is enabled, is equal to the COMPARE Value. Either a 16 bit comparison or a 32 bit comparison is done. This selection is made via the associated compare word1 register bit 9. If a 16 bit comparison is selected, then a 16 bit mask is also available to the user to select which bits should be compared. If the 32 bit compare option is selected, then no mask is available. The byte at the OFFSET number of bytes from the index start is compared thru bits 7 to 0 of the configured VALUE. The byte at the OFFSET number of bytes + 1 from the index start is compared thru bits 15 to 8 of the configured VALUE and so on. The OFFSET can be configured to be from 0 to 127 bytes from either the start of the frame, the byte following the therType field (last EtherType in the header if the frame is VLAN tagged), the byte following the IP header (IPv4 or IPv6) or from the byte following the start of the TCP/UDP header. The required number of Type 2 screening registers up to a maximum of 32 is configurable in the gem defines file and have been allocated APB address space between 0x700 and 0x7fc. Note. when using RX Partial Store and Forward mode and priority queues, the frame offset must be less than the Partial Store and Forward watermark. If the offset is higher than the watermark value it\'s not possible to identify the priority queue before the frame is sent to the AMBA interface, and an incorrect priority queue may be used. \'"]
pub type Type2Compare0Word0 = crate::RegValueT<Type2Compare0Word0_SPEC>;

impl Type2Compare0Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare0Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare0Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare0Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare0Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare0Word0 {
    #[inline(always)]
    fn default() -> Type2Compare0Word0 {
        <crate::RegValueT<Type2Compare0Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare0Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare0Word1_SPEC {
    type DataType = u32;
}

#[doc = "\'Type2 Compare Word 1\'"]
pub type Type2Compare0Word1 = crate::RegValueT<Type2Compare0Word1_SPEC>;

impl Type2Compare0Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare0Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare0Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare0Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare0Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare0Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare0Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare0Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare0Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare0Word1 {
    #[inline(always)]
    fn default() -> Type2Compare0Word1 {
        <crate::RegValueT<Type2Compare0Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare1Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare1Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare1Word0 = crate::RegValueT<Type2Compare1Word0_SPEC>;

impl Type2Compare1Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare1Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare1Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare1Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare1Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare1Word0 {
    #[inline(always)]
    fn default() -> Type2Compare1Word0 {
        <crate::RegValueT<Type2Compare1Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare1Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare1Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare1Word1 = crate::RegValueT<Type2Compare1Word1_SPEC>;

impl Type2Compare1Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare1Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare1Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare1Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare1Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare1Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare1Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare1Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare1Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare1Word1 {
    #[inline(always)]
    fn default() -> Type2Compare1Word1 {
        <crate::RegValueT<Type2Compare1Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare2Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare2Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare2Word0 = crate::RegValueT<Type2Compare2Word0_SPEC>;

impl Type2Compare2Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare2Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare2Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare2Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare2Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare2Word0 {
    #[inline(always)]
    fn default() -> Type2Compare2Word0 {
        <crate::RegValueT<Type2Compare2Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare2Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare2Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare2Word1 = crate::RegValueT<Type2Compare2Word1_SPEC>;

impl Type2Compare2Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare2Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare2Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare2Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare2Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare2Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare2Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare2Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare2Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare2Word1 {
    #[inline(always)]
    fn default() -> Type2Compare2Word1 {
        <crate::RegValueT<Type2Compare2Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare3Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare3Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare3Word0 = crate::RegValueT<Type2Compare3Word0_SPEC>;

impl Type2Compare3Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare3Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare3Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare3Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare3Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare3Word0 {
    #[inline(always)]
    fn default() -> Type2Compare3Word0 {
        <crate::RegValueT<Type2Compare3Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare3Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare3Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare3Word1 = crate::RegValueT<Type2Compare3Word1_SPEC>;

impl Type2Compare3Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare3Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare3Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare3Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare3Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare3Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare3Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare3Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare3Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare3Word1 {
    #[inline(always)]
    fn default() -> Type2Compare3Word1 {
        <crate::RegValueT<Type2Compare3Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare4Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare4Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare4Word0 = crate::RegValueT<Type2Compare4Word0_SPEC>;

impl Type2Compare4Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare4Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare4Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare4Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare4Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare4Word0 {
    #[inline(always)]
    fn default() -> Type2Compare4Word0 {
        <crate::RegValueT<Type2Compare4Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare4Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare4Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare4Word1 = crate::RegValueT<Type2Compare4Word1_SPEC>;

impl Type2Compare4Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare4Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare4Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare4Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare4Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare4Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare4Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare4Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare4Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare4Word1 {
    #[inline(always)]
    fn default() -> Type2Compare4Word1 {
        <crate::RegValueT<Type2Compare4Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare5Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare5Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare5Word0 = crate::RegValueT<Type2Compare5Word0_SPEC>;

impl Type2Compare5Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare5Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare5Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare5Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare5Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare5Word0 {
    #[inline(always)]
    fn default() -> Type2Compare5Word0 {
        <crate::RegValueT<Type2Compare5Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare5Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare5Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare5Word1 = crate::RegValueT<Type2Compare5Word1_SPEC>;

impl Type2Compare5Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare5Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare5Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare5Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare5Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare5Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare5Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare5Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare5Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare5Word1 {
    #[inline(always)]
    fn default() -> Type2Compare5Word1 {
        <crate::RegValueT<Type2Compare5Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare6Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare6Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare6Word0 = crate::RegValueT<Type2Compare6Word0_SPEC>;

impl Type2Compare6Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare6Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare6Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare6Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare6Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare6Word0 {
    #[inline(always)]
    fn default() -> Type2Compare6Word0 {
        <crate::RegValueT<Type2Compare6Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare6Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare6Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare6Word1 = crate::RegValueT<Type2Compare6Word1_SPEC>;

impl Type2Compare6Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare6Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare6Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare6Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare6Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare6Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare6Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare6Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare6Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare6Word1 {
    #[inline(always)]
    fn default() -> Type2Compare6Word1 {
        <crate::RegValueT<Type2Compare6Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare7Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare7Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare7Word0 = crate::RegValueT<Type2Compare7Word0_SPEC>;

impl Type2Compare7Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare7Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare7Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare7Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare7Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare7Word0 {
    #[inline(always)]
    fn default() -> Type2Compare7Word0 {
        <crate::RegValueT<Type2Compare7Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare7Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare7Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare7Word1 = crate::RegValueT<Type2Compare7Word1_SPEC>;

impl Type2Compare7Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare7Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare7Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare7Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare7Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare7Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare7Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare7Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare7Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare7Word1 {
    #[inline(always)]
    fn default() -> Type2Compare7Word1 {
        <crate::RegValueT<Type2Compare7Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare8Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare8Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare8Word0 = crate::RegValueT<Type2Compare8Word0_SPEC>;

impl Type2Compare8Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare8Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare8Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare8Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare8Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare8Word0 {
    #[inline(always)]
    fn default() -> Type2Compare8Word0 {
        <crate::RegValueT<Type2Compare8Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare8Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare8Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare8Word1 = crate::RegValueT<Type2Compare8Word1_SPEC>;

impl Type2Compare8Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare8Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare8Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare8Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare8Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare8Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare8Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare8Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare8Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare8Word1 {
    #[inline(always)]
    fn default() -> Type2Compare8Word1 {
        <crate::RegValueT<Type2Compare8Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare9Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare9Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare9Word0 = crate::RegValueT<Type2Compare9Word0_SPEC>;

impl Type2Compare9Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare9Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare9Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare9Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare9Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare9Word0 {
    #[inline(always)]
    fn default() -> Type2Compare9Word0 {
        <crate::RegValueT<Type2Compare9Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare9Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare9Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare9Word1 = crate::RegValueT<Type2Compare9Word1_SPEC>;

impl Type2Compare9Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare9Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare9Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare9Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare9Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare9Word1_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare9Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare9Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare9Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare9Word1 {
    #[inline(always)]
    fn default() -> Type2Compare9Word1 {
        <crate::RegValueT<Type2Compare9Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare10Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare10Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare10Word0 = crate::RegValueT<Type2Compare10Word0_SPEC>;

impl Type2Compare10Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare10Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare10Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare10Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare10Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare10Word0 {
    #[inline(always)]
    fn default() -> Type2Compare10Word0 {
        <crate::RegValueT<Type2Compare10Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare10Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare10Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare10Word1 = crate::RegValueT<Type2Compare10Word1_SPEC>;

impl Type2Compare10Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare10Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare10Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare10Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare10Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare10Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare10Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare10Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare10Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare10Word1 {
    #[inline(always)]
    fn default() -> Type2Compare10Word1 {
        <crate::RegValueT<Type2Compare10Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare11Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare11Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare11Word0 = crate::RegValueT<Type2Compare11Word0_SPEC>;

impl Type2Compare11Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare11Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare11Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare11Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare11Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare11Word0 {
    #[inline(always)]
    fn default() -> Type2Compare11Word0 {
        <crate::RegValueT<Type2Compare11Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare11Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare11Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare11Word1 = crate::RegValueT<Type2Compare11Word1_SPEC>;

impl Type2Compare11Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare11Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare11Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare11Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare11Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare11Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare11Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare11Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare11Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare11Word1 {
    #[inline(always)]
    fn default() -> Type2Compare11Word1 {
        <crate::RegValueT<Type2Compare11Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare12Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare12Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare12Word0 = crate::RegValueT<Type2Compare12Word0_SPEC>;

impl Type2Compare12Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare12Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare12Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare12Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare12Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare12Word0 {
    #[inline(always)]
    fn default() -> Type2Compare12Word0 {
        <crate::RegValueT<Type2Compare12Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare12Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare12Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare12Word1 = crate::RegValueT<Type2Compare12Word1_SPEC>;

impl Type2Compare12Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare12Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare12Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare12Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare12Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare12Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare12Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare12Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare12Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare12Word1 {
    #[inline(always)]
    fn default() -> Type2Compare12Word1 {
        <crate::RegValueT<Type2Compare12Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare13Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare13Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare13Word0 = crate::RegValueT<Type2Compare13Word0_SPEC>;

impl Type2Compare13Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare13Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare13Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare13Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare13Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare13Word0 {
    #[inline(always)]
    fn default() -> Type2Compare13Word0 {
        <crate::RegValueT<Type2Compare13Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare13Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare13Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare13Word1 = crate::RegValueT<Type2Compare13Word1_SPEC>;

impl Type2Compare13Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare13Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare13Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare13Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare13Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare13Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare13Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare13Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare13Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare13Word1 {
    #[inline(always)]
    fn default() -> Type2Compare13Word1 {
        <crate::RegValueT<Type2Compare13Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare14Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare14Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare14Word0 = crate::RegValueT<Type2Compare14Word0_SPEC>;

impl Type2Compare14Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare14Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare14Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare14Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare14Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare14Word0 {
    #[inline(always)]
    fn default() -> Type2Compare14Word0 {
        <crate::RegValueT<Type2Compare14Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare14Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare14Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare14Word1 = crate::RegValueT<Type2Compare14Word1_SPEC>;

impl Type2Compare14Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare14Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare14Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare14Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare14Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare14Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare14Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare14Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare14Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare14Word1 {
    #[inline(always)]
    fn default() -> Type2Compare14Word1 {
        <crate::RegValueT<Type2Compare14Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare15Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare15Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare15Word0 = crate::RegValueT<Type2Compare15Word0_SPEC>;

impl Type2Compare15Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare15Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare15Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare15Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare15Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare15Word0 {
    #[inline(always)]
    fn default() -> Type2Compare15Word0 {
        <crate::RegValueT<Type2Compare15Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare15Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare15Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare15Word1 = crate::RegValueT<Type2Compare15Word1_SPEC>;

impl Type2Compare15Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare15Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare15Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare15Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare15Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare15Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare15Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare15Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare15Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare15Word1 {
    #[inline(always)]
    fn default() -> Type2Compare15Word1 {
        <crate::RegValueT<Type2Compare15Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare16Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare16Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare16Word0 = crate::RegValueT<Type2Compare16Word0_SPEC>;

impl Type2Compare16Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare16Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare16Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare16Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare16Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare16Word0 {
    #[inline(always)]
    fn default() -> Type2Compare16Word0 {
        <crate::RegValueT<Type2Compare16Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare16Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare16Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare16Word1 = crate::RegValueT<Type2Compare16Word1_SPEC>;

impl Type2Compare16Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare16Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare16Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare16Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare16Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare16Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare16Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare16Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare16Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare16Word1 {
    #[inline(always)]
    fn default() -> Type2Compare16Word1 {
        <crate::RegValueT<Type2Compare16Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare17Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare17Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare17Word0 = crate::RegValueT<Type2Compare17Word0_SPEC>;

impl Type2Compare17Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare17Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare17Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare17Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare17Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare17Word0 {
    #[inline(always)]
    fn default() -> Type2Compare17Word0 {
        <crate::RegValueT<Type2Compare17Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare17Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare17Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare17Word1 = crate::RegValueT<Type2Compare17Word1_SPEC>;

impl Type2Compare17Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare17Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare17Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare17Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare17Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare17Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare17Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare17Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare17Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare17Word1 {
    #[inline(always)]
    fn default() -> Type2Compare17Word1 {
        <crate::RegValueT<Type2Compare17Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare18Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare18Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare18Word0 = crate::RegValueT<Type2Compare18Word0_SPEC>;

impl Type2Compare18Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare18Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare18Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare18Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare18Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare18Word0 {
    #[inline(always)]
    fn default() -> Type2Compare18Word0 {
        <crate::RegValueT<Type2Compare18Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare18Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare18Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare18Word1 = crate::RegValueT<Type2Compare18Word1_SPEC>;

impl Type2Compare18Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare18Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare18Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare18Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare18Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare18Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare18Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare18Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare18Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare18Word1 {
    #[inline(always)]
    fn default() -> Type2Compare18Word1 {
        <crate::RegValueT<Type2Compare18Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare19Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare19Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare19Word0 = crate::RegValueT<Type2Compare19Word0_SPEC>;

impl Type2Compare19Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare19Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare19Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare19Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare19Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare19Word0 {
    #[inline(always)]
    fn default() -> Type2Compare19Word0 {
        <crate::RegValueT<Type2Compare19Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare19Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare19Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare19Word1 = crate::RegValueT<Type2Compare19Word1_SPEC>;

impl Type2Compare19Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare19Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare19Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare19Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare19Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare19Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare19Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare19Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare19Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare19Word1 {
    #[inline(always)]
    fn default() -> Type2Compare19Word1 {
        <crate::RegValueT<Type2Compare19Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare20Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare20Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare20Word0 = crate::RegValueT<Type2Compare20Word0_SPEC>;

impl Type2Compare20Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare20Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare20Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare20Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare20Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare20Word0 {
    #[inline(always)]
    fn default() -> Type2Compare20Word0 {
        <crate::RegValueT<Type2Compare20Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare20Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare20Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare20Word1 = crate::RegValueT<Type2Compare20Word1_SPEC>;

impl Type2Compare20Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare20Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare20Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare20Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare20Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare20Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare20Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare20Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare20Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare20Word1 {
    #[inline(always)]
    fn default() -> Type2Compare20Word1 {
        <crate::RegValueT<Type2Compare20Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare21Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare21Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare21Word0 = crate::RegValueT<Type2Compare21Word0_SPEC>;

impl Type2Compare21Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare21Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare21Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare21Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare21Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare21Word0 {
    #[inline(always)]
    fn default() -> Type2Compare21Word0 {
        <crate::RegValueT<Type2Compare21Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare21Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare21Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare21Word1 = crate::RegValueT<Type2Compare21Word1_SPEC>;

impl Type2Compare21Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare21Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare21Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare21Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare21Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare21Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare21Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare21Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare21Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare21Word1 {
    #[inline(always)]
    fn default() -> Type2Compare21Word1 {
        <crate::RegValueT<Type2Compare21Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare22Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare22Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare22Word0 = crate::RegValueT<Type2Compare22Word0_SPEC>;

impl Type2Compare22Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare22Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare22Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare22Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare22Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare22Word0 {
    #[inline(always)]
    fn default() -> Type2Compare22Word0 {
        <crate::RegValueT<Type2Compare22Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare22Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare22Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare22Word1 = crate::RegValueT<Type2Compare22Word1_SPEC>;

impl Type2Compare22Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare22Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare22Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare22Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare22Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare22Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare22Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare22Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare22Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare22Word1 {
    #[inline(always)]
    fn default() -> Type2Compare22Word1 {
        <crate::RegValueT<Type2Compare22Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare23Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare23Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare23Word0 = crate::RegValueT<Type2Compare23Word0_SPEC>;

impl Type2Compare23Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare23Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare23Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare23Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare23Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare23Word0 {
    #[inline(always)]
    fn default() -> Type2Compare23Word0 {
        <crate::RegValueT<Type2Compare23Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare23Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare23Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare23Word1 = crate::RegValueT<Type2Compare23Word1_SPEC>;

impl Type2Compare23Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare23Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare23Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare23Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare23Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare23Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare23Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare23Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare23Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare23Word1 {
    #[inline(always)]
    fn default() -> Type2Compare23Word1 {
        <crate::RegValueT<Type2Compare23Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare24Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare24Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare24Word0 = crate::RegValueT<Type2Compare24Word0_SPEC>;

impl Type2Compare24Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare24Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare24Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare24Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare24Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare24Word0 {
    #[inline(always)]
    fn default() -> Type2Compare24Word0 {
        <crate::RegValueT<Type2Compare24Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare24Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare24Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare24Word1 = crate::RegValueT<Type2Compare24Word1_SPEC>;

impl Type2Compare24Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare24Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare24Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare24Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare24Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare24Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare24Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare24Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare24Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare24Word1 {
    #[inline(always)]
    fn default() -> Type2Compare24Word1 {
        <crate::RegValueT<Type2Compare24Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare25Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare25Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare25Word0 = crate::RegValueT<Type2Compare25Word0_SPEC>;

impl Type2Compare25Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare25Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare25Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare25Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare25Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare25Word0 {
    #[inline(always)]
    fn default() -> Type2Compare25Word0 {
        <crate::RegValueT<Type2Compare25Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare25Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare25Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare25Word1 = crate::RegValueT<Type2Compare25Word1_SPEC>;

impl Type2Compare25Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare25Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare25Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare25Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare25Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare25Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare25Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare25Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare25Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare25Word1 {
    #[inline(always)]
    fn default() -> Type2Compare25Word1 {
        <crate::RegValueT<Type2Compare25Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare26Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare26Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare26Word0 = crate::RegValueT<Type2Compare26Word0_SPEC>;

impl Type2Compare26Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare26Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare26Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare26Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare26Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare26Word0 {
    #[inline(always)]
    fn default() -> Type2Compare26Word0 {
        <crate::RegValueT<Type2Compare26Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare26Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare26Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare26Word1 = crate::RegValueT<Type2Compare26Word1_SPEC>;

impl Type2Compare26Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare26Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare26Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare26Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare26Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare26Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare26Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare26Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare26Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare26Word1 {
    #[inline(always)]
    fn default() -> Type2Compare26Word1 {
        <crate::RegValueT<Type2Compare26Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare27Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare27Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare27Word0 = crate::RegValueT<Type2Compare27Word0_SPEC>;

impl Type2Compare27Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare27Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare27Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare27Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare27Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare27Word0 {
    #[inline(always)]
    fn default() -> Type2Compare27Word0 {
        <crate::RegValueT<Type2Compare27Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare27Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare27Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare27Word1 = crate::RegValueT<Type2Compare27Word1_SPEC>;

impl Type2Compare27Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare27Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare27Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare27Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare27Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare27Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare27Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare27Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare27Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare27Word1 {
    #[inline(always)]
    fn default() -> Type2Compare27Word1 {
        <crate::RegValueT<Type2Compare27Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare28Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare28Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare28Word0 = crate::RegValueT<Type2Compare28Word0_SPEC>;

impl Type2Compare28Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare28Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare28Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare28Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare28Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare28Word0 {
    #[inline(always)]
    fn default() -> Type2Compare28Word0 {
        <crate::RegValueT<Type2Compare28Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare28Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare28Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare28Word1 = crate::RegValueT<Type2Compare28Word1_SPEC>;

impl Type2Compare28Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare28Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare28Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare28Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare28Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare28Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare28Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare28Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare28Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare28Word1 {
    #[inline(always)]
    fn default() -> Type2Compare28Word1 {
        <crate::RegValueT<Type2Compare28Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare29Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare29Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare29Word0 = crate::RegValueT<Type2Compare29Word0_SPEC>;

impl Type2Compare29Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare29Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare29Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare29Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare29Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare29Word0 {
    #[inline(always)]
    fn default() -> Type2Compare29Word0 {
        <crate::RegValueT<Type2Compare29Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare29Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare29Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare29Word1 = crate::RegValueT<Type2Compare29Word1_SPEC>;

impl Type2Compare29Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare29Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare29Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare29Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare29Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare29Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare29Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare29Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare29Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare29Word1 {
    #[inline(always)]
    fn default() -> Type2Compare29Word1 {
        <crate::RegValueT<Type2Compare29Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare30Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare30Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare30Word0 = crate::RegValueT<Type2Compare30Word0_SPEC>;

impl Type2Compare30Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare30Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare30Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare30Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare30Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare30Word0 {
    #[inline(always)]
    fn default() -> Type2Compare30Word0 {
        <crate::RegValueT<Type2Compare30Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare30Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare30Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare30Word1 = crate::RegValueT<Type2Compare30Word1_SPEC>;

impl Type2Compare30Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare30Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare30Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare30Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare30Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare30Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare30Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare30Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare30Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare30Word1 {
    #[inline(always)]
    fn default() -> Type2Compare30Word1 {
        <crate::RegValueT<Type2Compare30Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare31Word0_SPEC;
impl crate::sealed::RegSpec for Type2Compare31Word0_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_0"]
pub type Type2Compare31Word0 = crate::RegValueT<Type2Compare31Word0_SPEC>;

impl Type2Compare31Word0 {
    #[doc = "These bits can be either a 2 byte mask field or an additional 2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[7:0\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[15:8\\] is compared against the byte in the received frame from the selected offset+1. \nIf bit 9 of the associated compare_word1 register is clear, these bits become a direct 2-byte mask for the 2-byte compare register in bits \\[31:16\\]."]
    #[inline(always)]
    pub fn mask_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare31Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare31Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "2 byte Compare Value. \nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_value_type2(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Type2Compare31Word0_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Type2Compare31Word0_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare31Word0 {
    #[inline(always)]
    fn default() -> Type2Compare31Word0 {
        <crate::RegValueT<Type2Compare31Word0_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Type2Compare31Word1_SPEC;
impl crate::sealed::RegSpec for Type2Compare31Word1_SPEC {
    type DataType = u32;
}

#[doc = "same as type2_compare_0_word_1"]
pub type Type2Compare31Word1 = crate::RegValueT<Type2Compare31Word1_SPEC>;

impl Type2Compare31Word1 {
    #[doc = "\'Offset value in bytes\'"]
    #[inline(always)]
    pub fn offset_value(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x7f,
        1,
        0,
        u8,
        u8,
        Type2Compare31Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x7f,
            1,
            0,
            u8,
            u8,
            Type2Compare31Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'Compare byte offset.\n00 : Offset from beginning of the frame.\n01 : Offset from byte after Ether Type.\n10 : Offset from byte following end of IP header.\n11 : Offset from byte following end of TCP/UDP header\'\n\nIf bit 9 of the associated compare_word1 register is set, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+2 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+3. \nIf bit 9 of the associated compare_word1 register is clear, then the byte stored in bits \\[23:16\\] is compared against the byte in the received frame from the selected offset+0 and the byte stored in bits \\[31:24\\] is compared against the byte in the received frame from the selected offset+1."]
    #[inline(always)]
    pub fn compare_offset(
        self,
    ) -> crate::common::RegisterField<
        7,
        0x3,
        1,
        0,
        u8,
        u8,
        Type2Compare31Word1_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            7,
            0x3,
            1,
            0,
            u8,
            u8,
            Type2Compare31Word1_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "\'This bit is used to control whether the compare register word_0 contains a 4-byte compare value, or a 2-byte compare value with a 2-byte mask value.\n1 - 4-byte compare value\n0 - 2-byte compare, 2-byte mask \'"]
    #[inline(always)]
    pub fn disable_mask(
        self,
    ) -> crate::common::RegisterFieldBool<9, 1, 0, Type2Compare31Word1_SPEC, crate::common::RW>
    {
        crate::common::RegisterFieldBool::<9,1,0,Type2Compare31Word1_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn rsvd_31_10(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Type2Compare31Word1_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Type2Compare31Word1_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Type2Compare31Word1 {
    #[inline(always)]
    fn default() -> Type2Compare31Word1 {
        <crate::RegValueT<Type2Compare31Word1_SPEC> as RegisterValue<_>>::new(0)
    }
}
