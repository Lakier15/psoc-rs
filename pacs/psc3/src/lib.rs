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
#![no_std]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![doc = "PSC3"]
pub mod common;
pub use common::*;

#[cfg(feature = "backup")]
pub mod backup;
#[cfg(feature = "canfd0")]
pub mod canfd;
#[cfg(feature = "cpuss")]
pub mod cpuss;
#[cfg(feature = "cpuss_ppu")]
pub mod cpuss_ppu;
#[cfg(feature = "cpuss_sl_ctl")]
pub mod cpuss_sl_ctl;
#[cfg(feature = "cryptolite")]
pub mod cryptolite;
#[cfg(feature = "debug600")]
pub mod debug600;
#[cfg(feature = "dw0")]
pub mod dw;
#[cfg(feature = "efuse")]
pub mod efuse;
#[cfg(feature = "fault")]
pub mod fault;
#[cfg(feature = "flashc")]
pub mod flashc;
#[cfg(feature = "gpio")]
pub mod gpio;
#[cfg(feature = "hppass")]
pub mod hppass;
#[cfg(feature = "hsiom")]
pub mod hsiom;
#[cfg(feature = "icache0")]
pub mod icache;
#[cfg(feature = "ipc")]
pub mod ipc;
#[cfg(feature = "lpcomp")]
pub mod lpcomp;
#[cfg(feature = "ms_ctl_2_1")]
pub mod ms_ctl_2_1;
#[cfg(feature = "mxcm33")]
pub mod mxcm33;
#[cfg(feature = "mxcordic_1_0")]
pub mod mxcordic_1_0;
#[cfg(feature = "peri")]
pub mod peri;
#[cfg(feature = "peri_pclk")]
pub mod peri_pclk;
#[cfg(feature = "ppc")]
pub mod ppc;
#[cfg(feature = "promc")]
pub mod promc;
#[cfg(feature = "pwrmode")]
pub mod pwrmode;
#[cfg(feature = "ramc0")]
pub mod ramc;
#[cfg(feature = "ramc_ppu0")]
pub mod ramc_ppu;
#[cfg(feature = "scb0")]
pub mod scb;
#[cfg(feature = "smartio")]
pub mod smartio;
#[cfg(feature = "srss")]
pub mod srss;
#[cfg(feature = "tcpwm0")]
pub mod tcpwm;

#[cfg(feature = "peri")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Peri {
    ptr: *mut u8,
}
#[cfg(feature = "peri")]
pub const PERI: self::Peri = self::Peri {
    ptr: 0x42000000u32 as _,
};
#[cfg(feature = "ppc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppc {
    ptr: *mut u8,
}
#[cfg(feature = "ppc")]
pub const PPC: self::Ppc = self::Ppc {
    ptr: 0x42020000u32 as _,
};
#[cfg(feature = "peri_pclk")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PeriPclk {
    ptr: *mut u8,
}
#[cfg(feature = "peri_pclk")]
pub const PERI_PCLK: self::PeriPclk = self::PeriPclk {
    ptr: 0x42040000u32 as _,
};
#[cfg(feature = "ramc_ppu0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RamcPpu {
    ptr: *mut u8,
}
#[cfg(feature = "ramc_ppu0")]
pub const RAMC_PPU0: self::RamcPpu = self::RamcPpu {
    ptr: 0x42100000u32 as _,
};
#[cfg(feature = "icache0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Icache {
    ptr: *mut u8,
}
#[cfg(feature = "icache0")]
pub const ICACHE0: self::Icache = self::Icache {
    ptr: 0x42103000u32 as _,
};
#[cfg(feature = "cpuss_ppu")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CpussPpu {
    ptr: *mut u8,
}
#[cfg(feature = "cpuss_ppu")]
pub const CPUSS_PPU: self::CpussPpu = self::CpussPpu {
    ptr: 0x42105000u32 as _,
};
#[cfg(feature = "ramc0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ramc {
    ptr: *mut u8,
}
#[cfg(feature = "ramc0")]
pub const RAMC0: self::Ramc = self::Ramc {
    ptr: 0x42110000u32 as _,
};
#[cfg(feature = "promc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Promc {
    ptr: *mut u8,
}
#[cfg(feature = "promc")]
pub const PROMC: self::Promc = self::Promc {
    ptr: 0x42140000u32 as _,
};
#[cfg(feature = "flashc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flashc {
    ptr: *mut u8,
}
#[cfg(feature = "flashc")]
pub const FLASHC: self::Flashc = self::Flashc {
    ptr: 0x42150000u32 as _,
};
#[cfg(feature = "mxcm33")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mxcm33 {
    ptr: *mut u8,
}
#[cfg(feature = "mxcm33")]
pub const MXCM33: self::Mxcm33 = self::Mxcm33 {
    ptr: 0x42160000u32 as _,
};
#[cfg(feature = "dw0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dw {
    ptr: *mut u8,
}
#[cfg(feature = "dw0")]
pub const DW0: self::Dw = self::Dw {
    ptr: 0x42180000u32 as _,
};
#[cfg(feature = "dw1")]
pub const DW1: self::Dw = self::Dw {
    ptr: 0x42190000u32 as _,
};
#[cfg(feature = "cpuss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cpuss {
    ptr: *mut u8,
}
#[cfg(feature = "cpuss")]
pub const CPUSS: self::Cpuss = self::Cpuss {
    ptr: 0x421c0000u32 as _,
};
#[cfg(feature = "ms_ctl_2_1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MsCtl21 {
    ptr: *mut u8,
}
#[cfg(feature = "ms_ctl_2_1")]
pub const MS_CTL_2_1: self::MsCtl21 = self::MsCtl21 {
    ptr: 0x421c4000u32 as _,
};
#[cfg(feature = "cpuss_sl_ctl")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CpussSlCtl {
    ptr: *mut u8,
}
#[cfg(feature = "cpuss_sl_ctl")]
pub const CPUSS_SL_CTL: self::CpussSlCtl = self::CpussSlCtl {
    ptr: 0x421c8000u32 as _,
};
#[cfg(feature = "ipc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ipc {
    ptr: *mut u8,
}
#[cfg(feature = "ipc")]
pub const IPC: self::Ipc = self::Ipc {
    ptr: 0x421d0000u32 as _,
};
#[cfg(feature = "fault")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fault {
    ptr: *mut u8,
}
#[cfg(feature = "fault")]
pub const FAULT: self::Fault = self::Fault {
    ptr: 0x421e0000u32 as _,
};
#[cfg(feature = "srss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Srss {
    ptr: *mut u8,
}
#[cfg(feature = "srss")]
pub const SRSS: self::Srss = self::Srss {
    ptr: 0x42200000u32 as _,
};
#[cfg(feature = "pwrmode")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwrmode {
    ptr: *mut u8,
}
#[cfg(feature = "pwrmode")]
pub const PWRMODE: self::Pwrmode = self::Pwrmode {
    ptr: 0x42210000u32 as _,
};
#[cfg(feature = "backup")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Backup {
    ptr: *mut u8,
}
#[cfg(feature = "backup")]
pub const BACKUP: self::Backup = self::Backup {
    ptr: 0x42220000u32 as _,
};
#[cfg(feature = "cryptolite")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cryptolite {
    ptr: *mut u8,
}
#[cfg(feature = "cryptolite")]
pub const CRYPTOLITE: self::Cryptolite = self::Cryptolite {
    ptr: 0x42230000u32 as _,
};
#[cfg(feature = "mxcordic_1_0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mxcordic10 {
    ptr: *mut u8,
}
#[cfg(feature = "mxcordic_1_0")]
pub const MXCORDIC_1_0: self::Mxcordic10 = self::Mxcordic10 {
    ptr: 0x42240000u32 as _,
};
#[cfg(feature = "debug600")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Debug600 {
    ptr: *mut u8,
}
#[cfg(feature = "debug600")]
pub const DEBUG600: self::Debug600 = self::Debug600 {
    ptr: 0x42250000u32 as _,
};
#[cfg(feature = "hsiom")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hsiom {
    ptr: *mut u8,
}
#[cfg(feature = "hsiom")]
pub const HSIOM: self::Hsiom = self::Hsiom {
    ptr: 0x42400000u32 as _,
};
#[cfg(feature = "gpio")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
#[cfg(feature = "gpio")]
pub const GPIO: self::Gpio = self::Gpio {
    ptr: 0x42410000u32 as _,
};
#[cfg(feature = "smartio")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smartio {
    ptr: *mut u8,
}
#[cfg(feature = "smartio")]
pub const SMARTIO: self::Smartio = self::Smartio {
    ptr: 0x42420000u32 as _,
};
#[cfg(feature = "lpcomp")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lpcomp {
    ptr: *mut u8,
}
#[cfg(feature = "lpcomp")]
pub const LPCOMP: self::Lpcomp = self::Lpcomp {
    ptr: 0x42430000u32 as _,
};
#[cfg(feature = "efuse")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Efuse {
    ptr: *mut u8,
}
#[cfg(feature = "efuse")]
pub const EFUSE: self::Efuse = self::Efuse {
    ptr: 0x42610000u32 as _,
};
#[cfg(feature = "canfd0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Canfd {
    ptr: *mut u8,
}
#[cfg(feature = "canfd0")]
pub const CANFD0: self::Canfd = self::Canfd {
    ptr: 0x42800000u32 as _,
};
#[cfg(feature = "scb0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scb {
    ptr: *mut u8,
}
#[cfg(feature = "scb0")]
pub const SCB0: self::Scb = self::Scb {
    ptr: 0x42820000u32 as _,
};
#[cfg(feature = "scb1")]
pub const SCB1: self::Scb = self::Scb {
    ptr: 0x42840000u32 as _,
};
#[cfg(feature = "scb2")]
pub const SCB2: self::Scb = self::Scb {
    ptr: 0x42850000u32 as _,
};
#[cfg(feature = "scb3")]
pub const SCB3: self::Scb = self::Scb {
    ptr: 0x42860000u32 as _,
};
#[cfg(feature = "scb4")]
pub const SCB4: self::Scb = self::Scb {
    ptr: 0x42870000u32 as _,
};
#[cfg(feature = "scb5")]
pub const SCB5: self::Scb = self::Scb {
    ptr: 0x42c00000u32 as _,
};
#[cfg(feature = "tcpwm0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tcpwm {
    ptr: *mut u8,
}
#[cfg(feature = "tcpwm0")]
pub const TCPWM0: self::Tcpwm = self::Tcpwm {
    ptr: 0x42a00000u32 as _,
};
#[cfg(feature = "hppass")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hppass {
    ptr: *mut u8,
}
#[cfg(feature = "hppass")]
pub const HPPASS: self::Hppass = self::Hppass {
    ptr: 0x42b00000u32 as _,
};

pub use cortex_m::peripheral::Peripherals as CorePeripherals;
pub use cortex_m::peripheral::{CBP, CPUID, DCB, DWT, FPB, FPU, ITM, MPU, NVIC, SCB, SYST, TPIU};
#[doc = "Number available in the NVIC for configuring priority"]
pub const NVIC_PRIO_BITS: u8 = 3;
#[doc(hidden)]
pub union Vector {
    _handler: unsafe extern "C" fn(),
    _reserved: u32,
}
#[cfg(feature = "rt")]
pub use self::Interrupt as interrupt;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
#[cfg(feature = "rt")]
pub mod interrupt_handlers {
    extern "C" {
        pub fn IOSS_INTERRUPTS_GPIO_0();
        pub fn IOSS_INTERRUPTS_GPIO_1();
        pub fn IOSS_INTERRUPTS_GPIO_2();
        pub fn IOSS_INTERRUPTS_GPIO_3();
        pub fn IOSS_INTERRUPTS_GPIO_4();
        pub fn IOSS_INTERRUPTS_GPIO_5();
        pub fn IOSS_INTERRUPTS_GPIO_6();
        pub fn IOSS_INTERRUPTS_GPIO_7();
        pub fn IOSS_INTERRUPTS_GPIO_8();
        pub fn IOSS_INTERRUPTS_GPIO_9();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_0();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_1();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_2();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_3();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_4();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_5();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_6();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_7();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_8();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_9();
        pub fn IOSS_INTERRUPT_VDD();
        pub fn IOSS_INTERRUPT_GPIO();
        pub fn IOSS_INTERRUPT_SEC_GPIO();
        pub fn SCB_0_INTERRUPT();
        pub fn SRSS_INTERRUPT_MCWDT_0();
        pub fn SRSS_INTERRUPT_BACKUP();
        pub fn CPUSS_INTERRUPTS_IPC_DPSLP_0();
        pub fn CPUSS_INTERRUPTS_IPC_DPSLP_1();
        pub fn SRSS_INTERRUPT_WDT();
        pub fn LPCOMP_INTERRUPT();
        pub fn SRSS_INTERRUPT();
        pub fn SCB_1_INTERRUPT();
        pub fn SCB_2_INTERRUPT();
        pub fn SCB_3_INTERRUPT();
        pub fn SCB_4_INTERRUPT();
        pub fn SCB_5_INTERRUPT();
        pub fn CPUSS_INTERRUPT_FM_CBUS();
        pub fn CPUSS_INTERRUPTS_DW0_0();
        pub fn CPUSS_INTERRUPTS_DW0_1();
        pub fn CPUSS_INTERRUPTS_DW0_2();
        pub fn CPUSS_INTERRUPTS_DW0_3();
        pub fn CPUSS_INTERRUPTS_DW0_4();
        pub fn CPUSS_INTERRUPTS_DW0_5();
        pub fn CPUSS_INTERRUPTS_DW0_6();
        pub fn CPUSS_INTERRUPTS_DW0_7();
        pub fn CPUSS_INTERRUPTS_DW0_8();
        pub fn CPUSS_INTERRUPTS_DW0_9();
        pub fn CPUSS_INTERRUPTS_DW0_10();
        pub fn CPUSS_INTERRUPTS_DW0_11();
        pub fn CPUSS_INTERRUPTS_DW0_12();
        pub fn CPUSS_INTERRUPTS_DW0_13();
        pub fn CPUSS_INTERRUPTS_DW0_14();
        pub fn CPUSS_INTERRUPTS_DW0_15();
        pub fn CPUSS_INTERRUPTS_DW1_0();
        pub fn CPUSS_INTERRUPTS_DW1_1();
        pub fn CPUSS_INTERRUPTS_DW1_2();
        pub fn CPUSS_INTERRUPTS_DW1_3();
        pub fn CPUSS_INTERRUPTS_DW1_4();
        pub fn CPUSS_INTERRUPTS_DW1_5();
        pub fn CPUSS_INTERRUPTS_DW1_6();
        pub fn CPUSS_INTERRUPTS_DW1_7();
        pub fn CPUSS_INTERRUPTS_DW1_8();
        pub fn CPUSS_INTERRUPTS_DW1_9();
        pub fn CPUSS_INTERRUPTS_DW1_10();
        pub fn CPUSS_INTERRUPTS_DW1_11();
        pub fn CPUSS_INTERRUPTS_DW1_12();
        pub fn CPUSS_INTERRUPTS_DW1_13();
        pub fn CPUSS_INTERRUPTS_DW1_14();
        pub fn CPUSS_INTERRUPTS_DW1_15();
        pub fn CPUSS_INTERRUPT_PPU_SRAMC0();
        pub fn CPUSS_INTERRUPT_CM33_0_FP();
        pub fn CPUSS_INTERRUPTS_CM33_0_CTI_0();
        pub fn CPUSS_INTERRUPTS_CM33_0_CTI_1();
        pub fn CPUSS_INTERRUPTS_FAULT_0();
        pub fn CPUSS_INTERRUPT_PPU_CPUSS();
        pub fn CPUSS_INTERRUPT_MSC();
        pub fn TCPWM_0_INTERRUPTS_0();
        pub fn TCPWM_0_INTERRUPTS_1();
        pub fn TCPWM_0_INTERRUPTS_2();
        pub fn TCPWM_0_INTERRUPTS_3();
        pub fn TCPWM_0_INTERRUPTS_256();
        pub fn TCPWM_0_INTERRUPTS_257();
        pub fn TCPWM_0_INTERRUPTS_258();
        pub fn TCPWM_0_INTERRUPTS_259();
        pub fn TCPWM_0_INTERRUPTS_260();
        pub fn TCPWM_0_INTERRUPTS_261();
        pub fn TCPWM_0_INTERRUPTS_262();
        pub fn TCPWM_0_INTERRUPTS_263();
        pub fn TCPWM_0_INTERRUPTS_512();
        pub fn TCPWM_0_INTERRUPTS_513();
        pub fn TCPWM_0_INTERRUPTS_514();
        pub fn TCPWM_0_INTERRUPTS_515();
        pub fn TCPWM_0_INTERRUPTS_516();
        pub fn TCPWM_0_INTERRUPTS_517();
        pub fn TCPWM_0_INTERRUPTS_518();
        pub fn TCPWM_0_INTERRUPTS_519();
        pub fn SRSS_INTERRUPT_MAIN_PPU();
        pub fn CRYPTOLITE_INTERRUPT_ERROR();
        pub fn CRYPTOLITE_INTERRUPT_TRNG();
        pub fn CANFD_0_INTERRUPTS0_0();
        pub fn CANFD_0_INTERRUPTS1_0();
        pub fn CANFD_0_INTERRUPTS0_1();
        pub fn CANFD_0_INTERRUPTS1_1();
        pub fn CANFD_0_INTERRUPT0();
        pub fn CANFD_0_INTERRUPT1();
        pub fn CORDIC_INTERRUPT_MXCORDIC();
        pub fn TCPWM_0_MOTIF_INTERRUPT_64();
        pub fn TCPWM_0_MOTIF_INTERRUPT_65();
        pub fn PASS_INTERRUPT_MCPASS();
        pub fn PASS_INTERRUPT_SAR_RESULTS();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_0();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_1();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_2();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_3();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_4();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_5();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_6();
        pub fn PASS_INTERRUPT_SAR_ENTRY_DONE_7();
        pub fn PASS_INTERRUPT_SAR_FIR_DONE_0();
        pub fn PASS_INTERRUPT_SAR_FIR_DONE_1();
        pub fn PASS_INTERRUPT_SAR_RANGES();
        pub fn PASS_INTERRUPT_SAR_RANGE_0();
        pub fn PASS_INTERRUPT_SAR_RANGE_1();
        pub fn PASS_INTERRUPT_SAR_RANGE_2();
        pub fn PASS_INTERRUPT_SAR_RANGE_3();
        pub fn PASS_INTERRUPT_SAR_RANGE_4();
        pub fn PASS_INTERRUPT_SAR_RANGE_5();
        pub fn PASS_INTERRUPT_SAR_RANGE_6();
        pub fn PASS_INTERRUPT_SAR_RANGE_7();
        pub fn PASS_INTERRUPT_CSG_DACS();
        pub fn PASS_INTERRUPT_CSG_DAC_0();
        pub fn PASS_INTERRUPT_CSG_DAC_1();
        pub fn PASS_INTERRUPT_CSG_DAC_2();
        pub fn PASS_INTERRUPT_CSG_DAC_3();
        pub fn PASS_INTERRUPT_CSG_DAC_4();
        pub fn PASS_INTERRUPT_CSG_DAC_5();
        pub fn PASS_INTERRUPT_CSG_DAC_6();
        pub fn PASS_INTERRUPT_CSG_DAC_7();
        pub fn PASS_INTERRUPT_CSG_CMPS();
        pub fn PASS_INTERRUPT_FIFOS();
    }
}
#[cfg(feature = "rt")]
#[doc(hidden)]
#[link_section = ".vector_table.interrupts"]
#[no_mangle]
pub static __INTERRUPTS: [Vector; 140] = [
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_0,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_1,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_2,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_3,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_4,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_5,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_6,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_7,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_8,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_9,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_0,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_1,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_2,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_3,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_4,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_5,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_6,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_7,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_8,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_9,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPT_VDD,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPT_GPIO,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPT_SEC_GPIO,
    },
    Vector {
        _handler: interrupt_handlers::SCB_0_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_MCWDT_0,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_BACKUP,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_IPC_DPSLP_0,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_IPC_DPSLP_1,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_WDT,
    },
    Vector {
        _handler: interrupt_handlers::LPCOMP_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_1_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_2_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_3_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_4_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_5_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPT_FM_CBUS,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_0,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_1,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_2,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_3,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_4,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_5,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_6,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_7,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_8,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_9,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_10,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_11,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_12,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_13,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_14,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW0_15,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_0,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_1,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_2,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_3,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_4,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_5,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_6,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_7,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_8,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_9,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_10,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_11,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_12,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_13,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_14,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_DW1_15,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPT_PPU_SRAMC0,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPT_CM33_0_FP,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_CM33_0_CTI_0,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_CM33_0_CTI_1,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPTS_FAULT_0,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPT_PPU_CPUSS,
    },
    Vector {
        _handler: interrupt_handlers::CPUSS_INTERRUPT_MSC,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_0,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_1,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_2,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_3,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_256,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_257,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_258,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_259,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_260,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_261,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_262,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_263,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_512,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_513,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_514,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_515,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_516,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_517,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_518,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_519,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_MAIN_PPU,
    },
    Vector {
        _handler: interrupt_handlers::CRYPTOLITE_INTERRUPT_ERROR,
    },
    Vector {
        _handler: interrupt_handlers::CRYPTOLITE_INTERRUPT_TRNG,
    },
    Vector {
        _handler: interrupt_handlers::CANFD_0_INTERRUPTS0_0,
    },
    Vector {
        _handler: interrupt_handlers::CANFD_0_INTERRUPTS1_0,
    },
    Vector {
        _handler: interrupt_handlers::CANFD_0_INTERRUPTS0_1,
    },
    Vector {
        _handler: interrupt_handlers::CANFD_0_INTERRUPTS1_1,
    },
    Vector {
        _handler: interrupt_handlers::CANFD_0_INTERRUPT0,
    },
    Vector {
        _handler: interrupt_handlers::CANFD_0_INTERRUPT1,
    },
    Vector {
        _handler: interrupt_handlers::CORDIC_INTERRUPT_MXCORDIC,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_MOTIF_INTERRUPT_64,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_MOTIF_INTERRUPT_65,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_MCPASS,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RESULTS,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_0,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_1,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_2,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_3,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_4,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_5,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_6,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_ENTRY_DONE_7,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_FIR_DONE_0,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_FIR_DONE_1,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGES,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_0,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_1,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_2,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_3,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_4,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_5,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_6,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_SAR_RANGE_7,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DACS,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_0,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_1,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_2,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_3,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_4,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_5,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_6,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_DAC_7,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_CSG_CMPS,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_FIFOS,
    },
];
#[doc = "Enumeration of all the interrupts."]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Interrupt {
    #[doc = "GPIO Port Interrupt #0"]
    IOSS_INTERRUPTS_GPIO_0 = 0,

    #[doc = "GPIO Port Interrupt #1"]
    IOSS_INTERRUPTS_GPIO_1 = 1,

    #[doc = "GPIO Port Interrupt #2"]
    IOSS_INTERRUPTS_GPIO_2 = 2,

    #[doc = "GPIO Port Interrupt #3"]
    IOSS_INTERRUPTS_GPIO_3 = 3,

    #[doc = "GPIO Port Interrupt #4"]
    IOSS_INTERRUPTS_GPIO_4 = 4,

    #[doc = "GPIO Port Interrupt #5"]
    IOSS_INTERRUPTS_GPIO_5 = 5,

    #[doc = "GPIO Port Interrupt #6"]
    IOSS_INTERRUPTS_GPIO_6 = 6,

    #[doc = "GPIO Port Interrupt #7"]
    IOSS_INTERRUPTS_GPIO_7 = 7,

    #[doc = "GPIO Port Interrupt #8"]
    IOSS_INTERRUPTS_GPIO_8 = 8,

    #[doc = "GPIO Port Interrupt #9"]
    IOSS_INTERRUPTS_GPIO_9 = 9,

    #[doc = "GPIO Port Secure Interrupt #0"]
    IOSS_INTERRUPTS_SEC_GPIO_0 = 10,

    #[doc = "GPIO Port Secure Interrupt #1"]
    IOSS_INTERRUPTS_SEC_GPIO_1 = 11,

    #[doc = "GPIO Port Secure Interrupt #2"]
    IOSS_INTERRUPTS_SEC_GPIO_2 = 12,

    #[doc = "GPIO Port Secure Interrupt #3"]
    IOSS_INTERRUPTS_SEC_GPIO_3 = 13,

    #[doc = "GPIO Port Secure Interrupt #4"]
    IOSS_INTERRUPTS_SEC_GPIO_4 = 14,

    #[doc = "GPIO Port Secure Interrupt #5"]
    IOSS_INTERRUPTS_SEC_GPIO_5 = 15,

    #[doc = "GPIO Port Secure Interrupt #6"]
    IOSS_INTERRUPTS_SEC_GPIO_6 = 16,

    #[doc = "GPIO Port Secure Interrupt #7"]
    IOSS_INTERRUPTS_SEC_GPIO_7 = 17,

    #[doc = "GPIO Port Secure Interrupt #8"]
    IOSS_INTERRUPTS_SEC_GPIO_8 = 18,

    #[doc = "GPIO Port Secure Interrupt #9"]
    IOSS_INTERRUPTS_SEC_GPIO_9 = 19,

    #[doc = "GPIO Supply Detect Interrupt"]
    IOSS_INTERRUPT_VDD = 20,

    #[doc = "GPIO All Ports - Interrupts"]
    IOSS_INTERRUPT_GPIO = 21,

    #[doc = "GPIO All Ports  - Secure  Interrupts"]
    IOSS_INTERRUPT_SEC_GPIO = 22,

    #[doc = "Serial Communication Block #0 (DeepSleep capable)"]
    SCB_0_INTERRUPT = 23,

    #[doc = "Multi Counter Watchdog Timer interrupt"]
    SRSS_INTERRUPT_MCWDT_0 = 24,

    #[doc = "Backup domain interrupt"]
    SRSS_INTERRUPT_BACKUP = 25,

    #[doc = "cpuss Inter Process Communication Interrupt #0"]
    CPUSS_INTERRUPTS_IPC_DPSLP_0 = 26,

    #[doc = "cpuss Inter Process Communication Interrupt #1"]
    CPUSS_INTERRUPTS_IPC_DPSLP_1 = 27,

    #[doc = "Interrupt from WDT"]
    SRSS_INTERRUPT_WDT = 28,

    #[doc = "LPCOMP"]
    LPCOMP_INTERRUPT = 29,

    #[doc = "Other combined Interrupts for srss (LVD and CLKCAL, CLKCAL only supported in Active mode)"]
    SRSS_INTERRUPT = 30,

    #[doc = "Serial Communication Block #1"]
    SCB_1_INTERRUPT = 31,

    #[doc = "Serial Communication Block #2"]
    SCB_2_INTERRUPT = 32,

    #[doc = "Serial Communication Block #3"]
    SCB_3_INTERRUPT = 33,

    #[doc = "Serial Communication Block #4"]
    SCB_4_INTERRUPT = 34,

    #[doc = "Serial Communication Block #5"]
    SCB_5_INTERRUPT = 35,

    #[doc = "FLASH Macro interrupt"]
    CPUSS_INTERRUPT_FM_CBUS = 36,

    #[doc = "cpuss DataWire #0, Channel #0"]
    CPUSS_INTERRUPTS_DW0_0 = 37,

    #[doc = "cpuss DataWire #0, Channel #1"]
    CPUSS_INTERRUPTS_DW0_1 = 38,

    #[doc = "cpuss DataWire #0, Channel #2"]
    CPUSS_INTERRUPTS_DW0_2 = 39,

    #[doc = "cpuss DataWire #0, Channel #3"]
    CPUSS_INTERRUPTS_DW0_3 = 40,

    #[doc = "cpuss DataWire #0, Channel #4"]
    CPUSS_INTERRUPTS_DW0_4 = 41,

    #[doc = "cpuss DataWire #0, Channel #5"]
    CPUSS_INTERRUPTS_DW0_5 = 42,

    #[doc = "cpuss DataWire #0, Channel #6"]
    CPUSS_INTERRUPTS_DW0_6 = 43,

    #[doc = "cpuss DataWire #0, Channel #7"]
    CPUSS_INTERRUPTS_DW0_7 = 44,

    #[doc = "cpuss DataWire #0, Channel #8"]
    CPUSS_INTERRUPTS_DW0_8 = 45,

    #[doc = "cpuss DataWire #0, Channel #9"]
    CPUSS_INTERRUPTS_DW0_9 = 46,

    #[doc = "cpuss DataWire #0, Channel #10"]
    CPUSS_INTERRUPTS_DW0_10 = 47,

    #[doc = "cpuss DataWire #0, Channel #11"]
    CPUSS_INTERRUPTS_DW0_11 = 48,

    #[doc = "cpuss DataWire #0, Channel #12"]
    CPUSS_INTERRUPTS_DW0_12 = 49,

    #[doc = "cpuss DataWire #0, Channel #13"]
    CPUSS_INTERRUPTS_DW0_13 = 50,

    #[doc = "cpuss DataWire #0, Channel #14"]
    CPUSS_INTERRUPTS_DW0_14 = 51,

    #[doc = "cpuss DataWire #0, Channel #15"]
    CPUSS_INTERRUPTS_DW0_15 = 52,

    #[doc = "cpuss DataWire #1, Channel #0"]
    CPUSS_INTERRUPTS_DW1_0 = 53,

    #[doc = "cpuss DataWire #1, Channel #1"]
    CPUSS_INTERRUPTS_DW1_1 = 54,

    #[doc = "cpuss DataWire #1, Channel #2"]
    CPUSS_INTERRUPTS_DW1_2 = 55,

    #[doc = "cpuss DataWire #1, Channel #3"]
    CPUSS_INTERRUPTS_DW1_3 = 56,

    #[doc = "cpuss DataWire #1, Channel #4"]
    CPUSS_INTERRUPTS_DW1_4 = 57,

    #[doc = "cpuss DataWire #1, Channel #5"]
    CPUSS_INTERRUPTS_DW1_5 = 58,

    #[doc = "cpuss DataWire #1, Channel #6"]
    CPUSS_INTERRUPTS_DW1_6 = 59,

    #[doc = "cpuss DataWire #1, Channel #7"]
    CPUSS_INTERRUPTS_DW1_7 = 60,

    #[doc = "cpuss DataWire #1, Channel #8"]
    CPUSS_INTERRUPTS_DW1_8 = 61,

    #[doc = "cpuss DataWire #1, Channel #9"]
    CPUSS_INTERRUPTS_DW1_9 = 62,

    #[doc = "cpuss DataWire #1, Channel #10"]
    CPUSS_INTERRUPTS_DW1_10 = 63,

    #[doc = "cpuss DataWire #1, Channel #11"]
    CPUSS_INTERRUPTS_DW1_11 = 64,

    #[doc = "cpuss DataWire #1, Channel #12"]
    CPUSS_INTERRUPTS_DW1_12 = 65,

    #[doc = "cpuss DataWire #1, Channel #13"]
    CPUSS_INTERRUPTS_DW1_13 = 66,

    #[doc = "cpuss DataWire #1, Channel #14"]
    CPUSS_INTERRUPTS_DW1_14 = 67,

    #[doc = "cpuss DataWire #1, Channel #15"]
    CPUSS_INTERRUPTS_DW1_15 = 68,

    #[doc = "PPU SRAM0"]
    CPUSS_INTERRUPT_PPU_SRAMC0 = 69,

    #[doc = "CM33 0 Floating Point Interrupt"]
    CPUSS_INTERRUPT_CM33_0_FP = 70,

    #[doc = "CM33-0 CTI interrupt outputs"]
    CPUSS_INTERRUPTS_CM33_0_CTI_0 = 71,

    #[doc = "CM33-1 CTI interrupt outputs"]
    CPUSS_INTERRUPTS_CM33_0_CTI_1 = 72,

    #[doc = "cpuss Faults interrupt"]
    CPUSS_INTERRUPTS_FAULT_0 = 73,

    #[doc = "cpuss PPU Interrupt"]
    CPUSS_INTERRUPT_PPU_CPUSS = 74,

    #[doc = "cpuss Master Security Controller Interrupt"]
    CPUSS_INTERRUPT_MSC = 75,

    #[doc = "TCPWM #0, Counter #0"]
    TCPWM_0_INTERRUPTS_0 = 76,

    #[doc = "TCPWM #0, Counter #1"]
    TCPWM_0_INTERRUPTS_1 = 77,

    #[doc = "TCPWM #0, Counter #2"]
    TCPWM_0_INTERRUPTS_2 = 78,

    #[doc = "TCPWM #0, Counter #3"]
    TCPWM_0_INTERRUPTS_3 = 79,

    #[doc = "TCPWM #0, Counter #256"]
    TCPWM_0_INTERRUPTS_256 = 80,

    #[doc = "TCPWM #0, Counter #257"]
    TCPWM_0_INTERRUPTS_257 = 81,

    #[doc = "TCPWM #0, Counter #258"]
    TCPWM_0_INTERRUPTS_258 = 82,

    #[doc = "TCPWM #0, Counter #259"]
    TCPWM_0_INTERRUPTS_259 = 83,

    #[doc = "TCPWM #0, Counter #260"]
    TCPWM_0_INTERRUPTS_260 = 84,

    #[doc = "TCPWM #0, Counter #261"]
    TCPWM_0_INTERRUPTS_261 = 85,

    #[doc = "TCPWM #0, Counter #262"]
    TCPWM_0_INTERRUPTS_262 = 86,

    #[doc = "TCPWM #0, Counter #263"]
    TCPWM_0_INTERRUPTS_263 = 87,

    #[doc = "TCPWM #0, Counter #512"]
    TCPWM_0_INTERRUPTS_512 = 88,

    #[doc = "TCPWM #0, Counter #513"]
    TCPWM_0_INTERRUPTS_513 = 89,

    #[doc = "TCPWM #0, Counter #514"]
    TCPWM_0_INTERRUPTS_514 = 90,

    #[doc = "TCPWM #0, Counter #515"]
    TCPWM_0_INTERRUPTS_515 = 91,

    #[doc = "TCPWM #0, Counter #516"]
    TCPWM_0_INTERRUPTS_516 = 92,

    #[doc = "TCPWM #0, Counter #517"]
    TCPWM_0_INTERRUPTS_517 = 93,

    #[doc = "TCPWM #0, Counter #518"]
    TCPWM_0_INTERRUPTS_518 = 94,

    #[doc = "TCPWM #0, Counter #519"]
    TCPWM_0_INTERRUPTS_519 = 95,

    #[doc = "SRSS Main PPU Interrupt"]
    SRSS_INTERRUPT_MAIN_PPU = 96,

    #[doc = "Crypto Interrupt"]
    CRYPTOLITE_INTERRUPT_ERROR = 97,

    #[doc = "TRNG interrupt"]
    CRYPTOLITE_INTERRUPT_TRNG = 98,

    #[doc = "CAN #0, Interrupt #0, Channel #0"]
    CANFD_0_INTERRUPTS0_0 = 99,

    #[doc = "CAN #0, Interrupt #1, Channel #0"]
    CANFD_0_INTERRUPTS1_0 = 100,

    #[doc = "CAN #0, Interrupt #0, Channel #1"]
    CANFD_0_INTERRUPTS0_1 = 101,

    #[doc = "CAN #0, Interrupt #1, Channel #1"]
    CANFD_0_INTERRUPTS1_1 = 102,

    #[doc = "Can #0, Consolidated interrupt #0"]
    CANFD_0_INTERRUPT0 = 103,

    #[doc = "Can #0, Consolidated interrupt #1"]
    CANFD_0_INTERRUPT1 = 104,

    #[doc = "CORDIC"]
    CORDIC_INTERRUPT_MXCORDIC = 105,

    #[doc = "TCPWM #0, MOTIF #1 SR0"]
    TCPWM_0_MOTIF_INTERRUPT_64 = 106,

    #[doc = "TCPWM #0, MOTIF #1 SR1"]
    TCPWM_0_MOTIF_INTERRUPT_65 = 107,

    #[doc = "Combined MCPASS interrupt, AC, Error conditions"]
    PASS_INTERRUPT_MCPASS = 108,

    #[doc = "Combined SAR Entry and FIR results interrupt"]
    PASS_INTERRUPT_SAR_RESULTS = 109,

    #[doc = "Individual SAR Entry result interrupts \\[0\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_0 = 110,

    #[doc = "Individual SAR Entry result interrupts \\[1\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_1 = 111,

    #[doc = "Individual SAR Entry result interrupts \\[2\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_2 = 112,

    #[doc = "Individual SAR Entry result interrupts \\[3\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_3 = 113,

    #[doc = "Individual SAR Entry result interrupts \\[4\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_4 = 114,

    #[doc = "Individual SAR Entry result interrupts \\[5\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_5 = 115,

    #[doc = "Individual SAR Entry result interrupts \\[6\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_6 = 116,

    #[doc = "Individual SAR Entry result interrupts \\[7\\]"]
    PASS_INTERRUPT_SAR_ENTRY_DONE_7 = 117,

    #[doc = "Individual FIR result interrupts\\[0\\]"]
    PASS_INTERRUPT_SAR_FIR_DONE_0 = 118,

    #[doc = "Individual FIR result interrupts\\[1\\]"]
    PASS_INTERRUPT_SAR_FIR_DONE_1 = 119,

    #[doc = "Combined SAR range interrupt"]
    PASS_INTERRUPT_SAR_RANGES = 120,

    #[doc = "Individual SAR range interrupts\\[0\\]"]
    PASS_INTERRUPT_SAR_RANGE_0 = 121,

    #[doc = "Individual SAR range interrupts\\[1\\]"]
    PASS_INTERRUPT_SAR_RANGE_1 = 122,

    #[doc = "Individual SAR range interrupts\\[2\\]"]
    PASS_INTERRUPT_SAR_RANGE_2 = 123,

    #[doc = "Individual SAR range interrupts\\[3\\]"]
    PASS_INTERRUPT_SAR_RANGE_3 = 124,

    #[doc = "Individual SAR range interrupts\\[4\\]"]
    PASS_INTERRUPT_SAR_RANGE_4 = 125,

    #[doc = "Individual SAR range interrupts\\[5\\]"]
    PASS_INTERRUPT_SAR_RANGE_5 = 126,

    #[doc = "Individual SAR range interrupts\\[6\\]"]
    PASS_INTERRUPT_SAR_RANGE_6 = 127,

    #[doc = "Individual SAR range interrupts\\[7\\]"]
    PASS_INTERRUPT_SAR_RANGE_7 = 128,

    #[doc = "Combined CSG DAC interrupt"]
    PASS_INTERRUPT_CSG_DACS = 129,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[0\\]"]
    PASS_INTERRUPT_CSG_DAC_0 = 130,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[1\\]"]
    PASS_INTERRUPT_CSG_DAC_1 = 131,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[2\\]"]
    PASS_INTERRUPT_CSG_DAC_2 = 132,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[3\\]"]
    PASS_INTERRUPT_CSG_DAC_3 = 133,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[4\\]"]
    PASS_INTERRUPT_CSG_DAC_4 = 134,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[5\\]"]
    PASS_INTERRUPT_CSG_DAC_5 = 135,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[6\\]"]
    PASS_INTERRUPT_CSG_DAC_6 = 136,

    #[doc = "Individual CSG DAC interrupts ( 5 in PSOC C3 )\\[7\\]"]
    PASS_INTERRUPT_CSG_DAC_7 = 137,

    #[doc = "Combined CSG CMP interrupts"]
    PASS_INTERRUPT_CSG_CMPS = 138,

    #[doc = "Combined FIFO interrupts"]
    PASS_INTERRUPT_FIFOS = 139,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
#[allow(non_snake_case)]
/// Required for compatibility with RTIC and other frameworks
pub struct Peripherals {
    #[cfg(feature = "peri")]
    pub PERI: self::Peri,
    #[cfg(feature = "ppc")]
    pub PPC: self::Ppc,
    #[cfg(feature = "peri_pclk")]
    pub PERI_PCLK: self::PeriPclk,
    #[cfg(feature = "ramc_ppu0")]
    pub RAMC_PPU0: self::RamcPpu,
    #[cfg(feature = "icache0")]
    pub ICACHE0: self::Icache,
    #[cfg(feature = "cpuss_ppu")]
    pub CPUSS_PPU: self::CpussPpu,
    #[cfg(feature = "ramc0")]
    pub RAMC0: self::Ramc,
    #[cfg(feature = "promc")]
    pub PROMC: self::Promc,
    #[cfg(feature = "flashc")]
    pub FLASHC: self::Flashc,
    #[cfg(feature = "mxcm33")]
    pub MXCM33: self::Mxcm33,
    #[cfg(feature = "dw0")]
    pub DW0: self::Dw,
    #[cfg(feature = "dw1")]
    pub DW1: self::Dw,
    #[cfg(feature = "cpuss")]
    pub CPUSS: self::Cpuss,
    #[cfg(feature = "ms_ctl_2_1")]
    pub MS_CTL_2_1: self::MsCtl21,
    #[cfg(feature = "cpuss_sl_ctl")]
    pub CPUSS_SL_CTL: self::CpussSlCtl,
    #[cfg(feature = "ipc")]
    pub IPC: self::Ipc,
    #[cfg(feature = "fault")]
    pub FAULT: self::Fault,
    #[cfg(feature = "srss")]
    pub SRSS: self::Srss,
    #[cfg(feature = "pwrmode")]
    pub PWRMODE: self::Pwrmode,
    #[cfg(feature = "backup")]
    pub BACKUP: self::Backup,
    #[cfg(feature = "cryptolite")]
    pub CRYPTOLITE: self::Cryptolite,
    #[cfg(feature = "mxcordic_1_0")]
    pub MXCORDIC_1_0: self::Mxcordic10,
    #[cfg(feature = "debug600")]
    pub DEBUG600: self::Debug600,
    #[cfg(feature = "hsiom")]
    pub HSIOM: self::Hsiom,
    #[cfg(feature = "gpio")]
    pub GPIO: self::Gpio,
    #[cfg(feature = "smartio")]
    pub SMARTIO: self::Smartio,
    #[cfg(feature = "lpcomp")]
    pub LPCOMP: self::Lpcomp,
    #[cfg(feature = "efuse")]
    pub EFUSE: self::Efuse,
    #[cfg(feature = "canfd0")]
    pub CANFD0: self::Canfd,
    #[cfg(feature = "scb0")]
    pub SCB0: self::Scb,
    #[cfg(feature = "scb1")]
    pub SCB1: self::Scb,
    #[cfg(feature = "scb2")]
    pub SCB2: self::Scb,
    #[cfg(feature = "scb3")]
    pub SCB3: self::Scb,
    #[cfg(feature = "scb4")]
    pub SCB4: self::Scb,
    #[cfg(feature = "scb5")]
    pub SCB5: self::Scb,
    #[cfg(feature = "tcpwm0")]
    pub TCPWM0: self::Tcpwm,
    #[cfg(feature = "hppass")]
    pub HPPASS: self::Hppass,
}

impl Peripherals {
    /// Returns Peripheral struct multiple times
    /// Required for compatibility with RTIC and other frameworks
    #[inline]
    pub fn take() -> Option<Self> {
        Some(Self::steal())
    }

    /// Returns Peripheral struct multiple times
    /// Required for compatibility with RTIC and other frameworks
    #[inline]
    pub fn steal() -> Self {
        Peripherals {
            #[cfg(feature = "peri")]
            PERI: crate::PERI,
            #[cfg(feature = "ppc")]
            PPC: crate::PPC,
            #[cfg(feature = "peri_pclk")]
            PERI_PCLK: crate::PERI_PCLK,
            #[cfg(feature = "ramc_ppu0")]
            RAMC_PPU0: crate::RAMC_PPU0,
            #[cfg(feature = "icache0")]
            ICACHE0: crate::ICACHE0,
            #[cfg(feature = "cpuss_ppu")]
            CPUSS_PPU: crate::CPUSS_PPU,
            #[cfg(feature = "ramc0")]
            RAMC0: crate::RAMC0,
            #[cfg(feature = "promc")]
            PROMC: crate::PROMC,
            #[cfg(feature = "flashc")]
            FLASHC: crate::FLASHC,
            #[cfg(feature = "mxcm33")]
            MXCM33: crate::MXCM33,
            #[cfg(feature = "dw0")]
            DW0: crate::DW0,
            #[cfg(feature = "dw1")]
            DW1: crate::DW1,
            #[cfg(feature = "cpuss")]
            CPUSS: crate::CPUSS,
            #[cfg(feature = "ms_ctl_2_1")]
            MS_CTL_2_1: crate::MS_CTL_2_1,
            #[cfg(feature = "cpuss_sl_ctl")]
            CPUSS_SL_CTL: crate::CPUSS_SL_CTL,
            #[cfg(feature = "ipc")]
            IPC: crate::IPC,
            #[cfg(feature = "fault")]
            FAULT: crate::FAULT,
            #[cfg(feature = "srss")]
            SRSS: crate::SRSS,
            #[cfg(feature = "pwrmode")]
            PWRMODE: crate::PWRMODE,
            #[cfg(feature = "backup")]
            BACKUP: crate::BACKUP,
            #[cfg(feature = "cryptolite")]
            CRYPTOLITE: crate::CRYPTOLITE,
            #[cfg(feature = "mxcordic_1_0")]
            MXCORDIC_1_0: crate::MXCORDIC_1_0,
            #[cfg(feature = "debug600")]
            DEBUG600: crate::DEBUG600,
            #[cfg(feature = "hsiom")]
            HSIOM: crate::HSIOM,
            #[cfg(feature = "gpio")]
            GPIO: crate::GPIO,
            #[cfg(feature = "smartio")]
            SMARTIO: crate::SMARTIO,
            #[cfg(feature = "lpcomp")]
            LPCOMP: crate::LPCOMP,
            #[cfg(feature = "efuse")]
            EFUSE: crate::EFUSE,
            #[cfg(feature = "canfd0")]
            CANFD0: crate::CANFD0,
            #[cfg(feature = "scb0")]
            SCB0: crate::SCB0,
            #[cfg(feature = "scb1")]
            SCB1: crate::SCB1,
            #[cfg(feature = "scb2")]
            SCB2: crate::SCB2,
            #[cfg(feature = "scb3")]
            SCB3: crate::SCB3,
            #[cfg(feature = "scb4")]
            SCB4: crate::SCB4,
            #[cfg(feature = "scb5")]
            SCB5: crate::SCB5,
            #[cfg(feature = "tcpwm0")]
            TCPWM0: crate::TCPWM0,
            #[cfg(feature = "hppass")]
            HPPASS: crate::HPPASS,
        }
    }
}
