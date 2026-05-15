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
#![no_std]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![doc = "PSE84"]
pub mod common;
pub use common::*;

#[cfg(feature = "actrlr")]
pub mod actrlr;
#[cfg(feature = "appcpuss")]
pub mod appcpuss;
#[cfg(feature = "appcpuss_sl_ctl")]
pub mod appcpuss_sl_ctl;
#[cfg(feature = "canfd0")]
pub mod canfd;
#[cfg(feature = "cpuss")]
pub mod cpuss;
#[cfg(feature = "cpuss_ppu")]
pub mod cpuss_ppu;
#[cfg(feature = "cpuss_sl_ctl")]
pub mod cpuss_sl_ctl;
#[cfg(feature = "crypto")]
pub mod crypto;
#[cfg(feature = "ctbl0")]
pub mod ctbl;
#[cfg(feature = "dac0")]
pub mod dac;
#[cfg(feature = "debug600")]
pub mod debug600;
#[cfg(feature = "dw0")]
pub mod dw;
#[cfg(feature = "eth0")]
pub mod eth;
#[cfg(feature = "fault")]
pub mod fault;
#[cfg(feature = "gfxss")]
pub mod gfxss;
#[cfg(feature = "gpio")]
pub mod gpio;
#[cfg(feature = "hsiom")]
pub mod hsiom;
#[cfg(feature = "i3c")]
pub mod i3c;
#[cfg(feature = "icache0")]
pub mod icache;
#[cfg(feature = "infra")]
pub mod infra;
#[cfg(feature = "ipc0")]
pub mod ipc;
#[cfg(feature = "lpcomp")]
pub mod lpcomp;
#[cfg(feature = "lppass_mmio")]
pub mod lppass_mmio;
#[cfg(feature = "m0seccpuss_status")]
pub mod m0seccpuss_status;
#[cfg(feature = "ms_ctl")]
pub mod ms_ctl;
#[cfg(feature = "ms_ctl_2_1")]
pub mod ms_ctl_2_1;
#[cfg(feature = "mxcm33")]
pub mod mxcm33;
#[cfg(feature = "mxcm55")]
pub mod mxcm55;
#[cfg(feature = "mxnnlite_2_0")]
pub mod mxnnlite_2_0;
#[cfg(feature = "pd")]
pub mod pd;
#[cfg(feature = "pdm0")]
pub mod pdm;
#[cfg(feature = "peri0")]
pub mod peri;
#[cfg(feature = "peri_pclk0")]
pub mod peri_pclk;
#[cfg(feature = "ppc0")]
pub mod ppc;
#[cfg(feature = "ppu_appcpuss")]
pub mod ppu_appcpuss;
#[cfg(feature = "ppu_cm55_0")]
pub mod ppu_cm55_0;
#[cfg(feature = "ptc")]
pub mod ptc;
#[cfg(feature = "pwrmode")]
pub mod pwrmode;
#[cfg(feature = "ramc0")]
pub mod ramc;
#[cfg(feature = "ramc_ppu0")]
pub mod ramc_ppu;
#[cfg(feature = "rramc0")]
pub mod rramc;
#[cfg(feature = "rtc")]
pub mod rtc;
#[cfg(feature = "sar")]
pub mod sar;
#[cfg(feature = "saxi_dmac")]
pub mod saxi_dmac;
#[cfg(feature = "scb0")]
pub mod scb;
#[cfg(feature = "sdhc0")]
pub mod sdhc;
#[cfg(feature = "smartio")]
pub mod smartio;
#[cfg(feature = "smif0")]
pub mod smif;
#[cfg(feature = "socmem")]
pub mod socmem;
#[cfg(feature = "srss")]
pub mod srss;
#[cfg(feature = "tcpwm0")]
pub mod tcpwm;
#[cfg(feature = "tdm0")]
pub mod tdm;
#[cfg(feature = "u550")]
pub mod u55;
#[cfg(feature = "usbhs")]
pub mod usbhs;

#[cfg(feature = "peri0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Peri {
    ptr: *mut u8,
}
#[cfg(feature = "peri0")]
pub const PERI0: self::Peri = self::Peri {
    ptr: 0x42000000u32 as _,
};
#[cfg(feature = "peri1")]
pub const PERI1: self::Peri = self::Peri {
    ptr: 0x44000000u32 as _,
};
#[cfg(feature = "ppc0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppc {
    ptr: *mut u8,
}
#[cfg(feature = "ppc0")]
pub const PPC0: self::Ppc = self::Ppc {
    ptr: 0x42020000u32 as _,
};
#[cfg(feature = "ppc1")]
pub const PPC1: self::Ppc = self::Ppc {
    ptr: 0x44020000u32 as _,
};
#[cfg(feature = "peri_pclk0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PeriPclk {
    ptr: *mut u8,
}
#[cfg(feature = "peri_pclk0")]
pub const PERI_PCLK0: self::PeriPclk = self::PeriPclk {
    ptr: 0x42040000u32 as _,
};
#[cfg(feature = "peri_pclk1")]
pub const PERI_PCLK1: self::PeriPclk = self::PeriPclk {
    ptr: 0x44040000u32 as _,
};
#[cfg(feature = "rramc0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rramc {
    ptr: *mut u8,
}
#[cfg(feature = "rramc0")]
pub const RRAMC0: self::Rramc = self::Rramc {
    ptr: 0x42200000u32 as _,
};
#[cfg(feature = "ramc_ppu0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RamcPpu {
    ptr: *mut u8,
}
#[cfg(feature = "ramc_ppu0")]
pub const RAMC_PPU0: self::RamcPpu = self::RamcPpu {
    ptr: 0x42220000u32 as _,
};
#[cfg(feature = "ramc_ppu1")]
pub const RAMC_PPU1: self::RamcPpu = self::RamcPpu {
    ptr: 0x42221000u32 as _,
};
#[cfg(feature = "icache0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Icache {
    ptr: *mut u8,
}
#[cfg(feature = "icache0")]
pub const ICACHE0: self::Icache = self::Icache {
    ptr: 0x42223000u32 as _,
};
#[cfg(feature = "cpuss_ppu")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CpussPpu {
    ptr: *mut u8,
}
#[cfg(feature = "cpuss_ppu")]
pub const CPUSS_PPU: self::CpussPpu = self::CpussPpu {
    ptr: 0x42225000u32 as _,
};
#[cfg(feature = "ramc0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ramc {
    ptr: *mut u8,
}
#[cfg(feature = "ramc0")]
pub const RAMC0: self::Ramc = self::Ramc {
    ptr: 0x42230000u32 as _,
};
#[cfg(feature = "ramc1")]
pub const RAMC1: self::Ramc = self::Ramc {
    ptr: 0x42240000u32 as _,
};
#[cfg(feature = "mxcm33")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mxcm33 {
    ptr: *mut u8,
}
#[cfg(feature = "mxcm33")]
pub const MXCM33: self::Mxcm33 = self::Mxcm33 {
    ptr: 0x42260000u32 as _,
};
#[cfg(feature = "dw0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dw {
    ptr: *mut u8,
}
#[cfg(feature = "dw0")]
pub const DW0: self::Dw = self::Dw {
    ptr: 0x42270000u32 as _,
};
#[cfg(feature = "dw1")]
pub const DW1: self::Dw = self::Dw {
    ptr: 0x42280000u32 as _,
};
#[cfg(feature = "cpuss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cpuss {
    ptr: *mut u8,
}
#[cfg(feature = "cpuss")]
pub const CPUSS: self::Cpuss = self::Cpuss {
    ptr: 0x42290000u32 as _,
};
#[cfg(feature = "ms_ctl_2_1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MsCtl21 {
    ptr: *mut u8,
}
#[cfg(feature = "ms_ctl_2_1")]
pub const MS_CTL_2_1: self::MsCtl21 = self::MsCtl21 {
    ptr: 0x42294000u32 as _,
};
#[cfg(feature = "cpuss_sl_ctl")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CpussSlCtl {
    ptr: *mut u8,
}
#[cfg(feature = "cpuss_sl_ctl")]
pub const CPUSS_SL_CTL: self::CpussSlCtl = self::CpussSlCtl {
    ptr: 0x42298000u32 as _,
};
#[cfg(feature = "ipc0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ipc {
    ptr: *mut u8,
}
#[cfg(feature = "ipc0")]
pub const IPC0: self::Ipc = self::Ipc {
    ptr: 0x422a0000u32 as _,
};
#[cfg(feature = "ipc1")]
pub const IPC1: self::Ipc = self::Ipc {
    ptr: 0x441d0000u32 as _,
};
#[cfg(feature = "fault")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fault {
    ptr: *mut u8,
}
#[cfg(feature = "fault")]
pub const FAULT: self::Fault = self::Fault {
    ptr: 0x422b0000u32 as _,
};
#[cfg(feature = "srss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Srss {
    ptr: *mut u8,
}
#[cfg(feature = "srss")]
pub const SRSS: self::Srss = self::Srss {
    ptr: 0x42400000u32 as _,
};
#[cfg(feature = "pwrmode")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwrmode {
    ptr: *mut u8,
}
#[cfg(feature = "pwrmode")]
pub const PWRMODE: self::Pwrmode = self::Pwrmode {
    ptr: 0x42410000u32 as _,
};
#[cfg(feature = "rtc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rtc {
    ptr: *mut u8,
}
#[cfg(feature = "rtc")]
pub const RTC: self::Rtc = self::Rtc {
    ptr: 0x42420000u32 as _,
};
#[cfg(feature = "debug600")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Debug600 {
    ptr: *mut u8,
}
#[cfg(feature = "debug600")]
pub const DEBUG600: self::Debug600 = self::Debug600 {
    ptr: 0x42430000u32 as _,
};
#[cfg(feature = "m0seccpuss_status")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct M0SeccpussStatus {
    ptr: *mut u8,
}
#[cfg(feature = "m0seccpuss_status")]
pub const M0SECCPUSS_STATUS: self::M0SeccpussStatus = self::M0SeccpussStatus {
    ptr: 0x42430100u32 as _,
};
#[cfg(feature = "crypto")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crypto {
    ptr: *mut u8,
}
#[cfg(feature = "crypto")]
pub const CRYPTO: self::Crypto = self::Crypto {
    ptr: 0x42440000u32 as _,
};
#[cfg(feature = "hsiom")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hsiom {
    ptr: *mut u8,
}
#[cfg(feature = "hsiom")]
pub const HSIOM: self::Hsiom = self::Hsiom {
    ptr: 0x42800000u32 as _,
};
#[cfg(feature = "gpio")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
#[cfg(feature = "gpio")]
pub const GPIO: self::Gpio = self::Gpio {
    ptr: 0x42810000u32 as _,
};
#[cfg(feature = "smartio")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smartio {
    ptr: *mut u8,
}
#[cfg(feature = "smartio")]
pub const SMARTIO: self::Smartio = self::Smartio {
    ptr: 0x42820000u32 as _,
};
#[cfg(feature = "canfd0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Canfd {
    ptr: *mut u8,
}
#[cfg(feature = "canfd0")]
pub const CANFD0: self::Canfd = self::Canfd {
    ptr: 0x42840000u32 as _,
};
#[cfg(feature = "tcpwm0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tcpwm {
    ptr: *mut u8,
}
#[cfg(feature = "tcpwm0")]
pub const TCPWM0: self::Tcpwm = self::Tcpwm {
    ptr: 0x42860000u32 as _,
};
#[cfg(feature = "lpcomp")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lpcomp {
    ptr: *mut u8,
}
#[cfg(feature = "lpcomp")]
pub const LPCOMP: self::Lpcomp = self::Lpcomp {
    ptr: 0x42880000u32 as _,
};
#[cfg(feature = "scb0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scb {
    ptr: *mut u8,
}
#[cfg(feature = "scb0")]
pub const SCB0: self::Scb = self::Scb {
    ptr: 0x42990000u32 as _,
};
#[cfg(feature = "scb2")]
pub const SCB2: self::Scb = self::Scb {
    ptr: 0x429a0000u32 as _,
};
#[cfg(feature = "scb3")]
pub const SCB3: self::Scb = self::Scb {
    ptr: 0x429b0000u32 as _,
};
#[cfg(feature = "scb4")]
pub const SCB4: self::Scb = self::Scb {
    ptr: 0x429c0000u32 as _,
};
#[cfg(feature = "scb5")]
pub const SCB5: self::Scb = self::Scb {
    ptr: 0x429d0000u32 as _,
};
#[cfg(feature = "scb6")]
pub const SCB6: self::Scb = self::Scb {
    ptr: 0x429e0000u32 as _,
};
#[cfg(feature = "scb7")]
pub const SCB7: self::Scb = self::Scb {
    ptr: 0x429f0000u32 as _,
};
#[cfg(feature = "scb8")]
pub const SCB8: self::Scb = self::Scb {
    ptr: 0x42a00000u32 as _,
};
#[cfg(feature = "scb9")]
pub const SCB9: self::Scb = self::Scb {
    ptr: 0x42a10000u32 as _,
};
#[cfg(feature = "scb10")]
pub const SCB10: self::Scb = self::Scb {
    ptr: 0x42a20000u32 as _,
};
#[cfg(feature = "scb11")]
pub const SCB11: self::Scb = self::Scb {
    ptr: 0x42a30000u32 as _,
};
#[cfg(feature = "scb1")]
pub const SCB1: self::Scb = self::Scb {
    ptr: 0x42d00000u32 as _,
};
#[cfg(feature = "i3c")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I3C {
    ptr: *mut u8,
}
#[cfg(feature = "i3c")]
pub const I3C: self::I3C = self::I3C {
    ptr: 0x42a50000u32 as _,
};
#[cfg(feature = "eth0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eth {
    ptr: *mut u8,
}
#[cfg(feature = "eth0")]
pub const ETH0: self::Eth = self::Eth {
    ptr: 0x42c10000u32 as _,
};
#[cfg(feature = "mxnnlite_2_0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mxnnlite20 {
    ptr: *mut u8,
}
#[cfg(feature = "mxnnlite_2_0")]
pub const MXNNLITE_2_0: self::Mxnnlite20 = self::Mxnnlite20 {
    ptr: 0x42d80000u32 as _,
};
#[cfg(feature = "ctbl0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctbl {
    ptr: *mut u8,
}
#[cfg(feature = "ctbl0")]
pub const CTBL0: self::Ctbl = self::Ctbl {
    ptr: 0x42e00000u32 as _,
};
#[cfg(feature = "ctbl1")]
pub const CTBL1: self::Ctbl = self::Ctbl {
    ptr: 0x42e10000u32 as _,
};
#[cfg(feature = "ptc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ptc {
    ptr: *mut u8,
}
#[cfg(feature = "ptc")]
pub const PTC: self::Ptc = self::Ptc {
    ptr: 0x42e40000u32 as _,
};
#[cfg(feature = "dac0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dac {
    ptr: *mut u8,
}
#[cfg(feature = "dac0")]
pub const DAC0: self::Dac = self::Dac {
    ptr: 0x42e60000u32 as _,
};
#[cfg(feature = "dac1")]
pub const DAC1: self::Dac = self::Dac {
    ptr: 0x42e70000u32 as _,
};
#[cfg(feature = "sar")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sar {
    ptr: *mut u8,
}
#[cfg(feature = "sar")]
pub const SAR: self::Sar = self::Sar {
    ptr: 0x42e80000u32 as _,
};
#[cfg(feature = "actrlr")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Actrlr {
    ptr: *mut u8,
}
#[cfg(feature = "actrlr")]
pub const ACTRLR: self::Actrlr = self::Actrlr {
    ptr: 0x42ed0000u32 as _,
};
#[cfg(feature = "infra")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Infra {
    ptr: *mut u8,
}
#[cfg(feature = "infra")]
pub const INFRA: self::Infra = self::Infra {
    ptr: 0x42ee0000u32 as _,
};
#[cfg(feature = "lppass_mmio")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct LppassMmio {
    ptr: *mut u8,
}
#[cfg(feature = "lppass_mmio")]
pub const LPPASS_MMIO: self::LppassMmio = self::LppassMmio {
    ptr: 0x42ef0000u32 as _,
};
#[cfg(feature = "ppu_appcpuss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PpuAppcpuss {
    ptr: *mut u8,
}
#[cfg(feature = "ppu_appcpuss")]
pub const PPU_APPCPUSS: self::PpuAppcpuss = self::PpuAppcpuss {
    ptr: 0x44100000u32 as _,
};
#[cfg(feature = "ppu_cm55_0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PpuCm550 {
    ptr: *mut u8,
}
#[cfg(feature = "ppu_cm55_0")]
pub const PPU_CM55_0: self::PpuCm550 = self::PpuCm550 {
    ptr: 0x44101000u32 as _,
};
#[cfg(feature = "pd")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pd {
    ptr: *mut u8,
}
#[cfg(feature = "pd")]
pub const PD: self::Pd = self::Pd {
    ptr: 0x44103000u32 as _,
};
#[cfg(feature = "mxcm55")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mxcm55 {
    ptr: *mut u8,
}
#[cfg(feature = "mxcm55")]
pub const MXCM55: self::Mxcm55 = self::Mxcm55 {
    ptr: 0x44160000u32 as _,
};
#[cfg(feature = "saxi_dmac")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SaxiDmac {
    ptr: *mut u8,
}
#[cfg(feature = "saxi_dmac")]
pub const SAXI_DMAC: self::SaxiDmac = self::SaxiDmac {
    ptr: 0x441a0000u32 as _,
};
#[cfg(feature = "appcpuss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Appcpuss {
    ptr: *mut u8,
}
#[cfg(feature = "appcpuss")]
pub const APPCPUSS: self::Appcpuss = self::Appcpuss {
    ptr: 0x441c0000u32 as _,
};
#[cfg(feature = "ms_ctl")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MsCtl {
    ptr: *mut u8,
}
#[cfg(feature = "ms_ctl")]
pub const MS_CTL: self::MsCtl = self::MsCtl {
    ptr: 0x441c4000u32 as _,
};
#[cfg(feature = "appcpuss_sl_ctl")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AppcpussSlCtl {
    ptr: *mut u8,
}
#[cfg(feature = "appcpuss_sl_ctl")]
pub const APPCPUSS_SL_CTL: self::AppcpussSlCtl = self::AppcpussSlCtl {
    ptr: 0x441c8000u32 as _,
};
#[cfg(feature = "pdm0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdm {
    ptr: *mut u8,
}
#[cfg(feature = "pdm0")]
pub const PDM0: self::Pdm = self::Pdm {
    ptr: 0x44400000u32 as _,
};
#[cfg(feature = "tdm0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tdm {
    ptr: *mut u8,
}
#[cfg(feature = "tdm0")]
pub const TDM0: self::Tdm = self::Tdm {
    ptr: 0x44410000u32 as _,
};
#[cfg(feature = "smif0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Smif {
    ptr: *mut u8,
}
#[cfg(feature = "smif0")]
pub const SMIF0: self::Smif = self::Smif {
    ptr: 0x44440000u32 as _,
};
#[cfg(feature = "smif1")]
pub const SMIF1: self::Smif = self::Smif {
    ptr: 0x44480000u32 as _,
};
#[cfg(feature = "u550")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct U55 {
    ptr: *mut u8,
}
#[cfg(feature = "u550")]
pub const U550: self::U55 = self::U55 {
    ptr: 0x44600000u32 as _,
};
#[cfg(feature = "socmem")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Socmem {
    ptr: *mut u8,
}
#[cfg(feature = "socmem")]
pub const SOCMEM: self::Socmem = self::Socmem {
    ptr: 0x44640000u32 as _,
};
#[cfg(feature = "gfxss")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gfxss {
    ptr: *mut u8,
}
#[cfg(feature = "gfxss")]
pub const GFXSS: self::Gfxss = self::Gfxss {
    ptr: 0x44800000u32 as _,
};
#[cfg(feature = "sdhc0")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdhc {
    ptr: *mut u8,
}
#[cfg(feature = "sdhc0")]
pub const SDHC0: self::Sdhc = self::Sdhc {
    ptr: 0x44810000u32 as _,
};
#[cfg(feature = "sdhc1")]
pub const SDHC1: self::Sdhc = self::Sdhc {
    ptr: 0x44820000u32 as _,
};
#[cfg(feature = "usbhs")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbhs {
    ptr: *mut u8,
}
#[cfg(feature = "usbhs")]
pub const USBHS: self::Usbhs = self::Usbhs {
    ptr: 0x44900000u32 as _,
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
        pub fn IOSS_INTERRUPTS_GPIO_2();
        pub fn IOSS_INTERRUPTS_GPIO_3();
        pub fn IOSS_INTERRUPTS_GPIO_5();
        pub fn IOSS_INTERRUPTS_GPIO_6();
        pub fn IOSS_INTERRUPTS_GPIO_7();
        pub fn IOSS_INTERRUPTS_GPIO_8();
        pub fn IOSS_INTERRUPTS_GPIO_9();
        pub fn IOSS_INTERRUPTS_GPIO_10();
        pub fn IOSS_INTERRUPTS_GPIO_11();
        pub fn IOSS_INTERRUPTS_GPIO_12();
        pub fn IOSS_INTERRUPTS_GPIO_13();
        pub fn IOSS_INTERRUPTS_GPIO_14();
        pub fn IOSS_INTERRUPTS_GPIO_15();
        pub fn IOSS_INTERRUPTS_GPIO_16();
        pub fn IOSS_INTERRUPTS_GPIO_17();
        pub fn IOSS_INTERRUPTS_GPIO_18();
        pub fn IOSS_INTERRUPTS_GPIO_19();
        pub fn IOSS_INTERRUPTS_GPIO_20();
        pub fn IOSS_INTERRUPTS_GPIO_21();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_0();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_2();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_3();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_5();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_6();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_7();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_8();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_9();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_10();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_11();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_12();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_13();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_14();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_15();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_16();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_17();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_18();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_19();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_20();
        pub fn IOSS_INTERRUPTS_SEC_GPIO_21();
        pub fn IOSS_INTERRUPT_VDD();
        pub fn IOSS_INTERRUPT_GPIO();
        pub fn IOSS_INTERRUPT_SEC_GPIO();
        pub fn SCB_0_INTERRUPT();
        pub fn SRSS_INTERRUPT();
        pub fn LPCOMP_INTERRUPT();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_0();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_1();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_2();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_3();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_4();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_5();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_6();
        pub fn M55APPCPUSS_INTERRUPTS_IPC_DPSLP_7();
        pub fn SRSS_INTERRUPT_WDT();
        pub fn SRSS_INTERRUPT_MCWDT_0();
        pub fn SRSS_INTERRUPT_RTC();
        pub fn PASS_INTERRUPT_LPPASS();
        pub fn PASS_INTERRUPT_FIFO();
        pub fn IOSS_INTERRUPTS_GPIO_1();
        pub fn IOSS_INTERRUPTS_GPIO_4();
        pub fn SRSS_INTERRUPT_MAIN_PPU();
        pub fn SRSS_INTERRUPT_SRSS_PD1_PPU();
        pub fn M33SYSCPUSS_INTERRUPT_PPU_SRAMC0();
        pub fn M33SYSCPUSS_INTERRUPT_PPU_SRAMC1();
        pub fn M33SYSCPUSS_INTERRUPT_PPU_CPUSS();
        pub fn MXU55_INTERRUPT_PPU();
        pub fn SOCMEM_INTERRUPT_PPU();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_0();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_1();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_2();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_3();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_4();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_5();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_6();
        pub fn M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_7();
        pub fn MXNNLITE_INTERRUPT_MXNNLITE();
        pub fn M33SYSCPUSS_INTERRUPTS_CM33_0_CTI_0();
        pub fn M33SYSCPUSS_INTERRUPTS_CM33_0_CTI_1();
        pub fn M33SYSCPUSS_INTERRUPT_CM33_0_FP();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_0();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_1();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_2();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_3();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_4();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_5();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_6();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_7();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_8();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_9();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_10();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_11();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_12();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_13();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_14();
        pub fn M33SYSCPUSS_INTERRUPTS_DW0_15();
        pub fn M55APPCPUSS_INTERRUPTS_AXIDMAC_0();
        pub fn M55APPCPUSS_INTERRUPTS_AXIDMAC_1();
        pub fn M55APPCPUSS_INTERRUPTS_AXIDMAC_2();
        pub fn M55APPCPUSS_INTERRUPTS_AXIDMAC_3();
        pub fn SMIF_0_SMIF0_INTERRUPT_NSEC();
        pub fn SMIF_0_SMIF0_INTERRUPT_SEC();
        pub fn SMIF_1_SMIF0_INTERRUPT_NSEC();
        pub fn SMIF_1_SMIF0_INTERRUPT_SEC();
        pub fn CANFD_0_INTERRUPTS0_0();
        pub fn CANFD_0_INTERRUPTS1_0();
        pub fn CANFD_0_INTERRUPTS0_1();
        pub fn CANFD_0_INTERRUPTS1_1();
        pub fn TCPWM_0_INTERRUPTS_0();
        pub fn TCPWM_0_INTERRUPTS_1();
        pub fn TCPWM_0_INTERRUPTS_2();
        pub fn TCPWM_0_INTERRUPTS_3();
        pub fn TCPWM_0_INTERRUPTS_4();
        pub fn TCPWM_0_INTERRUPTS_5();
        pub fn TCPWM_0_INTERRUPTS_6();
        pub fn TCPWM_0_INTERRUPTS_7();
        pub fn TCPWM_0_INTERRUPTS_256();
        pub fn TCPWM_0_INTERRUPTS_257();
        pub fn TCPWM_0_INTERRUPTS_258();
        pub fn TCPWM_0_INTERRUPTS_259();
        pub fn TCPWM_0_INTERRUPTS_260();
        pub fn TCPWM_0_INTERRUPTS_261();
        pub fn TCPWM_0_INTERRUPTS_262();
        pub fn TCPWM_0_INTERRUPTS_263();
        pub fn TCPWM_0_INTERRUPTS_264();
        pub fn TCPWM_0_INTERRUPTS_265();
        pub fn TCPWM_0_INTERRUPTS_266();
        pub fn TCPWM_0_INTERRUPTS_267();
        pub fn TCPWM_0_INTERRUPTS_268();
        pub fn TCPWM_0_INTERRUPTS_269();
        pub fn TCPWM_0_INTERRUPTS_270();
        pub fn TCPWM_0_INTERRUPTS_271();
        pub fn TCPWM_0_INTERRUPTS_272();
        pub fn TCPWM_0_INTERRUPTS_273();
        pub fn TCPWM_0_INTERRUPTS_274();
        pub fn TCPWM_0_INTERRUPTS_275();
        pub fn TCPWM_0_INTERRUPTS_276();
        pub fn TCPWM_0_INTERRUPTS_277();
        pub fn TCPWM_0_INTERRUPTS_278();
        pub fn TCPWM_0_INTERRUPTS_279();
        pub fn SCB_1_INTERRUPT();
        pub fn SCB_2_INTERRUPT();
        pub fn SCB_3_INTERRUPT();
        pub fn SCB_4_INTERRUPT();
        pub fn SCB_5_INTERRUPT();
        pub fn SCB_6_INTERRUPT();
        pub fn SCB_7_INTERRUPT();
        pub fn SCB_8_INTERRUPT();
        pub fn SCB_9_INTERRUPT();
        pub fn SCB_10_INTERRUPT();
        pub fn SCB_11_INTERRUPT();
        pub fn MXU55_INTERRUPT_NPU();
        pub fn SDHC_0_INTERRUPT_GENERAL();
        pub fn SDHC_0_INTERRUPT_WAKEUP();
        pub fn SDHC_1_INTERRUPT_GENERAL();
        pub fn SDHC_1_INTERRUPT_WAKEUP();
        pub fn TDM_0_INTERRUPTS_RX_0();
        pub fn TDM_0_INTERRUPTS_TX_0();
        pub fn TDM_0_INTERRUPTS_RX_1();
        pub fn TDM_0_INTERRUPTS_TX_1();
        pub fn GFXSS_INTERRUPT_GPU();
        pub fn GFXSS_INTERRUPT_DC();
        pub fn GFXSS_INTERRUPT_MIPIDSI();
        pub fn PDM_0_INTERRUPTS_0();
        pub fn PDM_0_INTERRUPTS_1();
        pub fn PDM_0_INTERRUPTS_2();
        pub fn PDM_0_INTERRUPTS_3();
        pub fn PDM_0_INTERRUPTS_4();
        pub fn PDM_0_INTERRUPTS_5();
        pub fn ETH_INTERRUPT_ETH_0();
        pub fn ETH_INTERRUPT_ETH_1();
        pub fn ETH_INTERRUPT_ETH_2();
        pub fn USBHS_INTERRUPT_USBHSCTRL();
        pub fn USBHS_INTERRUPT_USBHSSS();
        pub fn I3C_INTERRUPT();
        pub fn M33SYSCPUSS_INTERRUPT_MSC();
        pub fn CRYPTO_INTERRUPT();
        pub fn M33SYSCPUSS_INTERRUPTS_FAULT_0();
        pub fn M33SYSCPUSS_INTERRUPTS_FAULT_1();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_0();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_1();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_2();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_3();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_4();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_5();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_6();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_7();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_8();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_9();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_10();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_11();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_12();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_13();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_14();
        pub fn M33SYSCPUSS_INTERRUPTS_DW1_15();
    }
}
#[cfg(feature = "rt")]
#[doc(hidden)]
#[link_section = ".vector_table.interrupts"]
#[no_mangle]
pub static __INTERRUPTS: [Vector; 197] = [
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_0,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_2,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_3,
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
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_10,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_11,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_12,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_13,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_14,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_15,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_16,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_17,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_18,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_19,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_20,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_21,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_0,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_2,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_3,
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
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_10,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_11,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_12,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_13,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_14,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_15,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_16,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_17,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_18,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_19,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_20,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_SEC_GPIO_21,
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
        _handler: interrupt_handlers::SRSS_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::LPCOMP_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_0,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_1,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_2,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_3,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_4,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_5,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_6,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_IPC_DPSLP_7,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_WDT,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_MCWDT_0,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_RTC,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_LPPASS,
    },
    Vector {
        _handler: interrupt_handlers::PASS_INTERRUPT_FIFO,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_1,
    },
    Vector {
        _handler: interrupt_handlers::IOSS_INTERRUPTS_GPIO_4,
    },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_MAIN_PPU,
    },
    Vector {
        _handler: interrupt_handlers::SRSS_INTERRUPT_SRSS_PD1_PPU,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPT_PPU_SRAMC0,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPT_PPU_SRAMC1,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPT_PPU_CPUSS,
    },
    Vector {
        _handler: interrupt_handlers::MXU55_INTERRUPT_PPU,
    },
    Vector {
        _handler: interrupt_handlers::SOCMEM_INTERRUPT_PPU,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_0,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_1,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_2,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_3,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_4,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_5,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_6,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_7,
    },
    Vector {
        _handler: interrupt_handlers::MXNNLITE_INTERRUPT_MXNNLITE,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_CM33_0_CTI_0,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_CM33_0_CTI_1,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPT_CM33_0_FP,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_0,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_1,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_2,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_3,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_4,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_5,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_6,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_7,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_8,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_9,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_10,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_11,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_12,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_13,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_14,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW0_15,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_AXIDMAC_0,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_AXIDMAC_1,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_AXIDMAC_2,
    },
    Vector {
        _handler: interrupt_handlers::M55APPCPUSS_INTERRUPTS_AXIDMAC_3,
    },
    Vector {
        _handler: interrupt_handlers::SMIF_0_SMIF0_INTERRUPT_NSEC,
    },
    Vector {
        _handler: interrupt_handlers::SMIF_0_SMIF0_INTERRUPT_SEC,
    },
    Vector {
        _handler: interrupt_handlers::SMIF_1_SMIF0_INTERRUPT_NSEC,
    },
    Vector {
        _handler: interrupt_handlers::SMIF_1_SMIF0_INTERRUPT_SEC,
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
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_4,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_5,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_6,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_7,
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
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_264,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_265,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_266,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_267,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_268,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_269,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_270,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_271,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_272,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_273,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_274,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_275,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_276,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_277,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_278,
    },
    Vector {
        _handler: interrupt_handlers::TCPWM_0_INTERRUPTS_279,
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
        _handler: interrupt_handlers::SCB_6_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_7_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_8_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_9_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_10_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::SCB_11_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::MXU55_INTERRUPT_NPU,
    },
    Vector {
        _handler: interrupt_handlers::SDHC_0_INTERRUPT_GENERAL,
    },
    Vector {
        _handler: interrupt_handlers::SDHC_0_INTERRUPT_WAKEUP,
    },
    Vector {
        _handler: interrupt_handlers::SDHC_1_INTERRUPT_GENERAL,
    },
    Vector {
        _handler: interrupt_handlers::SDHC_1_INTERRUPT_WAKEUP,
    },
    Vector {
        _handler: interrupt_handlers::TDM_0_INTERRUPTS_RX_0,
    },
    Vector {
        _handler: interrupt_handlers::TDM_0_INTERRUPTS_TX_0,
    },
    Vector {
        _handler: interrupt_handlers::TDM_0_INTERRUPTS_RX_1,
    },
    Vector {
        _handler: interrupt_handlers::TDM_0_INTERRUPTS_TX_1,
    },
    Vector {
        _handler: interrupt_handlers::GFXSS_INTERRUPT_GPU,
    },
    Vector {
        _handler: interrupt_handlers::GFXSS_INTERRUPT_DC,
    },
    Vector {
        _handler: interrupt_handlers::GFXSS_INTERRUPT_MIPIDSI,
    },
    Vector {
        _handler: interrupt_handlers::PDM_0_INTERRUPTS_0,
    },
    Vector {
        _handler: interrupt_handlers::PDM_0_INTERRUPTS_1,
    },
    Vector {
        _handler: interrupt_handlers::PDM_0_INTERRUPTS_2,
    },
    Vector {
        _handler: interrupt_handlers::PDM_0_INTERRUPTS_3,
    },
    Vector {
        _handler: interrupt_handlers::PDM_0_INTERRUPTS_4,
    },
    Vector {
        _handler: interrupt_handlers::PDM_0_INTERRUPTS_5,
    },
    Vector {
        _handler: interrupt_handlers::ETH_INTERRUPT_ETH_0,
    },
    Vector {
        _handler: interrupt_handlers::ETH_INTERRUPT_ETH_1,
    },
    Vector {
        _handler: interrupt_handlers::ETH_INTERRUPT_ETH_2,
    },
    Vector {
        _handler: interrupt_handlers::USBHS_INTERRUPT_USBHSCTRL,
    },
    Vector {
        _handler: interrupt_handlers::USBHS_INTERRUPT_USBHSSS,
    },
    Vector {
        _handler: interrupt_handlers::I3C_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPT_MSC,
    },
    Vector {
        _handler: interrupt_handlers::CRYPTO_INTERRUPT,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_FAULT_0,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_FAULT_1,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_0,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_1,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_2,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_3,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_4,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_5,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_6,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_7,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_8,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_9,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_10,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_11,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_12,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_13,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_14,
    },
    Vector {
        _handler: interrupt_handlers::M33SYSCPUSS_INTERRUPTS_DW1_15,
    },
];
#[doc = "Enumeration of all the interrupts."]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Interrupt {
    #[doc = "GPIO Port Interrupt #0"]
    IOSS_INTERRUPTS_GPIO_0 = 0,

    #[doc = "GPIO Port Interrupt #2"]
    IOSS_INTERRUPTS_GPIO_2 = 1,

    #[doc = "GPIO Port Interrupt #3"]
    IOSS_INTERRUPTS_GPIO_3 = 2,

    #[doc = "GPIO Port Interrupt #5"]
    IOSS_INTERRUPTS_GPIO_5 = 3,

    #[doc = "GPIO Port Interrupt #6"]
    IOSS_INTERRUPTS_GPIO_6 = 4,

    #[doc = "GPIO Port Interrupt #7"]
    IOSS_INTERRUPTS_GPIO_7 = 5,

    #[doc = "GPIO Port Interrupt #8"]
    IOSS_INTERRUPTS_GPIO_8 = 6,

    #[doc = "GPIO Port Interrupt #9"]
    IOSS_INTERRUPTS_GPIO_9 = 7,

    #[doc = "GPIO Port Interrupt #10"]
    IOSS_INTERRUPTS_GPIO_10 = 8,

    #[doc = "GPIO Port Interrupt #11"]
    IOSS_INTERRUPTS_GPIO_11 = 9,

    #[doc = "GPIO Port Interrupt #12"]
    IOSS_INTERRUPTS_GPIO_12 = 10,

    #[doc = "GPIO Port Interrupt #13"]
    IOSS_INTERRUPTS_GPIO_13 = 11,

    #[doc = "GPIO Port Interrupt #14"]
    IOSS_INTERRUPTS_GPIO_14 = 12,

    #[doc = "GPIO Port Interrupt #15"]
    IOSS_INTERRUPTS_GPIO_15 = 13,

    #[doc = "GPIO Port Interrupt #16"]
    IOSS_INTERRUPTS_GPIO_16 = 14,

    #[doc = "GPIO Port Interrupt #17"]
    IOSS_INTERRUPTS_GPIO_17 = 15,

    #[doc = "GPIO Port Interrupt #18"]
    IOSS_INTERRUPTS_GPIO_18 = 16,

    #[doc = "GPIO Port Interrupt #19"]
    IOSS_INTERRUPTS_GPIO_19 = 17,

    #[doc = "GPIO Port Interrupt #20"]
    IOSS_INTERRUPTS_GPIO_20 = 18,

    #[doc = "GPIO Port Interrupt #21"]
    IOSS_INTERRUPTS_GPIO_21 = 19,

    #[doc = "GPIO Port Secure Interrupt #0"]
    IOSS_INTERRUPTS_SEC_GPIO_0 = 20,

    #[doc = "GPIO Port Secure Interrupt #2"]
    IOSS_INTERRUPTS_SEC_GPIO_2 = 21,

    #[doc = "GPIO Port Secure Interrupt #3"]
    IOSS_INTERRUPTS_SEC_GPIO_3 = 22,

    #[doc = "GPIO Port Secure Interrupt #5"]
    IOSS_INTERRUPTS_SEC_GPIO_5 = 23,

    #[doc = "GPIO Port Secure Interrupt #6"]
    IOSS_INTERRUPTS_SEC_GPIO_6 = 24,

    #[doc = "GPIO Port Secure Interrupt #7"]
    IOSS_INTERRUPTS_SEC_GPIO_7 = 25,

    #[doc = "GPIO Port Secure Interrupt #8"]
    IOSS_INTERRUPTS_SEC_GPIO_8 = 26,

    #[doc = "GPIO Port Secure Interrupt #9"]
    IOSS_INTERRUPTS_SEC_GPIO_9 = 27,

    #[doc = "GPIO Port Secure Interrupt #10"]
    IOSS_INTERRUPTS_SEC_GPIO_10 = 28,

    #[doc = "GPIO Port Secure Interrupt #11"]
    IOSS_INTERRUPTS_SEC_GPIO_11 = 29,

    #[doc = "GPIO Port Secure Interrupt #12"]
    IOSS_INTERRUPTS_SEC_GPIO_12 = 30,

    #[doc = "GPIO Port Secure Interrupt #13"]
    IOSS_INTERRUPTS_SEC_GPIO_13 = 31,

    #[doc = "GPIO Port Secure Interrupt #14"]
    IOSS_INTERRUPTS_SEC_GPIO_14 = 32,

    #[doc = "GPIO Port Secure Interrupt #15"]
    IOSS_INTERRUPTS_SEC_GPIO_15 = 33,

    #[doc = "GPIO Port Secure Interrupt #16"]
    IOSS_INTERRUPTS_SEC_GPIO_16 = 34,

    #[doc = "GPIO Port Secure Interrupt #17"]
    IOSS_INTERRUPTS_SEC_GPIO_17 = 35,

    #[doc = "GPIO Port Secure Interrupt #18"]
    IOSS_INTERRUPTS_SEC_GPIO_18 = 36,

    #[doc = "GPIO Port Secure Interrupt #19"]
    IOSS_INTERRUPTS_SEC_GPIO_19 = 37,

    #[doc = "GPIO Port Secure Interrupt #20"]
    IOSS_INTERRUPTS_SEC_GPIO_20 = 38,

    #[doc = "GPIO Port Secure Interrupt #21"]
    IOSS_INTERRUPTS_SEC_GPIO_21 = 39,

    #[doc = "GPIO Supply Detect Interrupt"]
    IOSS_INTERRUPT_VDD = 40,

    #[doc = "GPIO All Ports"]
    IOSS_INTERRUPT_GPIO = 41,

    #[doc = "GPIO All Ports - Secured version"]
    IOSS_INTERRUPT_SEC_GPIO = 42,

    #[doc = "Serial Communication Block #0 (DeepSleep capable)"]
    SCB_0_INTERRUPT = 43,

    #[doc = "Other combined Interrupts for srss (LVD, CLKCAL)"]
    SRSS_INTERRUPT = 44,

    #[doc = "LPCOMP"]
    LPCOMP_INTERRUPT = 45,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #0"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_0 = 46,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #1"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_1 = 47,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #2"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_2 = 48,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #3"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_3 = 49,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #4"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_4 = 50,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #5"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_5 = 51,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #6"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_6 = 52,

    #[doc = "m55appcpuss Inter Process Communication Interrupt #7"]
    M55APPCPUSS_INTERRUPTS_IPC_DPSLP_7 = 53,

    #[doc = "Interrupt for WDT"]
    SRSS_INTERRUPT_WDT = 54,

    #[doc = "Interrupt for MCWDT\\[\\]"]
    SRSS_INTERRUPT_MCWDT_0 = 55,

    #[doc = "Interrupt for RTC"]
    SRSS_INTERRUPT_RTC = 56,

    #[doc = "LPPASS interrupt"]
    PASS_INTERRUPT_LPPASS = 57,

    #[doc = "LPPASS FIFO interrupt"]
    PASS_INTERRUPT_FIFO = 58,

    #[doc = "GPIO Port Interrupt #1 (SMIF0)"]
    IOSS_INTERRUPTS_GPIO_1 = 59,

    #[doc = "GPIO Port Interrupt #4 (SMIF1)"]
    IOSS_INTERRUPTS_GPIO_4 = 60,

    #[doc = "Interrupt from Main PPU"]
    SRSS_INTERRUPT_MAIN_PPU = 63,

    #[doc = "Interrupt from PD1 PPU"]
    SRSS_INTERRUPT_SRSS_PD1_PPU = 64,

    #[doc = "PPU SRAM0"]
    M33SYSCPUSS_INTERRUPT_PPU_SRAMC0 = 65,

    #[doc = "PPU SRAM1"]
    M33SYSCPUSS_INTERRUPT_PPU_SRAMC1 = 66,

    #[doc = "cpuss\\[0\\] PPU Interrupt"]
    M33SYSCPUSS_INTERRUPT_PPU_CPUSS = 67,

    #[doc = "Interrupt requests of mxu55.PPU"]
    MXU55_INTERRUPT_PPU = 68,

    #[doc = "Interrupt requests of socmem.PPU"]
    SOCMEM_INTERRUPT_PPU = 69,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #0"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_0 = 70,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #1"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_1 = 71,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #2"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_2 = 72,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #3"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_3 = 73,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #4"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_4 = 74,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #5"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_5 = 75,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #6"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_6 = 76,

    #[doc = "m33syscpuss Inter Process Communication Interrupt #7"]
    M33SYSCPUSS_INTERRUPTS_IPC_DPSLP_7 = 77,

    #[doc = "Interrupt of MXNNLITE"]
    MXNNLITE_INTERRUPT_MXNNLITE = 78,
    M33SYSCPUSS_INTERRUPTS_CM33_0_CTI_0 = 79,
    M33SYSCPUSS_INTERRUPTS_CM33_0_CTI_1 = 80,

    #[doc = "CM33 0 Floating Point Interrupt"]
    M33SYSCPUSS_INTERRUPT_CM33_0_FP = 81,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #0"]
    M33SYSCPUSS_INTERRUPTS_DW0_0 = 82,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #1"]
    M33SYSCPUSS_INTERRUPTS_DW0_1 = 83,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #2"]
    M33SYSCPUSS_INTERRUPTS_DW0_2 = 84,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #3"]
    M33SYSCPUSS_INTERRUPTS_DW0_3 = 85,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #4"]
    M33SYSCPUSS_INTERRUPTS_DW0_4 = 86,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #5"]
    M33SYSCPUSS_INTERRUPTS_DW0_5 = 87,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #6"]
    M33SYSCPUSS_INTERRUPTS_DW0_6 = 88,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #7"]
    M33SYSCPUSS_INTERRUPTS_DW0_7 = 89,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #8"]
    M33SYSCPUSS_INTERRUPTS_DW0_8 = 90,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #9"]
    M33SYSCPUSS_INTERRUPTS_DW0_9 = 91,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #10"]
    M33SYSCPUSS_INTERRUPTS_DW0_10 = 92,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #11"]
    M33SYSCPUSS_INTERRUPTS_DW0_11 = 93,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #12"]
    M33SYSCPUSS_INTERRUPTS_DW0_12 = 94,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #13"]
    M33SYSCPUSS_INTERRUPTS_DW0_13 = 95,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #14"]
    M33SYSCPUSS_INTERRUPTS_DW0_14 = 96,

    #[doc = "cpuss\\[0\\] DataWire #0, Channel #15"]
    M33SYSCPUSS_INTERRUPTS_DW0_15 = 97,
    M55APPCPUSS_INTERRUPTS_AXIDMAC_0 = 98,
    M55APPCPUSS_INTERRUPTS_AXIDMAC_1 = 99,
    M55APPCPUSS_INTERRUPTS_AXIDMAC_2 = 100,
    M55APPCPUSS_INTERRUPTS_AXIDMAC_3 = 101,

    #[doc = "SMIF0 Port0 non-secure interrupt"]
    SMIF_0_SMIF0_INTERRUPT_NSEC = 102,

    #[doc = "SMIF0 Port0 secure interrupt"]
    SMIF_0_SMIF0_INTERRUPT_SEC = 103,

    #[doc = "SMIF1 Port0 non-secure interrupt"]
    SMIF_1_SMIF0_INTERRUPT_NSEC = 104,

    #[doc = "SMIF1 Port0 secure interrupt"]
    SMIF_1_SMIF0_INTERRUPT_SEC = 105,

    #[doc = "CAN #0, Interrupt0, Channel#0"]
    CANFD_0_INTERRUPTS0_0 = 106,

    #[doc = "CAN #0, Interrupt1, Channel#0"]
    CANFD_0_INTERRUPTS1_0 = 107,

    #[doc = "CAN #0, Interrupt0, Channel#1"]
    CANFD_0_INTERRUPTS0_1 = 108,

    #[doc = "CAN #0, Interrupt1, Channel#1"]
    CANFD_0_INTERRUPTS1_1 = 109,

    #[doc = "TCPWM, 32-bit Counter #0"]
    TCPWM_0_INTERRUPTS_0 = 110,

    #[doc = "TCPWM, 32-bit Counter #1"]
    TCPWM_0_INTERRUPTS_1 = 111,

    #[doc = "TCPWM, 32-bit Counter #2"]
    TCPWM_0_INTERRUPTS_2 = 112,

    #[doc = "TCPWM, 32-bit Counter #3"]
    TCPWM_0_INTERRUPTS_3 = 113,

    #[doc = "TCPWM, 32-bit Counter #4"]
    TCPWM_0_INTERRUPTS_4 = 114,

    #[doc = "TCPWM, 32-bit Counter #5"]
    TCPWM_0_INTERRUPTS_5 = 115,

    #[doc = "TCPWM, 32-bit Counter #6"]
    TCPWM_0_INTERRUPTS_6 = 116,

    #[doc = "TCPWM, 32-bit Counter #7"]
    TCPWM_0_INTERRUPTS_7 = 117,

    #[doc = "TCPWM, 16-bit Counter #0"]
    TCPWM_0_INTERRUPTS_256 = 118,

    #[doc = "TCPWM, 16-bit Counter #1"]
    TCPWM_0_INTERRUPTS_257 = 119,

    #[doc = "TCPWM, 16-bit Counter #2"]
    TCPWM_0_INTERRUPTS_258 = 120,

    #[doc = "TCPWM, 16-bit Counter #3"]
    TCPWM_0_INTERRUPTS_259 = 121,

    #[doc = "TCPWM, 16-bit Counter #4"]
    TCPWM_0_INTERRUPTS_260 = 122,

    #[doc = "TCPWM, 16-bit Counter #5"]
    TCPWM_0_INTERRUPTS_261 = 123,

    #[doc = "TCPWM, 16-bit Counter #6"]
    TCPWM_0_INTERRUPTS_262 = 124,

    #[doc = "TCPWM, 16-bit Counter #7"]
    TCPWM_0_INTERRUPTS_263 = 125,

    #[doc = "TCPWM, 16-bit Counter #8"]
    TCPWM_0_INTERRUPTS_264 = 126,

    #[doc = "TCPWM, 16-bit Counter #9"]
    TCPWM_0_INTERRUPTS_265 = 127,

    #[doc = "TCPWM, 16-bit Counter #10"]
    TCPWM_0_INTERRUPTS_266 = 128,

    #[doc = "TCPWM, 16-bit Counter #11"]
    TCPWM_0_INTERRUPTS_267 = 129,

    #[doc = "TCPWM, 16-bit Counter #12"]
    TCPWM_0_INTERRUPTS_268 = 130,

    #[doc = "TCPWM, 16-bit Counter #13"]
    TCPWM_0_INTERRUPTS_269 = 131,

    #[doc = "TCPWM, 16-bit Counter #14"]
    TCPWM_0_INTERRUPTS_270 = 132,

    #[doc = "TCPWM, 16-bit Counter #15"]
    TCPWM_0_INTERRUPTS_271 = 133,

    #[doc = "TCPWM, 16-bit Counter #16"]
    TCPWM_0_INTERRUPTS_272 = 134,

    #[doc = "TCPWM, 16-bit Counter #17"]
    TCPWM_0_INTERRUPTS_273 = 135,

    #[doc = "TCPWM, 16-bit Counter #18"]
    TCPWM_0_INTERRUPTS_274 = 136,

    #[doc = "TCPWM, 16-bit Counter #19"]
    TCPWM_0_INTERRUPTS_275 = 137,

    #[doc = "TCPWM, 16-bit Counter #20"]
    TCPWM_0_INTERRUPTS_276 = 138,

    #[doc = "TCPWM, 16-bit Counter #21"]
    TCPWM_0_INTERRUPTS_277 = 139,

    #[doc = "TCPWM, 16-bit Counter #22"]
    TCPWM_0_INTERRUPTS_278 = 140,

    #[doc = "TCPWM, 16-bit Counter #23"]
    TCPWM_0_INTERRUPTS_279 = 141,

    #[doc = "SCB#1 Interrupt"]
    SCB_1_INTERRUPT = 142,

    #[doc = "SCB#2 Interrupt"]
    SCB_2_INTERRUPT = 143,

    #[doc = "SCB#3 Interrupt"]
    SCB_3_INTERRUPT = 144,

    #[doc = "SCB#4 Interrupt"]
    SCB_4_INTERRUPT = 145,

    #[doc = "SCB#5 Interrupt"]
    SCB_5_INTERRUPT = 146,

    #[doc = "SCB#6 Interrupt"]
    SCB_6_INTERRUPT = 147,

    #[doc = "SCB#7 Interrupt"]
    SCB_7_INTERRUPT = 148,

    #[doc = "SCB#8 Interrupt"]
    SCB_8_INTERRUPT = 149,

    #[doc = "SCB#9 Interrupt"]
    SCB_9_INTERRUPT = 150,

    #[doc = "SCB#10 Interrupt"]
    SCB_10_INTERRUPT = 151,

    #[doc = "SCB#11 Interrupt"]
    SCB_11_INTERRUPT = 152,

    #[doc = "Interrupt requests of armu55 (NPU)"]
    MXU55_INTERRUPT_NPU = 153,

    #[doc = "SDHC0"]
    SDHC_0_INTERRUPT_GENERAL = 154,

    #[doc = "SDHC0"]
    SDHC_0_INTERRUPT_WAKEUP = 155,

    #[doc = "SDHC1"]
    SDHC_1_INTERRUPT_GENERAL = 156,

    #[doc = "SDHC1"]
    SDHC_1_INTERRUPT_WAKEUP = 157,

    #[doc = "TDM0 Audio interrupt RX Structure#0"]
    TDM_0_INTERRUPTS_RX_0 = 158,

    #[doc = "TDM0 Audio interrupt TX Structure#0"]
    TDM_0_INTERRUPTS_TX_0 = 159,

    #[doc = "TDM0 Audio interrupt RX Structure#1"]
    TDM_0_INTERRUPTS_RX_1 = 160,

    #[doc = "TDM0 Audio interrupt TX Structure#1"]
    TDM_0_INTERRUPTS_TX_1 = 161,

    #[doc = "Interrupt from GPU."]
    GFXSS_INTERRUPT_GPU = 162,

    #[doc = "Interrupt from DC."]
    GFXSS_INTERRUPT_DC = 163,

    #[doc = "Interrupt from MIPIDSI."]
    GFXSS_INTERRUPT_MIPIDSI = 164,

    #[doc = "PDM interrupt Structure#0"]
    PDM_0_INTERRUPTS_0 = 165,

    #[doc = "PDM interrupt Structure#1"]
    PDM_0_INTERRUPTS_1 = 166,

    #[doc = "PDM interrupt Structure#2"]
    PDM_0_INTERRUPTS_2 = 167,

    #[doc = "PDM interrupt Structure#3"]
    PDM_0_INTERRUPTS_3 = 168,

    #[doc = "PDM interrupt Structure#4"]
    PDM_0_INTERRUPTS_4 = 169,

    #[doc = "PDM interrupt Structure#5"]
    PDM_0_INTERRUPTS_5 = 170,

    #[doc = "ETH Interrupt#0"]
    ETH_INTERRUPT_ETH_0 = 171,

    #[doc = "ETH Interrupt#1"]
    ETH_INTERRUPT_ETH_1 = 172,

    #[doc = "ETH Interrupt#2"]
    ETH_INTERRUPT_ETH_2 = 173,

    #[doc = "Interrupt of Controller core"]
    USBHS_INTERRUPT_USBHSCTRL = 174,

    #[doc = "Interrupt of Subsystem"]
    USBHS_INTERRUPT_USBHSSS = 175,

    #[doc = "I3C Interrupt"]
    I3C_INTERRUPT = 176,
    M33SYSCPUSS_INTERRUPT_MSC = 177,

    #[doc = "Crypto Interrupt"]
    CRYPTO_INTERRUPT = 178,
    M33SYSCPUSS_INTERRUPTS_FAULT_0 = 179,
    M33SYSCPUSS_INTERRUPTS_FAULT_1 = 180,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #0"]
    M33SYSCPUSS_INTERRUPTS_DW1_0 = 181,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #1"]
    M33SYSCPUSS_INTERRUPTS_DW1_1 = 182,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #2"]
    M33SYSCPUSS_INTERRUPTS_DW1_2 = 183,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #3"]
    M33SYSCPUSS_INTERRUPTS_DW1_3 = 184,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #4"]
    M33SYSCPUSS_INTERRUPTS_DW1_4 = 185,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #5"]
    M33SYSCPUSS_INTERRUPTS_DW1_5 = 186,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #6"]
    M33SYSCPUSS_INTERRUPTS_DW1_6 = 187,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #7"]
    M33SYSCPUSS_INTERRUPTS_DW1_7 = 188,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #8"]
    M33SYSCPUSS_INTERRUPTS_DW1_8 = 189,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #9"]
    M33SYSCPUSS_INTERRUPTS_DW1_9 = 190,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #10"]
    M33SYSCPUSS_INTERRUPTS_DW1_10 = 191,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #11"]
    M33SYSCPUSS_INTERRUPTS_DW1_11 = 192,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #12"]
    M33SYSCPUSS_INTERRUPTS_DW1_12 = 193,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #13"]
    M33SYSCPUSS_INTERRUPTS_DW1_13 = 194,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #14"]
    M33SYSCPUSS_INTERRUPTS_DW1_14 = 195,

    #[doc = "cpuss\\[0\\] DataWire #1, Channel #15"]
    M33SYSCPUSS_INTERRUPTS_DW1_15 = 196,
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
    #[cfg(feature = "peri0")]
    pub PERI0: self::Peri,
    #[cfg(feature = "peri1")]
    pub PERI1: self::Peri,
    #[cfg(feature = "ppc0")]
    pub PPC0: self::Ppc,
    #[cfg(feature = "ppc1")]
    pub PPC1: self::Ppc,
    #[cfg(feature = "peri_pclk0")]
    pub PERI_PCLK0: self::PeriPclk,
    #[cfg(feature = "peri_pclk1")]
    pub PERI_PCLK1: self::PeriPclk,
    #[cfg(feature = "rramc0")]
    pub RRAMC0: self::Rramc,
    #[cfg(feature = "ramc_ppu0")]
    pub RAMC_PPU0: self::RamcPpu,
    #[cfg(feature = "ramc_ppu1")]
    pub RAMC_PPU1: self::RamcPpu,
    #[cfg(feature = "icache0")]
    pub ICACHE0: self::Icache,
    #[cfg(feature = "cpuss_ppu")]
    pub CPUSS_PPU: self::CpussPpu,
    #[cfg(feature = "ramc0")]
    pub RAMC0: self::Ramc,
    #[cfg(feature = "ramc1")]
    pub RAMC1: self::Ramc,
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
    #[cfg(feature = "ipc0")]
    pub IPC0: self::Ipc,
    #[cfg(feature = "ipc1")]
    pub IPC1: self::Ipc,
    #[cfg(feature = "fault")]
    pub FAULT: self::Fault,
    #[cfg(feature = "srss")]
    pub SRSS: self::Srss,
    #[cfg(feature = "pwrmode")]
    pub PWRMODE: self::Pwrmode,
    #[cfg(feature = "rtc")]
    pub RTC: self::Rtc,
    #[cfg(feature = "debug600")]
    pub DEBUG600: self::Debug600,
    #[cfg(feature = "m0seccpuss_status")]
    pub M0SECCPUSS_STATUS: self::M0SeccpussStatus,
    #[cfg(feature = "crypto")]
    pub CRYPTO: self::Crypto,
    #[cfg(feature = "hsiom")]
    pub HSIOM: self::Hsiom,
    #[cfg(feature = "gpio")]
    pub GPIO: self::Gpio,
    #[cfg(feature = "smartio")]
    pub SMARTIO: self::Smartio,
    #[cfg(feature = "canfd0")]
    pub CANFD0: self::Canfd,
    #[cfg(feature = "tcpwm0")]
    pub TCPWM0: self::Tcpwm,
    #[cfg(feature = "lpcomp")]
    pub LPCOMP: self::Lpcomp,
    #[cfg(feature = "scb0")]
    pub SCB0: self::Scb,
    #[cfg(feature = "scb2")]
    pub SCB2: self::Scb,
    #[cfg(feature = "scb3")]
    pub SCB3: self::Scb,
    #[cfg(feature = "scb4")]
    pub SCB4: self::Scb,
    #[cfg(feature = "scb5")]
    pub SCB5: self::Scb,
    #[cfg(feature = "scb6")]
    pub SCB6: self::Scb,
    #[cfg(feature = "scb7")]
    pub SCB7: self::Scb,
    #[cfg(feature = "scb8")]
    pub SCB8: self::Scb,
    #[cfg(feature = "scb9")]
    pub SCB9: self::Scb,
    #[cfg(feature = "scb10")]
    pub SCB10: self::Scb,
    #[cfg(feature = "scb11")]
    pub SCB11: self::Scb,
    #[cfg(feature = "scb1")]
    pub SCB1: self::Scb,
    #[cfg(feature = "i3c")]
    pub I3C: self::I3C,
    #[cfg(feature = "eth0")]
    pub ETH0: self::Eth,
    #[cfg(feature = "mxnnlite_2_0")]
    pub MXNNLITE_2_0: self::Mxnnlite20,
    #[cfg(feature = "ctbl0")]
    pub CTBL0: self::Ctbl,
    #[cfg(feature = "ctbl1")]
    pub CTBL1: self::Ctbl,
    #[cfg(feature = "ptc")]
    pub PTC: self::Ptc,
    #[cfg(feature = "dac0")]
    pub DAC0: self::Dac,
    #[cfg(feature = "dac1")]
    pub DAC1: self::Dac,
    #[cfg(feature = "sar")]
    pub SAR: self::Sar,
    #[cfg(feature = "actrlr")]
    pub ACTRLR: self::Actrlr,
    #[cfg(feature = "infra")]
    pub INFRA: self::Infra,
    #[cfg(feature = "lppass_mmio")]
    pub LPPASS_MMIO: self::LppassMmio,
    #[cfg(feature = "ppu_appcpuss")]
    pub PPU_APPCPUSS: self::PpuAppcpuss,
    #[cfg(feature = "ppu_cm55_0")]
    pub PPU_CM55_0: self::PpuCm550,
    #[cfg(feature = "pd")]
    pub PD: self::Pd,
    #[cfg(feature = "mxcm55")]
    pub MXCM55: self::Mxcm55,
    #[cfg(feature = "saxi_dmac")]
    pub SAXI_DMAC: self::SaxiDmac,
    #[cfg(feature = "appcpuss")]
    pub APPCPUSS: self::Appcpuss,
    #[cfg(feature = "ms_ctl")]
    pub MS_CTL: self::MsCtl,
    #[cfg(feature = "appcpuss_sl_ctl")]
    pub APPCPUSS_SL_CTL: self::AppcpussSlCtl,
    #[cfg(feature = "pdm0")]
    pub PDM0: self::Pdm,
    #[cfg(feature = "tdm0")]
    pub TDM0: self::Tdm,
    #[cfg(feature = "smif0")]
    pub SMIF0: self::Smif,
    #[cfg(feature = "smif1")]
    pub SMIF1: self::Smif,
    #[cfg(feature = "u550")]
    pub U550: self::U55,
    #[cfg(feature = "socmem")]
    pub SOCMEM: self::Socmem,
    #[cfg(feature = "gfxss")]
    pub GFXSS: self::Gfxss,
    #[cfg(feature = "sdhc0")]
    pub SDHC0: self::Sdhc,
    #[cfg(feature = "sdhc1")]
    pub SDHC1: self::Sdhc,
    #[cfg(feature = "usbhs")]
    pub USBHS: self::Usbhs,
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
            #[cfg(feature = "peri0")]
            PERI0: crate::PERI0,
            #[cfg(feature = "peri1")]
            PERI1: crate::PERI1,
            #[cfg(feature = "ppc0")]
            PPC0: crate::PPC0,
            #[cfg(feature = "ppc1")]
            PPC1: crate::PPC1,
            #[cfg(feature = "peri_pclk0")]
            PERI_PCLK0: crate::PERI_PCLK0,
            #[cfg(feature = "peri_pclk1")]
            PERI_PCLK1: crate::PERI_PCLK1,
            #[cfg(feature = "rramc0")]
            RRAMC0: crate::RRAMC0,
            #[cfg(feature = "ramc_ppu0")]
            RAMC_PPU0: crate::RAMC_PPU0,
            #[cfg(feature = "ramc_ppu1")]
            RAMC_PPU1: crate::RAMC_PPU1,
            #[cfg(feature = "icache0")]
            ICACHE0: crate::ICACHE0,
            #[cfg(feature = "cpuss_ppu")]
            CPUSS_PPU: crate::CPUSS_PPU,
            #[cfg(feature = "ramc0")]
            RAMC0: crate::RAMC0,
            #[cfg(feature = "ramc1")]
            RAMC1: crate::RAMC1,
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
            #[cfg(feature = "ipc0")]
            IPC0: crate::IPC0,
            #[cfg(feature = "ipc1")]
            IPC1: crate::IPC1,
            #[cfg(feature = "fault")]
            FAULT: crate::FAULT,
            #[cfg(feature = "srss")]
            SRSS: crate::SRSS,
            #[cfg(feature = "pwrmode")]
            PWRMODE: crate::PWRMODE,
            #[cfg(feature = "rtc")]
            RTC: crate::RTC,
            #[cfg(feature = "debug600")]
            DEBUG600: crate::DEBUG600,
            #[cfg(feature = "m0seccpuss_status")]
            M0SECCPUSS_STATUS: crate::M0SECCPUSS_STATUS,
            #[cfg(feature = "crypto")]
            CRYPTO: crate::CRYPTO,
            #[cfg(feature = "hsiom")]
            HSIOM: crate::HSIOM,
            #[cfg(feature = "gpio")]
            GPIO: crate::GPIO,
            #[cfg(feature = "smartio")]
            SMARTIO: crate::SMARTIO,
            #[cfg(feature = "canfd0")]
            CANFD0: crate::CANFD0,
            #[cfg(feature = "tcpwm0")]
            TCPWM0: crate::TCPWM0,
            #[cfg(feature = "lpcomp")]
            LPCOMP: crate::LPCOMP,
            #[cfg(feature = "scb0")]
            SCB0: crate::SCB0,
            #[cfg(feature = "scb2")]
            SCB2: crate::SCB2,
            #[cfg(feature = "scb3")]
            SCB3: crate::SCB3,
            #[cfg(feature = "scb4")]
            SCB4: crate::SCB4,
            #[cfg(feature = "scb5")]
            SCB5: crate::SCB5,
            #[cfg(feature = "scb6")]
            SCB6: crate::SCB6,
            #[cfg(feature = "scb7")]
            SCB7: crate::SCB7,
            #[cfg(feature = "scb8")]
            SCB8: crate::SCB8,
            #[cfg(feature = "scb9")]
            SCB9: crate::SCB9,
            #[cfg(feature = "scb10")]
            SCB10: crate::SCB10,
            #[cfg(feature = "scb11")]
            SCB11: crate::SCB11,
            #[cfg(feature = "scb1")]
            SCB1: crate::SCB1,
            #[cfg(feature = "i3c")]
            I3C: crate::I3C,
            #[cfg(feature = "eth0")]
            ETH0: crate::ETH0,
            #[cfg(feature = "mxnnlite_2_0")]
            MXNNLITE_2_0: crate::MXNNLITE_2_0,
            #[cfg(feature = "ctbl0")]
            CTBL0: crate::CTBL0,
            #[cfg(feature = "ctbl1")]
            CTBL1: crate::CTBL1,
            #[cfg(feature = "ptc")]
            PTC: crate::PTC,
            #[cfg(feature = "dac0")]
            DAC0: crate::DAC0,
            #[cfg(feature = "dac1")]
            DAC1: crate::DAC1,
            #[cfg(feature = "sar")]
            SAR: crate::SAR,
            #[cfg(feature = "actrlr")]
            ACTRLR: crate::ACTRLR,
            #[cfg(feature = "infra")]
            INFRA: crate::INFRA,
            #[cfg(feature = "lppass_mmio")]
            LPPASS_MMIO: crate::LPPASS_MMIO,
            #[cfg(feature = "ppu_appcpuss")]
            PPU_APPCPUSS: crate::PPU_APPCPUSS,
            #[cfg(feature = "ppu_cm55_0")]
            PPU_CM55_0: crate::PPU_CM55_0,
            #[cfg(feature = "pd")]
            PD: crate::PD,
            #[cfg(feature = "mxcm55")]
            MXCM55: crate::MXCM55,
            #[cfg(feature = "saxi_dmac")]
            SAXI_DMAC: crate::SAXI_DMAC,
            #[cfg(feature = "appcpuss")]
            APPCPUSS: crate::APPCPUSS,
            #[cfg(feature = "ms_ctl")]
            MS_CTL: crate::MS_CTL,
            #[cfg(feature = "appcpuss_sl_ctl")]
            APPCPUSS_SL_CTL: crate::APPCPUSS_SL_CTL,
            #[cfg(feature = "pdm0")]
            PDM0: crate::PDM0,
            #[cfg(feature = "tdm0")]
            TDM0: crate::TDM0,
            #[cfg(feature = "smif0")]
            SMIF0: crate::SMIF0,
            #[cfg(feature = "smif1")]
            SMIF1: crate::SMIF1,
            #[cfg(feature = "u550")]
            U550: crate::U550,
            #[cfg(feature = "socmem")]
            SOCMEM: crate::SOCMEM,
            #[cfg(feature = "gfxss")]
            GFXSS: crate::GFXSS,
            #[cfg(feature = "sdhc0")]
            SDHC0: crate::SDHC0,
            #[cfg(feature = "sdhc1")]
            SDHC1: crate::SDHC1,
            #[cfg(feature = "usbhs")]
            USBHS: crate::USBHS,
        }
    }
}
