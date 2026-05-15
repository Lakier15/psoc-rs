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
// Generated from SVD 1.0, with svd2pac 0.7.0 on Fri, 15 May 2026 21:08:50 +0000

#![allow(clippy::identity_op)]
#![allow(clippy::module_inception)]
#![allow(clippy::derivable_impls)]
#[allow(unused_imports)]
use crate::common::sealed;
#[allow(unused_imports)]
use crate::common::*;
#[doc = r"CPU subsystem (CPUSS)"]
unsafe impl ::core::marker::Send for super::Cpuss {}
unsafe impl ::core::marker::Sync for super::Cpuss {}
impl super::Cpuss {
    #[allow(unused)]
    #[inline(always)]
    pub(crate) const fn _svd2pac_as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    #[doc = "Identity"]
    #[inline(always)]
    pub const fn identity(
        &self,
    ) -> &'static crate::common::Reg<self::Identity_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Identity_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(0usize),
            )
        }
    }

    #[doc = "CM4 status"]
    #[inline(always)]
    pub const fn cm4_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4usize),
            )
        }
    }

    #[doc = "CM4 clock control"]
    #[inline(always)]
    pub const fn cm4_clock_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4ClockCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4ClockCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8usize),
            )
        }
    }

    #[doc = "CM4 control"]
    #[inline(always)]
    pub const fn cm4_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(12usize),
            )
        }
    }

    #[doc = "CM4 interrupt 0 status"]
    #[inline(always)]
    pub const fn cm4_int0_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int0Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int0Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(256usize),
            )
        }
    }

    #[doc = "CM4 interrupt 1 status"]
    #[inline(always)]
    pub const fn cm4_int1_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int1Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int1Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(260usize),
            )
        }
    }

    #[doc = "CM4 interrupt 2 status"]
    #[inline(always)]
    pub const fn cm4_int2_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int2Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int2Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(264usize),
            )
        }
    }

    #[doc = "CM4 interrupt 3 status"]
    #[inline(always)]
    pub const fn cm4_int3_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int3Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int3Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(268usize),
            )
        }
    }

    #[doc = "CM4 interrupt 4 status"]
    #[inline(always)]
    pub const fn cm4_int4_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int4Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int4Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(272usize),
            )
        }
    }

    #[doc = "CM4 interrupt 5 status"]
    #[inline(always)]
    pub const fn cm4_int5_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int5Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int5Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(276usize),
            )
        }
    }

    #[doc = "CM4 interrupt 6 status"]
    #[inline(always)]
    pub const fn cm4_int6_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int6Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int6Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(280usize),
            )
        }
    }

    #[doc = "CM4 interrupt 7 status"]
    #[inline(always)]
    pub const fn cm4_int7_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4Int7Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm4Int7Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(284usize),
            )
        }
    }

    #[doc = "CM4 vector table base"]
    #[inline(always)]
    pub const fn cm4_vector_table_base(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4VectorTableBase_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4VectorTableBase_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(512usize),
            )
        }
    }

    #[doc = "CM4 NMI control"]
    #[inline(always)]
    pub const fn cm4_nmi_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm4NmiCtl_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x240usize))
        }
    }

    #[doc = "UDB power control"]
    #[inline(always)]
    pub const fn udb_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::UdbPwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UdbPwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(768usize),
            )
        }
    }

    #[doc = "UDB power control"]
    #[inline(always)]
    pub const fn udb_pwr_delay_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::UdbPwrDelayCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::UdbPwrDelayCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(772usize),
            )
        }
    }

    #[doc = "CM0+ control"]
    #[inline(always)]
    pub const fn cm0_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Ctl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0Ctl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4096usize),
            )
        }
    }

    #[doc = "CM0+ status"]
    #[inline(always)]
    pub const fn cm0_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4100usize),
            )
        }
    }

    #[doc = "CM0+ clock control"]
    #[inline(always)]
    pub const fn cm0_clock_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0ClockCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0ClockCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4104usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 0 status"]
    #[inline(always)]
    pub const fn cm0_int0_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int0Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int0Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4352usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 1 status"]
    #[inline(always)]
    pub const fn cm0_int1_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int1Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int1Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4356usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 2 status"]
    #[inline(always)]
    pub const fn cm0_int2_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int2Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int2Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4360usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 3 status"]
    #[inline(always)]
    pub const fn cm0_int3_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int3Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int3Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4364usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 4 status"]
    #[inline(always)]
    pub const fn cm0_int4_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int4Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int4Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4368usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 5 status"]
    #[inline(always)]
    pub const fn cm0_int5_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int5Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int5Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4372usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 6 status"]
    #[inline(always)]
    pub const fn cm0_int6_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int6Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int6Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4376usize),
            )
        }
    }

    #[doc = "CM0+ interrupt 7 status"]
    #[inline(always)]
    pub const fn cm0_int7_status(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Int7Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Cm0Int7Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4380usize),
            )
        }
    }

    #[doc = "CM0+ vector table base"]
    #[inline(always)]
    pub const fn cm0_vector_table_base(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0VectorTableBase_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0VectorTableBase_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4384usize),
            )
        }
    }

    #[doc = "CM0+ NMI control"]
    #[inline(always)]
    pub const fn cm0_nmi_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm0NmiCtl_SPEC, crate::common::RW>,
        4,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1140usize))
        }
    }

    #[doc = "CM4 power control"]
    #[inline(always)]
    pub const fn cm4_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4PwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4PwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4608usize),
            )
        }
    }

    #[doc = "CM4 power control"]
    #[inline(always)]
    pub const fn cm4_pwr_delay_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm4PwrDelayCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm4PwrDelayCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4612usize),
            )
        }
    }

    #[doc = "RAM 0 control"]
    #[inline(always)]
    pub const fn ram0_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::Ram0Ctl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ram0Ctl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4864usize),
            )
        }
    }

    #[doc = "RAM 0 status"]
    #[inline(always)]
    pub const fn ram0_status(
        &self,
    ) -> &'static crate::common::Reg<self::Ram0Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Ram0Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4868usize),
            )
        }
    }

    #[doc = "RAM 0 power control"]
    #[inline(always)]
    pub const fn ram0_pwr_macro_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Ram0PwrMacroCtl_SPEC, crate::common::RW>,
        16,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x1340usize))
        }
    }

    #[doc = "RAM 1 control"]
    #[inline(always)]
    pub const fn ram1_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::Ram1Ctl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ram1Ctl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(4992usize),
            )
        }
    }

    #[doc = "RAM 1 status"]
    #[inline(always)]
    pub const fn ram1_status(
        &self,
    ) -> &'static crate::common::Reg<self::Ram1Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Ram1Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(4996usize),
            )
        }
    }

    #[doc = "RAM 1 power control"]
    #[inline(always)]
    pub const fn ram1_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Ram1PwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ram1PwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5000usize),
            )
        }
    }

    #[doc = "RAM 2 control"]
    #[inline(always)]
    pub const fn ram2_ctl0(
        &self,
    ) -> &'static crate::common::Reg<self::Ram2Ctl0_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ram2Ctl0_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5024usize),
            )
        }
    }

    #[doc = "RAM 2 status"]
    #[inline(always)]
    pub const fn ram2_status(
        &self,
    ) -> &'static crate::common::Reg<self::Ram2Status_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::Ram2Status_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5028usize),
            )
        }
    }

    #[doc = "RAM 2 power control"]
    #[inline(always)]
    pub const fn ram2_pwr_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Ram2PwrCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Ram2PwrCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5032usize),
            )
        }
    }

    #[doc = "Power up delay used for all SRAM power domains"]
    #[inline(always)]
    pub const fn ram_pwr_delay_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::RamPwrDelayCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RamPwrDelayCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5056usize),
            )
        }
    }

    #[doc = "ROM control"]
    #[inline(always)]
    pub const fn rom_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::RomCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::RomCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5060usize),
            )
        }
    }

    #[doc = "ECC control"]
    #[inline(always)]
    pub const fn ecc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::EccCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::EccCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5064usize),
            )
        }
    }

    #[doc = "Product identifier and version (same as CoreSight RomTables)"]
    #[inline(always)]
    pub const fn product_id(
        &self,
    ) -> &'static crate::common::Reg<self::ProductId_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::ProductId_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5120usize),
            )
        }
    }

    #[doc = "Debug port status"]
    #[inline(always)]
    pub const fn dp_status(
        &self,
    ) -> &'static crate::common::Reg<self::DpStatus_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::DpStatus_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5136usize),
            )
        }
    }

    #[doc = "Access port control"]
    #[inline(always)]
    pub const fn ap_ctl(&self) -> &'static crate::common::Reg<self::ApCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::ApCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5140usize),
            )
        }
    }

    #[doc = "Buffer control"]
    #[inline(always)]
    pub const fn buff_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::BuffCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::BuffCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5376usize),
            )
        }
    }

    #[doc = "SysTick timer control"]
    #[inline(always)]
    pub const fn systick_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::SystickCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::SystickCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(5632usize),
            )
        }
    }

    #[doc = "Memory BIST status"]
    #[inline(always)]
    pub const fn mbist_stat(
        &self,
    ) -> &'static crate::common::Reg<self::MbistStat_SPEC, crate::common::R> {
        unsafe {
            crate::common::Reg::<self::MbistStat_SPEC, crate::common::R>::from_ptr(
                self._svd2pac_as_ptr().add(5892usize),
            )
        }
    }

    #[doc = "Calibration support set and read"]
    #[inline(always)]
    pub const fn cal_sup_set(
        &self,
    ) -> &'static crate::common::Reg<self::CalSupSet_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CalSupSet_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6144usize),
            )
        }
    }

    #[doc = "Calibration support clear and reset"]
    #[inline(always)]
    pub const fn cal_sup_clr(
        &self,
    ) -> &'static crate::common::Reg<self::CalSupClr_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::CalSupClr_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(6148usize),
            )
        }
    }

    #[doc = "CM0+ protection context control"]
    #[inline(always)]
    pub const fn cm0_pc_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0PcCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0PcCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8192usize),
            )
        }
    }

    #[doc = "CM0+ protection context 0 handler"]
    #[inline(always)]
    pub const fn cm0_pc0_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Pc0Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0Pc0Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8256usize),
            )
        }
    }

    #[doc = "CM0+ protection context 1 handler"]
    #[inline(always)]
    pub const fn cm0_pc1_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Pc1Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0Pc1Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8260usize),
            )
        }
    }

    #[doc = "CM0+ protection context 2 handler"]
    #[inline(always)]
    pub const fn cm0_pc2_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Pc2Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0Pc2Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8264usize),
            )
        }
    }

    #[doc = "CM0+ protection context 3 handler"]
    #[inline(always)]
    pub const fn cm0_pc3_handler(
        &self,
    ) -> &'static crate::common::Reg<self::Cm0Pc3Handler_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Cm0Pc3Handler_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8268usize),
            )
        }
    }

    #[doc = "Protection status"]
    #[inline(always)]
    pub const fn protection(
        &self,
    ) -> &'static crate::common::Reg<self::Protection_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::Protection_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8388usize),
            )
        }
    }

    #[doc = "ROM trim control"]
    #[inline(always)]
    pub const fn trim_rom_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrimRomCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrimRomCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8448usize),
            )
        }
    }

    #[doc = "RAM trim control"]
    #[inline(always)]
    pub const fn trim_ram_ctl(
        &self,
    ) -> &'static crate::common::Reg<self::TrimRamCtl_SPEC, crate::common::RW> {
        unsafe {
            crate::common::Reg::<self::TrimRamCtl_SPEC, crate::common::RW>::from_ptr(
                self._svd2pac_as_ptr().add(8452usize),
            )
        }
    }

    #[doc = "CM0+ system interrupt control"]
    #[inline(always)]
    pub const fn cm0_system_int_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm0SystemIntCtl_SPEC, crate::common::RW>,
        1023,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0x8000usize))
        }
    }

    #[doc = "CM4 system interrupt control"]
    #[inline(always)]
    pub const fn cm4_system_int_ctl(
        &self,
    ) -> &'static crate::common::ClusterRegisterArray<
        crate::common::Reg<self::Cm4SystemIntCtl_SPEC, crate::common::RW>,
        1023,
        0x4,
    > {
        unsafe {
            crate::common::ClusterRegisterArray::from_ptr(self._svd2pac_as_ptr().add(0xa000usize))
        }
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Identity_SPEC;
impl crate::sealed::RegSpec for Identity_SPEC {
    type DataType = u32;
}

#[doc = "Identity"]
pub type Identity = crate::RegValueT<Identity_SPEC>;

impl Identity {
    #[doc = "This field specifies the privileged setting (\'0\': user mode; \'1\': privileged mode) of the transfer that reads the register."]
    #[inline(always)]
    pub fn p(self) -> crate::common::RegisterFieldBool<0, 1, 0, Identity_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Identity_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "This field specifies the security setting (\'0\': secure mode; \'1\': non-secure mode) of the transfer that reads the register."]
    #[inline(always)]
    pub fn ns(self) -> crate::common::RegisterFieldBool<1, 1, 0, Identity_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Identity_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "This field specifies the protection context of the transfer that reads the register."]
    #[inline(always)]
    pub fn pc(
        self,
    ) -> crate::common::RegisterField<4, 0xf, 1, 0, u8, u8, Identity_SPEC, crate::common::R> {
        crate::common::RegisterField::<4,0xf,1,0,u8,u8,Identity_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "This field specifies the bus master identifier of the transfer that reads the register."]
    #[inline(always)]
    pub fn ms(
        self,
    ) -> crate::common::RegisterField<8, 0xf, 1, 0, u8, u8, Identity_SPEC, crate::common::R> {
        crate::common::RegisterField::<8,0xf,1,0,u8,u8,Identity_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Identity {
    #[inline(always)]
    fn default() -> Identity {
        <crate::RegValueT<Identity_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Status_SPEC;
impl crate::sealed::RegSpec for Cm4Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 status"]
pub type Cm4Status = crate::RegValueT<Cm4Status_SPEC>;

impl Cm4Status {
    #[doc = "Specifies if the CPU is in Active, Sleep or DeepSleep power mode:\n- Active power mode: SLEEPING is \'0\'.\n- Sleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'0\'.\n- DeepSleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'1\'."]
    #[inline(always)]
    pub fn sleeping(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm4Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cm4Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if the CPU is in Sleep or DeepSleep power mode. See SLEEPING field."]
    #[inline(always)]
    pub fn sleepdeep(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm4Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cm4Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "After a PWR_MODE change this flag indicates if the new power mode has taken effect or not. \nNote: this flag can also change as a result of  a change in debug power up req"]
    #[inline(always)]
    pub fn pwr_done(
        self,
    ) -> crate::common::RegisterFieldBool<4, 1, 0, Cm4Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<4, 1, 0, Cm4Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cm4Status {
    #[inline(always)]
    fn default() -> Cm4Status {
        <crate::RegValueT<Cm4Status_SPEC> as RegisterValue<_>>::new(19)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4ClockCtl_SPEC;
impl crate::sealed::RegSpec for Cm4ClockCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM4 clock control"]
pub type Cm4ClockCtl = crate::RegValueT<Cm4ClockCtl_SPEC>;

impl Cm4ClockCtl {
    #[doc = "Specifies the fast clock divider (from the high frequency clock \'clk_hf\' to the peripheral clock \'clk_fast\'). Integer division by (1+FAST_INT_DIV). Allows for integer divisions in the range \\[1, 256\\] (FAST_INT_DIV is in the range \\[0, 255\\]).\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
    #[inline(always)]
    pub fn fast_int_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Cm4ClockCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Cm4ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4ClockCtl {
    #[inline(always)]
    fn default() -> Cm4ClockCtl {
        <crate::RegValueT<Cm4ClockCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Ctl_SPEC;
impl crate::sealed::RegSpec for Cm4Ctl_SPEC {
    type DataType = u32;
}

#[doc = "CM4 control"]
pub type Cm4Ctl = crate::RegValueT<Cm4Ctl_SPEC>;

impl Cm4Ctl {
    #[doc = "CPU floating point unit (FPU) exception mask for the CPU\'s FPCSR.IOC \'invalid operation\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt. \n\nNote: the ARM architecture does NOT support FPU exceptions; i.e. there is no precise FPU exception handler. Instead, FPU conditions are captured in the CPU\'s FPCSR register and the conditions are provided as CPU interface signals. The interface signals are \'masked\' with the fields a provide by this register (CM7_0_CTL). The \'masked\' signals are reduced/OR-ed into a single CPU floating point interrupt signal. The associated CPU interrupt handler allows for imprecise handling of FPU exception conditions.\n\nNote: the CPU\'s FPCSR exception conditions are \'sticky\'. Typically, the CPU FPU interrupt handler will clear the exception condition(s) to \'0\'.\n\nNote: by default, the FPU exception masks are \'0\'. Therefore, FPU exception conditions will NOT activate the CPU\'s floating point interrupt."]
    #[inline(always)]
    pub fn ioc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<24, 1, 0, Cm4Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<24, 1, 0, Cm4Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU FPU exception mask for the CPU\'s FPCSR.DZC \'divide by zero\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt."]
    #[inline(always)]
    pub fn dzc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<25, 1, 0, Cm4Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<25, 1, 0, Cm4Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU FPU exception mask for the CPU\'s FPCSR.OFC \'overflow\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt."]
    #[inline(always)]
    pub fn ofc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<26, 1, 0, Cm4Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<26, 1, 0, Cm4Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU FPU exception mask for the CPU\'s FPCSR.UFC \'underflow\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt."]
    #[inline(always)]
    pub fn ufc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<27, 1, 0, Cm4Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<27, 1, 0, Cm4Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU FPU exception mask for the CPU\'s FPCSR.IXC \'inexact\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt.\n\nNote: the \'inexact\' condition is set as a result of rounding. Rounding may occur frequently and is typically not an error condition. To prevent frequent CPU FPU interrupts as a result of rounding, this field is typically set to \'0\'."]
    #[inline(always)]
    pub fn ixc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<28, 1, 0, Cm4Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<28, 1, 0, Cm4Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "CPU FPU exception mask for the CPU\'s FPCSR.IDC \'input denormalized\' exception condition:\n\'0\': The CPU\'s exception condition does NOT activate the CPU\'s floating point interrupt. \n\'1\': the CPU\'s exception condition activates the CPU\'s floating point interrupt. \n\nNote: if the CPU FPCSR.FZ field is set to \'1\', denormalized inputs are \'flushed to zero\'. Dependent on the FPU algorithm, this may or may not occur frequently. To prevent frequent CPU FPU interrupts as a result of denormalized inputs, this field may be set to \'0\'."]
    #[inline(always)]
    pub fn idc_mask(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31, 1, 0, Cm4Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cm4Ctl {
    #[inline(always)]
    fn default() -> Cm4Ctl {
        <crate::RegValueT<Cm4Ctl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int0Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int0Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 0 status"]
pub type Cm4Int0Status = crate::RegValueT<Cm4Int0Status_SPEC>;

impl Cm4Int0Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 0.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int0Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int0Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int0Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int0Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int0Status {
    #[inline(always)]
    fn default() -> Cm4Int0Status {
        <crate::RegValueT<Cm4Int0Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int1Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int1Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 1 status"]
pub type Cm4Int1Status = crate::RegValueT<Cm4Int1Status_SPEC>;

impl Cm4Int1Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 1.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int1Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int1Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int1Status {
    #[inline(always)]
    fn default() -> Cm4Int1Status {
        <crate::RegValueT<Cm4Int1Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int2Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int2Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 2 status"]
pub type Cm4Int2Status = crate::RegValueT<Cm4Int2Status_SPEC>;

impl Cm4Int2Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 2.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int2Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int2Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int2Status {
    #[inline(always)]
    fn default() -> Cm4Int2Status {
        <crate::RegValueT<Cm4Int2Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int3Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int3Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 3 status"]
pub type Cm4Int3Status = crate::RegValueT<Cm4Int3Status_SPEC>;

impl Cm4Int3Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 3.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int3Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int3Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int3Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int3Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int3Status {
    #[inline(always)]
    fn default() -> Cm4Int3Status {
        <crate::RegValueT<Cm4Int3Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int4Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int4Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 4 status"]
pub type Cm4Int4Status = crate::RegValueT<Cm4Int4Status_SPEC>;

impl Cm4Int4Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 4.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int4Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int4Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int4Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int4Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int4Status {
    #[inline(always)]
    fn default() -> Cm4Int4Status {
        <crate::RegValueT<Cm4Int4Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int5Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int5Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 5 status"]
pub type Cm4Int5Status = crate::RegValueT<Cm4Int5Status_SPEC>;

impl Cm4Int5Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 5.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int5Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int5Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int5Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int5Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int5Status {
    #[inline(always)]
    fn default() -> Cm4Int5Status {
        <crate::RegValueT<Cm4Int5Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int6Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int6Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 6 status"]
pub type Cm4Int6Status = crate::RegValueT<Cm4Int6Status_SPEC>;

impl Cm4Int6Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 6.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int6Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int6Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int6Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int6Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int6Status {
    #[inline(always)]
    fn default() -> Cm4Int6Status {
        <crate::RegValueT<Cm4Int6Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4Int7Status_SPEC;
impl crate::sealed::RegSpec for Cm4Int7Status_SPEC {
    type DataType = u32;
}

#[doc = "CM4 interrupt 7 status"]
pub type Cm4Int7Status = crate::RegValueT<Cm4Int7Status_SPEC>;

impl Cm4Int7Status {
    #[doc = "Lowest CM4 activated system interrupt index for CPU interrupt 7.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4Int7Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4Int7Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4Int7Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4Int7Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4Int7Status {
    #[inline(always)]
    fn default() -> Cm4Int7Status {
        <crate::RegValueT<Cm4Int7Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4VectorTableBase_SPEC;
impl crate::sealed::RegSpec for Cm4VectorTableBase_SPEC {
    type DataType = u32;
}

#[doc = "CM4 vector table base"]
pub type Cm4VectorTableBase = crate::RegValueT<Cm4VectorTableBase_SPEC>;

impl Cm4VectorTableBase {
    #[doc = "Address of CM4 vector table. This register is used for CM4 warm and cold boot purposes: the CM0+ CPU initializes the CM4_VECTOR_TABLE_BASE register and the CM4 boot code uses the register to initialize the CM4 internal VTOR register.\n\nNote: the CM4 vector table is at an address that is a 1024 B multiple."]
    #[inline(always)]
    pub fn addr22(
        self,
    ) -> crate::common::RegisterField<
        10,
        0x3fffff,
        1,
        0,
        u32,
        u32,
        Cm4VectorTableBase_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            10,
            0x3fffff,
            1,
            0,
            u32,
            u32,
            Cm4VectorTableBase_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm4VectorTableBase {
    #[inline(always)]
    fn default() -> Cm4VectorTableBase {
        <crate::RegValueT<Cm4VectorTableBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4NmiCtl_SPEC;
impl crate::sealed::RegSpec for Cm4NmiCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM4 NMI control"]
pub type Cm4NmiCtl = crate::RegValueT<Cm4NmiCtl_SPEC>;

impl Cm4NmiCtl {
    #[doc = "System interrupt select for CPU NMI. The reset value (\'1023\') ensures that the CPU NMI is NOT connected to any system interrupt after DeepSleep reset."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm4NmiCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm4NmiCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4NmiCtl {
    #[inline(always)]
    fn default() -> Cm4NmiCtl {
        <crate::RegValueT<Cm4NmiCtl_SPEC> as RegisterValue<_>>::new(1023)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UdbPwrCtl_SPEC;
impl crate::sealed::RegSpec for UdbPwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "UDB power control"]
pub type UdbPwrCtl = crate::RegValueT<UdbPwrCtl_SPEC>;

impl UdbPwrCtl {
    #[doc = "Set Power mode for UDBs"]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        udb_pwr_ctl::PwrMode,
        udb_pwr_ctl::PwrMode,
        UdbPwrCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            udb_pwr_ctl::PwrMode,
            udb_pwr_ctl::PwrMode,
            UdbPwrCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, UdbPwrCtl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,UdbPwrCtl_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for UdbPwrCtl {
    #[inline(always)]
    fn default() -> UdbPwrCtl {
        <crate::RegValueT<UdbPwrCtl_SPEC> as RegisterValue<_>>::new(4194631681)
    }
}
pub mod udb_pwr_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "See CM4_PWR_CTL"]
        pub const OFF: Self = Self::new(0);

        #[doc = "See CM4_PWR_CTL"]
        pub const RESET: Self = Self::new(1);

        #[doc = "See CM4_PWR_CTL"]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "See CM4_PWR_CTL"]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct UdbPwrDelayCtl_SPEC;
impl crate::sealed::RegSpec for UdbPwrDelayCtl_SPEC {
    type DataType = u32;
}

#[doc = "UDB power control"]
pub type UdbPwrDelayCtl = crate::RegValueT<UdbPwrDelayCtl_SPEC>;

impl UdbPwrDelayCtl {
    #[doc = "Number clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn up(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        UdbPwrDelayCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            UdbPwrDelayCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for UdbPwrDelayCtl {
    #[inline(always)]
    fn default() -> UdbPwrDelayCtl {
        <crate::RegValueT<UdbPwrDelayCtl_SPEC> as RegisterValue<_>>::new(300)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Ctl_SPEC;
impl crate::sealed::RegSpec for Cm0Ctl_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ control"]
pub type Cm0Ctl = crate::RegValueT<Cm0Ctl_SPEC>;

impl Cm0Ctl {
    #[doc = "Processor debug access control:\n\'0\': Access.\n\'1\': Stall access.\n\nThis field is used to stall/delay debug accesses. This is useful to protect execution of code that needs to be protected from debug accesses."]
    #[inline(always)]
    pub fn slv_stall(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm0Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cm0Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Processor enable:\n\'0\': Disabled. Processor clock is turned off and reset is activated. After SW clears this field to \'0\', HW automatically sets this field to \'1\'. This effectively results in a CM0+ reset, followed by a CM0+ warm boot.\n\'1\': Enabled.\nNote: The intent is that this bit is modified only through an external probe or by the CM4 while the CM0+ is in Sleep or DeepSleep power mode. If this field is cleared to \'0\' by the CM0+ itself, it should be done under controlled conditions (such that undesirable side effects can be prevented).\n\nNote: The CM0+ CPU has a AIRCR.SYSRESETREQ register field that allows the CM0+ to reset the complete device (ENABLED only disables/enables the CM0+), resulting in a warm boot. This CPU register field has similar \'built-in protection\' as this CM0_CTL register to prevent accidental system writes (the upper 16-bits of the register need to be written with a 0x05fa key value; see CPU user manual for more details)."]
    #[inline(always)]
    pub fn enabled(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm0Ctl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cm0Ctl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05.\n\nNote: Although the SW attribute for this field says \'\'R\', SW need to write the key 0x05fa in this field for this register write to happen. This is a built in protection provided to prevent accidental writes from SW."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cm0Ctl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cm0Ctl_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Ctl {
    #[inline(always)]
    fn default() -> Cm0Ctl {
        <crate::RegValueT<Cm0Ctl_SPEC> as RegisterValue<_>>::new(4194631682)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Status_SPEC;
impl crate::sealed::RegSpec for Cm0Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ status"]
pub type Cm0Status = crate::RegValueT<Cm0Status_SPEC>;

impl Cm0Status {
    #[doc = "Specifies if the CPU is in Active, Sleep or DeepSleep power mode:\n- Active power mode: SLEEPING is \'0\'.\n- Sleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'0\'.\n- DeepSleep power mode: SLEEPING is \'1\' and SLEEPDEEP is \'1\'."]
    #[inline(always)]
    pub fn sleeping(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Cm0Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, Cm0Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if the CPU is in Sleep or DeepSleep power mode. See SLEEPING field."]
    #[inline(always)]
    pub fn sleepdeep(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, Cm0Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, Cm0Status_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for Cm0Status {
    #[inline(always)]
    fn default() -> Cm0Status {
        <crate::RegValueT<Cm0Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0ClockCtl_SPEC;
impl crate::sealed::RegSpec for Cm0ClockCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ clock control"]
pub type Cm0ClockCtl = crate::RegValueT<Cm0ClockCtl_SPEC>;

impl Cm0ClockCtl {
    #[doc = "Specifies the slow clock divider (from the peripheral clock \'clk_peri\' to the slow clock \'clk_slow\'). Integer division by (1+SLOW_INT_DIV). Allows for integer divisions in the range \\[1, 256\\] (SLOW_INT_DIV is in the range \\[0, 255\\]).\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode."]
    #[inline(always)]
    pub fn slow_int_div(
        self,
    ) -> crate::common::RegisterField<8, 0xff, 1, 0, u8, u8, Cm0ClockCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<8,0xff,1,0,u8,u8,Cm0ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the peripheral clock divider (from the high frequency clock \'clk_hf\' to the peripheral clock \'clk_peri\'). Integer division by (1+PERI_INT_DIV). Allows for integer divisions in the range \\[1, 256\\] (PERI_INT_DIV is in the range \\[0, 255\\]).\n \nNote that this field is retained. However, the counter that is used to implement the division is not and will be initialized by HW to \'0\' when transitioning from DeepSleep to Active power mode.\n\nNote that Fperi <= Fperi_max. Fperi_max is likely to be smaller than Fhf_max. In other words, if Fhf = Fhf_max, PERI_INT_DIV should not be set to \'0\'."]
    #[inline(always)]
    pub fn peri_int_div(
        self,
    ) -> crate::common::RegisterField<24, 0xff, 1, 0, u8, u8, Cm0ClockCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0xff,1,0,u8,u8,Cm0ClockCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0ClockCtl {
    #[inline(always)]
    fn default() -> Cm0ClockCtl {
        <crate::RegValueT<Cm0ClockCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int0Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int0Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 0 status"]
pub type Cm0Int0Status = crate::RegValueT<Cm0Int0Status_SPEC>;

impl Cm0Int0Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 0.\n\nMultiple system interrupts can be mapped on the same CPU interrupt. The selected system interrupt is the system interrupt with the lowest system interrupt index that has an activated interrupt request at the time of the fetch (system_interrupts\\[SYSTEM_INT_IDX\\] is \'1\'). \n\nThe CPU interrupt handler SW can read SYSTEM_INT_IDX to determine the system interrupt that activated the handler."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int0Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int0Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Valid indication for SYSTEM_INT_IDX. When \'0\', no system interrupt for CPU interrupt 0 is valid/activated."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int0Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int0Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int0Status {
    #[inline(always)]
    fn default() -> Cm0Int0Status {
        <crate::RegValueT<Cm0Int0Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int1Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int1Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 1 status"]
pub type Cm0Int1Status = crate::RegValueT<Cm0Int1Status_SPEC>;

impl Cm0Int1Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 1.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int1Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int1Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int1Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int1Status {
    #[inline(always)]
    fn default() -> Cm0Int1Status {
        <crate::RegValueT<Cm0Int1Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int2Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int2Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 2 status"]
pub type Cm0Int2Status = crate::RegValueT<Cm0Int2Status_SPEC>;

impl Cm0Int2Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 2.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int2Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int2Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int2Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int2Status {
    #[inline(always)]
    fn default() -> Cm0Int2Status {
        <crate::RegValueT<Cm0Int2Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int3Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int3Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 3 status"]
pub type Cm0Int3Status = crate::RegValueT<Cm0Int3Status_SPEC>;

impl Cm0Int3Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 3.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int3Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int3Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int3Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int3Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int3Status {
    #[inline(always)]
    fn default() -> Cm0Int3Status {
        <crate::RegValueT<Cm0Int3Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int4Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int4Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 4 status"]
pub type Cm0Int4Status = crate::RegValueT<Cm0Int4Status_SPEC>;

impl Cm0Int4Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 4.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int4Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int4Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int4Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int4Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int4Status {
    #[inline(always)]
    fn default() -> Cm0Int4Status {
        <crate::RegValueT<Cm0Int4Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int5Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int5Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 5 status"]
pub type Cm0Int5Status = crate::RegValueT<Cm0Int5Status_SPEC>;

impl Cm0Int5Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 5.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int5Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int5Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int5Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int5Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int5Status {
    #[inline(always)]
    fn default() -> Cm0Int5Status {
        <crate::RegValueT<Cm0Int5Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int6Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int6Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 6 status"]
pub type Cm0Int6Status = crate::RegValueT<Cm0Int6Status_SPEC>;

impl Cm0Int6Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 6.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int6Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int6Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int6Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int6Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int6Status {
    #[inline(always)]
    fn default() -> Cm0Int6Status {
        <crate::RegValueT<Cm0Int6Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Int7Status_SPEC;
impl crate::sealed::RegSpec for Cm0Int7Status_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ interrupt 7 status"]
pub type Cm0Int7Status = crate::RegValueT<Cm0Int7Status_SPEC>;

impl Cm0Int7Status {
    #[doc = "Lowest CM0+ activated system interrupt index for CPU interrupt 7.\n\nSee description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0Int7Status_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0Int7Status_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "See description of CM0_INT0_STATUS."]
    #[inline(always)]
    pub fn system_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0Int7Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0Int7Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0Int7Status {
    #[inline(always)]
    fn default() -> Cm0Int7Status {
        <crate::RegValueT<Cm0Int7Status_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0VectorTableBase_SPEC;
impl crate::sealed::RegSpec for Cm0VectorTableBase_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ vector table base"]
pub type Cm0VectorTableBase = crate::RegValueT<Cm0VectorTableBase_SPEC>;

impl Cm0VectorTableBase {
    #[doc = "Address of CM0+ vector table. This register is used for CM0+ warm boot purposes: the CM0+ warm boot code uses the register to initialize the CM0+ internal VTOR register.\n\nNote: the CM0+ vector table is at an address that is a 256 B multiple."]
    #[inline(always)]
    pub fn addr24(
        self,
    ) -> crate::common::RegisterField<
        8,
        0xffffff,
        1,
        0,
        u32,
        u32,
        Cm0VectorTableBase_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            8,
            0xffffff,
            1,
            0,
            u32,
            u32,
            Cm0VectorTableBase_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0VectorTableBase {
    #[inline(always)]
    fn default() -> Cm0VectorTableBase {
        <crate::RegValueT<Cm0VectorTableBase_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0NmiCtl_SPEC;
impl crate::sealed::RegSpec for Cm0NmiCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ NMI control"]
pub type Cm0NmiCtl = crate::RegValueT<Cm0NmiCtl_SPEC>;

impl Cm0NmiCtl {
    #[doc = "System interrupt select for CPU NMI. The reset value (\'1023\') ensures that the CPU NMI is NOT connected to any system interrupt after DeepSleep reset."]
    #[inline(always)]
    pub fn system_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x3ff, 1, 0, u16, u16, Cm0NmiCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x3ff,1,0,u16,u16,Cm0NmiCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0NmiCtl {
    #[inline(always)]
    fn default() -> Cm0NmiCtl {
        <crate::RegValueT<Cm0NmiCtl_SPEC> as RegisterValue<_>>::new(1023)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4PwrCtl_SPEC;
impl crate::sealed::RegSpec for Cm4PwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM4 power control"]
pub type Cm4PwrCtl = crate::RegValueT<Cm4PwrCtl_SPEC>;

impl Cm4PwrCtl {
    #[doc = "Power mode."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        cm4_pwr_ctl::PwrMode,
        cm4_pwr_ctl::PwrMode,
        Cm4PwrCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            cm4_pwr_ctl::PwrMode,
            cm4_pwr_ctl::PwrMode,
            Cm4PwrCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05.\n\nNote: Although the SW attribute for this field says \'\'R\', SW need to write the key 0x05fa in this field for this register write to happen. This is a built in protection provided to prevent accidental writes from SW."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Cm4PwrCtl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Cm4PwrCtl_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4PwrCtl {
    #[inline(always)]
    fn default() -> Cm4PwrCtl {
        <crate::RegValueT<Cm4PwrCtl_SPEC> as RegisterValue<_>>::new(4194631681)
    }
}
pub mod cm4_pwr_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "Switch CM4 off\nPower off, clock off, isolate, reset and no retain."]
        pub const OFF: Self = Self::new(0);

        #[doc = "Reset CM4\nClock off, no isolated, no retain and reset.\n..."]
        pub const RESET: Self = Self::new(1);

        #[doc = "Put CM4 in Retained mode\nThis can only become effective if CM4 is in SleepDeep mode. Check PWR_DONE flag to see if CM4 RETAINED state has been reached.\nPower off, clock off, isolate, no reset and retain."]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "Switch CM4 on.\nPower on, clock on, no isolate, no reset and no retain."]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4PwrDelayCtl_SPEC;
impl crate::sealed::RegSpec for Cm4PwrDelayCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM4 power control"]
pub type Cm4PwrDelayCtl = crate::RegValueT<Cm4PwrDelayCtl_SPEC>;

impl Cm4PwrDelayCtl {
    #[doc = "Number clock cycles delay needed after power domain power up"]
    #[inline(always)]
    pub fn up(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        Cm4PwrDelayCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            Cm4PwrDelayCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm4PwrDelayCtl {
    #[inline(always)]
    fn default() -> Cm4PwrDelayCtl {
        <crate::RegValueT<Cm4PwrDelayCtl_SPEC> as RegisterValue<_>>::new(300)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram0Ctl0_SPEC;
impl crate::sealed::RegSpec for Ram0Ctl0_SPEC {
    type DataType = u32;
}

#[doc = "RAM 0 control"]
pub type Ram0Ctl0 = crate::RegValueT<Ram0Ctl0_SPEC>;

impl Ram0Ctl0 {
    #[doc = "Memory wait states for the slow clock domain (\'clk_slow\'). The number of wait states is expressed in \'clk_hf\' clock domain cycles."]
    #[inline(always)]
    pub fn slow_ws(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ram0Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,Ram0Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Memory wait states for the fast clock domain (\'clk_fast\'). The number of wait states is expressed in \'clk_hf\' clock domain cycles."]
    #[inline(always)]
    pub fn fast_ws(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ram0Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,Ram0Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable ECC checking:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Ram0Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,Ram0Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "HW ECC autocorrect functionality:\n\'0\': Disabled.\n\'1\': Enabled. HW automatically writes back SRAM with corrected data when a recoverable ECC error is detected."]
    #[inline(always)]
    pub fn ecc_auto_correct(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Ram0Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,Ram0Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Enable error injection for system SRAM 0.\nWhen \'1\', the parity (ECC_CTL.PARITY) is used when a full 32-bit write is done to the ECC_CTL.WORD_ADDR word address of system SRAM 0."]
    #[inline(always)]
    pub fn ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, Ram0Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,Ram0Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram0Ctl0 {
    #[inline(always)]
    fn default() -> Ram0Ctl0 {
        <crate::RegValueT<Ram0Ctl0_SPEC> as RegisterValue<_>>::new(196609)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram0Status_SPEC;
impl crate::sealed::RegSpec for Ram0Status_SPEC {
    type DataType = u32;
}

#[doc = "RAM 0 status"]
pub type Ram0Status = crate::RegValueT<Ram0Status_SPEC>;

impl Ram0Status {
    #[doc = "Write buffer empty. This information is used when entering DeepSleep power mode: WB_EMPTY must be \'1\' before a transition to system DeepSleep power mode.\n\'0\': Write buffer NOT empty.\n\'1\': Write buffer empty.\n\nNote: the SRAM controller write buffer is only used when ECC checking is enabled. (RAMi_CTL.ECC_EN is \'1\')."]
    #[inline(always)]
    pub fn wb_empty(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Ram0Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,Ram0Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram0Status {
    #[inline(always)]
    fn default() -> Ram0Status {
        <crate::RegValueT<Ram0Status_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram0PwrMacroCtl_SPEC;
impl crate::sealed::RegSpec for Ram0PwrMacroCtl_SPEC {
    type DataType = u32;
}

#[doc = "RAM 0 power control"]
pub type Ram0PwrMacroCtl = crate::RegValueT<Ram0PwrMacroCtl_SPEC>;

impl Ram0PwrMacroCtl {
    #[doc = "SRAM Power mode."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ram0_pwr_macro_ctl::PwrMode,
        ram0_pwr_macro_ctl::PwrMode,
        Ram0PwrMacroCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ram0_pwr_macro_ctl::PwrMode,
            ram0_pwr_macro_ctl::PwrMode,
            Ram0PwrMacroCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Register key (to prevent accidental writes).\n- Should be written with a 0x05fa key value for the write to take effect.\n- Always reads as 0xfa05.\n\nNote: Although the SW attribute for this field says \'\'R\', SW need to write the key 0x05fa in this field for this register write to happen. This is a built in protection provided to prevent accidental writes from SW."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<
        16,
        0xffff,
        1,
        0,
        u16,
        u16,
        Ram0PwrMacroCtl_SPEC,
        crate::common::R,
    > {
        crate::common::RegisterField::<
            16,
            0xffff,
            1,
            0,
            u16,
            u16,
            Ram0PwrMacroCtl_SPEC,
            crate::common::R,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Ram0PwrMacroCtl {
    #[inline(always)]
    fn default() -> Ram0PwrMacroCtl {
        <crate::RegValueT<Ram0PwrMacroCtl_SPEC> as RegisterValue<_>>::new(4194631683)
    }
}
pub mod ram0_pwr_macro_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "Turn OFF the SRAM. This will trun OFF both array and periphery power of the SRAM and SRAM memory contents are lost."]
        pub const OFF: Self = Self::new(0);

        #[doc = "undefined"]
        pub const RSVD: Self = Self::new(1);

        #[doc = "Keep SRAM in Retained mode. This will turn OFF the SRAM periphery power, but array power is ON to retain memory contents.\nThe SRAM contents will be retained in DeepSleep system power mode."]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "Enable SRAM for regular operation. \nThe SRAM contents will be retained in DeepSleep system power mode."]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram1Ctl0_SPEC;
impl crate::sealed::RegSpec for Ram1Ctl0_SPEC {
    type DataType = u32;
}

#[doc = "RAM 1 control"]
pub type Ram1Ctl0 = crate::RegValueT<Ram1Ctl0_SPEC>;

impl Ram1Ctl0 {
    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn slow_ws(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ram1Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,Ram1Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn fast_ws(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ram1Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,Ram1Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Ram1Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,Ram1Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn ecc_auto_correct(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Ram1Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,Ram1Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, Ram1Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,Ram1Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram1Ctl0 {
    #[inline(always)]
    fn default() -> Ram1Ctl0 {
        <crate::RegValueT<Ram1Ctl0_SPEC> as RegisterValue<_>>::new(196609)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram1Status_SPEC;
impl crate::sealed::RegSpec for Ram1Status_SPEC {
    type DataType = u32;
}

#[doc = "RAM 1 status"]
pub type Ram1Status = crate::RegValueT<Ram1Status_SPEC>;

impl Ram1Status {
    #[doc = "See RAM0_STATUS."]
    #[inline(always)]
    pub fn wb_empty(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Ram1Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,Ram1Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram1Status {
    #[inline(always)]
    fn default() -> Ram1Status {
        <crate::RegValueT<Ram1Status_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram1PwrCtl_SPEC;
impl crate::sealed::RegSpec for Ram1PwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "RAM 1 power control"]
pub type Ram1PwrCtl = crate::RegValueT<Ram1PwrCtl_SPEC>;

impl Ram1PwrCtl {
    #[doc = "Power mode."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ram1_pwr_ctl::PwrMode,
        ram1_pwr_ctl::PwrMode,
        Ram1PwrCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ram1_pwr_ctl::PwrMode,
            ram1_pwr_ctl::PwrMode,
            Ram1PwrCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "See RAM0_PWR_MACRO_CTL."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Ram1PwrCtl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Ram1PwrCtl_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram1PwrCtl {
    #[inline(always)]
    fn default() -> Ram1PwrCtl {
        <crate::RegValueT<Ram1PwrCtl_SPEC> as RegisterValue<_>>::new(4194631683)
    }
}
pub mod ram1_pwr_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "See RAM0_PWR_MACRO_CTL."]
        pub const OFF: Self = Self::new(0);

        #[doc = "undefined"]
        pub const RSVD: Self = Self::new(1);

        #[doc = "See RAM0_PWR_MACRO_CTL."]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "See RAM0_PWR_MACRO_CTL."]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram2Ctl0_SPEC;
impl crate::sealed::RegSpec for Ram2Ctl0_SPEC {
    type DataType = u32;
}

#[doc = "RAM 2 control"]
pub type Ram2Ctl0 = crate::RegValueT<Ram2Ctl0_SPEC>;

impl Ram2Ctl0 {
    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn slow_ws(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, Ram2Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,Ram2Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn fast_ws(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, Ram2Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,Ram2Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn ecc_en(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, Ram2Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16,1,0,Ram2Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn ecc_auto_correct(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, Ram2Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17,1,0,Ram2Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "See RAM0_CTL."]
    #[inline(always)]
    pub fn ecc_inj_en(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, Ram2Ctl0_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18,1,0,Ram2Ctl0_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram2Ctl0 {
    #[inline(always)]
    fn default() -> Ram2Ctl0 {
        <crate::RegValueT<Ram2Ctl0_SPEC> as RegisterValue<_>>::new(196609)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram2Status_SPEC;
impl crate::sealed::RegSpec for Ram2Status_SPEC {
    type DataType = u32;
}

#[doc = "RAM 2 status"]
pub type Ram2Status = crate::RegValueT<Ram2Status_SPEC>;

impl Ram2Status {
    #[doc = "See RAM0_STATUS."]
    #[inline(always)]
    pub fn wb_empty(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, Ram2Status_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0,1,0,Ram2Status_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram2Status {
    #[inline(always)]
    fn default() -> Ram2Status {
        <crate::RegValueT<Ram2Status_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram2PwrCtl_SPEC;
impl crate::sealed::RegSpec for Ram2PwrCtl_SPEC {
    type DataType = u32;
}

#[doc = "RAM 2 power control"]
pub type Ram2PwrCtl = crate::RegValueT<Ram2PwrCtl_SPEC>;

impl Ram2PwrCtl {
    #[doc = "Power mode."]
    #[inline(always)]
    pub fn pwr_mode(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3,
        1,
        0,
        ram2_pwr_ctl::PwrMode,
        ram2_pwr_ctl::PwrMode,
        Ram2PwrCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3,
            1,
            0,
            ram2_pwr_ctl::PwrMode,
            ram2_pwr_ctl::PwrMode,
            Ram2PwrCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "See RAM0_PWR_MACRO_CTL."]
    #[inline(always)]
    pub fn vectkeystat(
        self,
    ) -> crate::common::RegisterField<16, 0xffff, 1, 0, u16, u16, Ram2PwrCtl_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<16,0xffff,1,0,u16,u16,Ram2PwrCtl_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for Ram2PwrCtl {
    #[inline(always)]
    fn default() -> Ram2PwrCtl {
        <crate::RegValueT<Ram2PwrCtl_SPEC> as RegisterValue<_>>::new(4194631683)
    }
}
pub mod ram2_pwr_ctl {

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PwrMode_SPEC;
    pub type PwrMode = crate::EnumBitfieldStruct<u8, PwrMode_SPEC>;
    impl PwrMode {
        #[doc = "See RAM0_PWR_MACRO_CTL."]
        pub const OFF: Self = Self::new(0);

        #[doc = "undefined"]
        pub const RSVD: Self = Self::new(1);

        #[doc = "See RAM0_PWR_MACRO_CTL."]
        pub const RETAINED: Self = Self::new(2);

        #[doc = "See RAM0_PWR_MACRO_CTL."]
        pub const ENABLED: Self = Self::new(3);
    }
}
#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RamPwrDelayCtl_SPEC;
impl crate::sealed::RegSpec for RamPwrDelayCtl_SPEC {
    type DataType = u32;
}

#[doc = "Power up delay used for all SRAM power domains"]
pub type RamPwrDelayCtl = crate::RegValueT<RamPwrDelayCtl_SPEC>;

impl RamPwrDelayCtl {
    #[doc = "Number clock cycles (clk_slow) delay needed after power domain power up"]
    #[inline(always)]
    pub fn up(
        self,
    ) -> crate::common::RegisterField<
        0,
        0x3ff,
        1,
        0,
        u16,
        u16,
        RamPwrDelayCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0x3ff,
            1,
            0,
            u16,
            u16,
            RamPwrDelayCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for RamPwrDelayCtl {
    #[inline(always)]
    fn default() -> RamPwrDelayCtl {
        <crate::RegValueT<RamPwrDelayCtl_SPEC> as RegisterValue<_>>::new(150)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RomCtl_SPEC;
impl crate::sealed::RegSpec for RomCtl_SPEC {
    type DataType = u32;
}

#[doc = "ROM control"]
pub type RomCtl = crate::RegValueT<RomCtl_SPEC>;

impl RomCtl {
    #[doc = "Memory wait states for the slow clock domain (\'clk_slow\'). The number of wait states is expressed in \'clk_hf\' clock domain cycles.\n\nTiming paths to and from the memory have a (fixed) minimum duration  that always needs to be considered/met. The \'clk_hf\' clock domain frequency determines this field\'s value such that the timing paths minimum duration is met. \nROM_CTL.SLOW_WS = \'0\' when clk_hf <=100 MHz.\nROM_CTL.SLOW_WS = \'1\' when 100MHz < clk_hf <=clk_hf_max.\nNote: clk_hf_max depends on the target device. Refer datasheet."]
    #[inline(always)]
    pub fn slow_ws(
        self,
    ) -> crate::common::RegisterField<0, 0x3, 1, 0, u8, u8, RomCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0x3,1,0,u8,u8,RomCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Memory wait states for the fast clock domain (\'clk_fast\'). The number of wait states is expressed in \'clk_hf\' clock domain cycles.\nROM_CTL.FAST_WS = \'0\' when clk_hf <= clk_hf_max."]
    #[inline(always)]
    pub fn fast_ws(
        self,
    ) -> crate::common::RegisterField<8, 0x3, 1, 0, u8, u8, RomCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<8,0x3,1,0,u8,u8,RomCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for RomCtl {
    #[inline(always)]
    fn default() -> RomCtl {
        <crate::RegValueT<RomCtl_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EccCtl_SPEC;
impl crate::sealed::RegSpec for EccCtl_SPEC {
    type DataType = u32;
}

#[doc = "ECC control"]
pub type EccCtl = crate::RegValueT<EccCtl_SPEC>;

impl EccCtl {
    #[doc = "Specifies the word address where an error will be injected.\n- On a write transfer to this SRAM address and when the corresponding RAM0/RAM1/RAM2_CTL0.ECC_INJ_EN bit is \'1\', the parity (PARITY) is injected.\nThis field needs to be written with the offset address within the memory, divided by 4.\nFor example, if the RAM1 start address is 0x08010000, and an error is to be injected to address 0x08010040, then this field needs to configured to 0x000010."]
    #[inline(always)]
    pub fn word_addr(
        self,
    ) -> crate::common::RegisterField<0, 0x1ffffff, 1, 0, u32, u32, EccCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x1ffffff,1,0,u32,u32,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "ECC parity to use for ECC error injection at address WORD_ADDR."]
    #[inline(always)]
    pub fn parity(
        self,
    ) -> crate::common::RegisterField<25, 0x7f, 1, 0, u8, u8, EccCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<25,0x7f,1,0,u8,u8,EccCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for EccCtl {
    #[inline(always)]
    fn default() -> EccCtl {
        <crate::RegValueT<EccCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ProductId_SPEC;
impl crate::sealed::RegSpec for ProductId_SPEC {
    type DataType = u32;
}

#[doc = "Product identifier and version (same as CoreSight RomTables)"]
pub type ProductId = crate::RegValueT<ProductId_SPEC>;

impl ProductId {
    #[doc = "Family ID. Common ID for a product family."]
    #[inline(always)]
    pub fn family_id(
        self,
    ) -> crate::common::RegisterField<0, 0xfff, 1, 0, u16, u16, ProductId_SPEC, crate::common::R>
    {
        crate::common::RegisterField::<0,0xfff,1,0,u16,u16,ProductId_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Major Revision, starts with 1, increments with all layer tape-out (implemented with metal ECO-able  tie-off)"]
    #[inline(always)]
    pub fn major_rev(
        self,
    ) -> crate::common::RegisterField<16, 0xf, 1, 0, u8, u8, ProductId_SPEC, crate::common::R> {
        crate::common::RegisterField::<16,0xf,1,0,u8,u8,ProductId_SPEC,crate::common::R>::from_register(self,0)
    }

    #[doc = "Minor Revision, starts with 1, increments with metal layer only tape-out (implemented with metal ECO-able  tie-off)"]
    #[inline(always)]
    pub fn minor_rev(
        self,
    ) -> crate::common::RegisterField<20, 0xf, 1, 0, u8, u8, ProductId_SPEC, crate::common::R> {
        crate::common::RegisterField::<20,0xf,1,0,u8,u8,ProductId_SPEC,crate::common::R>::from_register(self,0)
    }
}
impl ::core::default::Default for ProductId {
    #[inline(always)]
    fn default() -> ProductId {
        <crate::RegValueT<ProductId_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DpStatus_SPEC;
impl crate::sealed::RegSpec for DpStatus_SPEC {
    type DataType = u32;
}

#[doc = "Debug port status"]
pub type DpStatus = crate::RegValueT<DpStatus_SPEC>;

impl DpStatus {
    #[doc = "Specifies if the SWJ debug port is connected; i.e. debug host interface is active:\n\'0\': Not connected/not active.\n\'1\': Connected/active."]
    #[inline(always)]
    pub fn swj_connected(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if SWJ debug is enabled, i.e. CDBGPWRUPACK is \'1\' and thus debug clocks are on:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn swj_debug_en(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Specifies if the JTAG or SWD interface is selected. This signal is valid when DP_CTL.PTM_SEL is \'0\' (SWJ mode selected) and SWJ_CONNECTED is \'1\' (SWJ is connected).\n\'0\': SWD selected.\n\'1\': JTAG selected."]
    #[inline(always)]
    pub fn swj_jtag_sel(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, DpStatus_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<2, 1, 0, DpStatus_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for DpStatus {
    #[inline(always)]
    fn default() -> DpStatus {
        <crate::RegValueT<DpStatus_SPEC> as RegisterValue<_>>::new(4)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ApCtl_SPEC;
impl crate::sealed::RegSpec for ApCtl_SPEC {
    type DataType = u32;
}

#[doc = "Access port control"]
pub type ApCtl = crate::RegValueT<ApCtl_SPEC>;

impl ApCtl {
    #[doc = "Enables the CM0 AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn cm0_enable(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enables the CM4 AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn cm4_enable(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<1, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Enables the system AP interface:\n\'0\': Disabled.\n\'1\': Enabled."]
    #[inline(always)]
    pub fn sys_enable(
        self,
    ) -> crate::common::RegisterFieldBool<2, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<2, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the CM0 AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when CM0_DISABLE is \'0\' and CM0_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm0_disable(
        self,
    ) -> crate::common::RegisterFieldBool<16, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<16, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the CM4 AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when CM4_DISABLE is \'0\' and CM4_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn cm4_disable(
        self,
    ) -> crate::common::RegisterFieldBool<17, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<17, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }

    #[doc = "Disables the system AP interface:\n\'0\': Enabled.\n\'1\': Disabled.\n\nTypically, this field is set by the Cypress boot code with information from eFUSE. The access port is only enabled when SYS_DISABLE is \'0\' and SYS_ENABLE is \'1\'."]
    #[inline(always)]
    pub fn sys_disable(
        self,
    ) -> crate::common::RegisterFieldBool<18, 1, 0, ApCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<18, 1, 0, ApCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for ApCtl {
    #[inline(always)]
    fn default() -> ApCtl {
        <crate::RegValueT<ApCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct BuffCtl_SPEC;
impl crate::sealed::RegSpec for BuffCtl_SPEC {
    type DataType = u32;
}

#[doc = "Buffer control"]
pub type BuffCtl = crate::RegValueT<BuffCtl_SPEC>;

impl BuffCtl {
    #[doc = "Specifies if write transfer can be buffered in the bus infrastructure bridges:\n\'0\': Write transfers are not buffered, independent of the transfer\'s bufferable attribute.\n\'1\': Write transfers can be buffered, if the transfer\'s bufferable attribute indicates that the transfer is a bufferable/posted write."]
    #[inline(always)]
    pub fn write_buff(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, BuffCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<0, 1, 0, BuffCtl_SPEC, crate::common::RW>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for BuffCtl {
    #[inline(always)]
    fn default() -> BuffCtl {
        <crate::RegValueT<BuffCtl_SPEC> as RegisterValue<_>>::new(1)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SystickCtl_SPEC;
impl crate::sealed::RegSpec for SystickCtl_SPEC {
    type DataType = u32;
}

#[doc = "SysTick timer control"]
pub type SystickCtl = crate::RegValueT<SystickCtl_SPEC>;

impl SystickCtl {
    #[doc = "Specifies the number of clock source cycles (minus 1) that make up 10 ms. E.g., for a 32,768 Hz reference clock, TENMS is 328 - 1 = 327."]
    #[inline(always)]
    pub fn tenms(
        self,
    ) -> crate::common::RegisterField<0, 0xffffff, 1, 0, u32, u32, SystickCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<
            0,
            0xffffff,
            1,
            0,
            u32,
            u32,
            SystickCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }

    #[doc = "Specifies an external clock source:\n\'0\': The low frequency clock \'clk_lf\' is selected. The precision of this clock depends on whether the low frequency clock source is a SRSS internal RC oscillator (imprecise) or a device external crystal oscillator (precise).\n\'1\': The internal main oscillator (IMO) clock \'clk_imo\' is selected. The MXS40 platform uses a fixed frequency IMO clock.\no \'2\': The external crystal oscillator (ECO) clock \'clk_eco\' is selected.\n\'3\': The SRSS \'clk_timer\' is selected (\'clk_timer\' is a divided/gated version of \'clk_hf\' or \'clk_imo\').\n\nNote: If NOREF is \'1\', the CLOCK_SOURCE value is NOT used.\nNote: It is SW\'s responsibility to provide the correct NOREF, SKEW and TENMS field values for the selected clock source."]
    #[inline(always)]
    pub fn clock_source(
        self,
    ) -> crate::common::RegisterField<24, 0x3, 1, 0, u8, u8, SystickCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<24,0x3,1,0,u8,u8,SystickCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies the precision of the clock source and if the TENMS field represents exactly 10 ms (clock source frequency is a multiple of 100 Hz). This affects the suitability of the SysTick timer as a SW real-time clock:\n\'0\': Precise.\n\'1\': Imprecise."]
    #[inline(always)]
    pub fn skew(
        self,
    ) -> crate::common::RegisterFieldBool<30, 1, 0, SystickCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<30,1,0,SystickCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Specifies if an external clock source is provided:\n\'0\': An external clock source is provided. \n\'1\': An external clock source is NOT provided and only the CPU internal clock can be used as SysTick timer clock source."]
    #[inline(always)]
    pub fn noref(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, SystickCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,SystickCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for SystickCtl {
    #[inline(always)]
    fn default() -> SystickCtl {
        <crate::RegValueT<SystickCtl_SPEC> as RegisterValue<_>>::new(1073742151)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MbistStat_SPEC;
impl crate::sealed::RegSpec for MbistStat_SPEC {
    type DataType = u32;
}

#[doc = "Memory BIST status"]
pub type MbistStat = crate::RegValueT<MbistStat_SPEC>;

impl MbistStat {
    #[doc = "Flag indicating the BIST run is done. Note that after starting a BIST run this flag must be set before a new run can be started. For the first BIST run this will be 0."]
    #[inline(always)]
    pub fn sfp_ready(
        self,
    ) -> crate::common::RegisterFieldBool<0, 1, 0, MbistStat_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<0, 1, 0, MbistStat_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }

    #[doc = "Report status of the BIST run, only valid if SFP_READY=1"]
    #[inline(always)]
    pub fn sfp_fail(
        self,
    ) -> crate::common::RegisterFieldBool<1, 1, 0, MbistStat_SPEC, crate::common::R> {
        crate::common::RegisterFieldBool::<1, 1, 0, MbistStat_SPEC, crate::common::R>::from_register(
            self, 0,
        )
    }
}
impl ::core::default::Default for MbistStat {
    #[inline(always)]
    fn default() -> MbistStat {
        <crate::RegValueT<MbistStat_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CalSupSet_SPEC;
impl crate::sealed::RegSpec for CalSupSet_SPEC {
    type DataType = u32;
}

#[doc = "Calibration support set and read"]
pub type CalSupSet = crate::RegValueT<CalSupSet_SPEC>;

impl CalSupSet {
    #[doc = "Read without side effect, write 1 to set"]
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
        CalSupSet_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CalSupSet_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CalSupSet {
    #[inline(always)]
    fn default() -> CalSupSet {
        <crate::RegValueT<CalSupSet_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CalSupClr_SPEC;
impl crate::sealed::RegSpec for CalSupClr_SPEC {
    type DataType = u32;
}

#[doc = "Calibration support clear and reset"]
pub type CalSupClr = crate::RegValueT<CalSupClr_SPEC>;

impl CalSupClr {
    #[doc = "Read side effect: when read all bits are cleared, write 1 to clear a specific bit \nNote: no exception for the debug host, it also causes the read side effect"]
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
        CalSupClr_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            CalSupClr_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for CalSupClr {
    #[inline(always)]
    fn default() -> CalSupClr {
        <crate::RegValueT<CalSupClr_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0PcCtl_SPEC;
impl crate::sealed::RegSpec for Cm0PcCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ protection context control"]
pub type Cm0PcCtl = crate::RegValueT<Cm0PcCtl_SPEC>;

impl Cm0PcCtl {
    #[doc = "Valid fields for the protection context handler CM0_PCi_HANDLER registers:\nBit 0: Valid field for CM0_PC0_HANDLER.\nBit 1: Valid field for CM0_PC1_HANDLER.\nBit 2: Valid field for CM0_PC2_HANDLER.\nBit 3: Valid field for CM0_PC3_HANDLER."]
    #[inline(always)]
    pub fn valid(
        self,
    ) -> crate::common::RegisterField<0, 0xf, 1, 0, u8, u8, Cm0PcCtl_SPEC, crate::common::RW> {
        crate::common::RegisterField::<0,0xf,1,0,u8,u8,Cm0PcCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0PcCtl {
    #[inline(always)]
    fn default() -> Cm0PcCtl {
        <crate::RegValueT<Cm0PcCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Pc0Handler_SPEC;
impl crate::sealed::RegSpec for Cm0Pc0Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ protection context 0 handler"]
pub type Cm0Pc0Handler = crate::RegValueT<Cm0Pc0Handler_SPEC>;

impl Cm0Pc0Handler {
    #[doc = "Address of the protection context 0 handler. This field is used to detect entry to Cypress \'trusted\' code through an exception/interrupt."]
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
        Cm0Pc0Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm0Pc0Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0Pc0Handler {
    #[inline(always)]
    fn default() -> Cm0Pc0Handler {
        <crate::RegValueT<Cm0Pc0Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Pc1Handler_SPEC;
impl crate::sealed::RegSpec for Cm0Pc1Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ protection context 1 handler"]
pub type Cm0Pc1Handler = crate::RegValueT<Cm0Pc1Handler_SPEC>;

impl Cm0Pc1Handler {
    #[doc = "Address of the protection context 1 handler."]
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
        Cm0Pc1Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm0Pc1Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0Pc1Handler {
    #[inline(always)]
    fn default() -> Cm0Pc1Handler {
        <crate::RegValueT<Cm0Pc1Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Pc2Handler_SPEC;
impl crate::sealed::RegSpec for Cm0Pc2Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ protection context 2 handler"]
pub type Cm0Pc2Handler = crate::RegValueT<Cm0Pc2Handler_SPEC>;

impl Cm0Pc2Handler {
    #[doc = "Address of the protection context 2 handler."]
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
        Cm0Pc2Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm0Pc2Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0Pc2Handler {
    #[inline(always)]
    fn default() -> Cm0Pc2Handler {
        <crate::RegValueT<Cm0Pc2Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0Pc3Handler_SPEC;
impl crate::sealed::RegSpec for Cm0Pc3Handler_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ protection context 3 handler"]
pub type Cm0Pc3Handler = crate::RegValueT<Cm0Pc3Handler_SPEC>;

impl Cm0Pc3Handler {
    #[doc = "Address of the protection context 3 handler."]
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
        Cm0Pc3Handler_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            Cm0Pc3Handler_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for Cm0Pc3Handler {
    #[inline(always)]
    fn default() -> Cm0Pc3Handler {
        <crate::RegValueT<Cm0Pc3Handler_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Protection_SPEC;
impl crate::sealed::RegSpec for Protection_SPEC {
    type DataType = u32;
}

#[doc = "Protection status"]
pub type Protection = crate::RegValueT<Protection_SPEC>;

impl Protection {
    #[doc = "Protection state:\n\'0\': UNKNOWN.\n\'1\': VIRGIN.\n\'2\': NORMAL.\n\'3\': SECURE.\n\'4\': DEAD.\n\nThe following state transitions are allowed (and enforced by HW):\n- UNKNOWN => VIRGIN/NORMAL/SECURE/DEAD\n- NORMAL => DEAD\n- SECURE => DEAD\nAn attempt to make a NOT allowed state transition will NOT affect this register field."]
    #[inline(always)]
    pub fn state(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Protection_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,Protection_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Protection {
    #[inline(always)]
    fn default() -> Protection {
        <crate::RegValueT<Protection_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrimRomCtl_SPEC;
impl crate::sealed::RegSpec for TrimRomCtl_SPEC {
    type DataType = u32;
}

#[doc = "ROM trim control"]
pub type TrimRomCtl = crate::RegValueT<TrimRomCtl_SPEC>;

impl TrimRomCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn trim(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TrimRomCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrimRomCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrimRomCtl {
    #[inline(always)]
    fn default() -> TrimRomCtl {
        <crate::RegValueT<TrimRomCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct TrimRamCtl_SPEC;
impl crate::sealed::RegSpec for TrimRamCtl_SPEC {
    type DataType = u32;
}

#[doc = "RAM trim control"]
pub type TrimRamCtl = crate::RegValueT<TrimRamCtl_SPEC>;

impl TrimRamCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn trim(
        self,
    ) -> crate::common::RegisterField<
        0,
        0xffffffff,
        1,
        0,
        u32,
        u32,
        TrimRamCtl_SPEC,
        crate::common::RW,
    > {
        crate::common::RegisterField::<
            0,
            0xffffffff,
            1,
            0,
            u32,
            u32,
            TrimRamCtl_SPEC,
            crate::common::RW,
        >::from_register(self, 0)
    }
}
impl ::core::default::Default for TrimRamCtl {
    #[inline(always)]
    fn default() -> TrimRamCtl {
        <crate::RegValueT<TrimRamCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm0SystemIntCtl_SPEC;
impl crate::sealed::RegSpec for Cm0SystemIntCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM0+ system interrupt control"]
pub type Cm0SystemIntCtl = crate::RegValueT<Cm0SystemIntCtl_SPEC>;

impl Cm0SystemIntCtl {
    #[doc = "CPU interrupt index (legal range \\[0, 7\\]). This field specifies to which CPU interrupt the system interrupt is mapped. E.g., if CPU_INT_IDX is \'6\', the system interrupt is mapped to CPU interrupt \'6\'.\n\nNote: it is possible to map multiple system interrupts to the same CPU interrupt. It is advised to assign different priorities to the CPU interrupts and to assign system interrupts to CPU interrupts accordingly."]
    #[inline(always)]
    pub fn cpu_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Cm0SystemIntCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,Cm0SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "Interrupt enable:\n\'0\': Disabled. The system interrupt will NOT be mapped to any CPU interrupt.\n\'1\': Enabled. The system interrupt is mapped on CPU interrupt CPU_INT_IDX.\n\nNote: the CPUs have dedicated XXX_SYSTEM_INT_CTL registers. In other words, the CPUs can use different CPU interrupts for the same system interrupt. However, typically only one of the CPUs will have the ENABLED field of a specific system interrupt set to \'1\'."]
    #[inline(always)]
    pub fn cpu_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm0SystemIntCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,Cm0SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm0SystemIntCtl {
    #[inline(always)]
    fn default() -> Cm0SystemIntCtl {
        <crate::RegValueT<Cm0SystemIntCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}

#[doc(hidden)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cm4SystemIntCtl_SPEC;
impl crate::sealed::RegSpec for Cm4SystemIntCtl_SPEC {
    type DataType = u32;
}

#[doc = "CM4 system interrupt control"]
pub type Cm4SystemIntCtl = crate::RegValueT<Cm4SystemIntCtl_SPEC>;

impl Cm4SystemIntCtl {
    #[doc = "N/A"]
    #[inline(always)]
    pub fn cpu_int_idx(
        self,
    ) -> crate::common::RegisterField<0, 0x7, 1, 0, u8, u8, Cm4SystemIntCtl_SPEC, crate::common::RW>
    {
        crate::common::RegisterField::<0,0x7,1,0,u8,u8,Cm4SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }

    #[doc = "N/A"]
    #[inline(always)]
    pub fn cpu_int_valid(
        self,
    ) -> crate::common::RegisterFieldBool<31, 1, 0, Cm4SystemIntCtl_SPEC, crate::common::RW> {
        crate::common::RegisterFieldBool::<31,1,0,Cm4SystemIntCtl_SPEC,crate::common::RW>::from_register(self,0)
    }
}
impl ::core::default::Default for Cm4SystemIntCtl {
    #[inline(always)]
    fn default() -> Cm4SystemIntCtl {
        <crate::RegValueT<Cm4SystemIntCtl_SPEC> as RegisterValue<_>>::new(0)
    }
}
