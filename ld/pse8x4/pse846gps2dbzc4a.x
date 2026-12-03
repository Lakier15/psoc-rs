/* On-chip memory of PSE846GPS2DBZC4A, from the ModusToolbox device headers (CY_RRAM_*, CY_SRAM_*,
   CY_SOCMEM_RAM_*). Each memory is listed under its four bus aliases: secure (S) or non-secure (NS),
   code bus (CBUS, C-AHB, used for execution) or system bus (SBUS, S-AHB, used for data and
   programming).

   This file does not define FLASH or RAM: where the application lives depends on the board (e.g.
   external QSPI flash on SMIF0) and on the boot policy, not on the part. A board support crate
   provides them in its board.x, enabling the `board-memory` feature (see ld/psoc.x).

   Not all of each memory is free: extended boot reserves the start of RRAM (0x0-0x11000), and the
   ModusToolbox memory map leaves the start of SRAM to boot and secure shared memory. */

MEMORY {
    /* 512 KiB RRAM (non-volatile) */
    RRAM_S_CBUS    : ORIGIN = 0x12000000, LENGTH = 512K
    RRAM_S_SBUS    : ORIGIN = 0x32000000, LENGTH = 512K
    RRAM_NS_CBUS   : ORIGIN = 0x02000000, LENGTH = 512K
    RRAM_NS_SBUS   : ORIGIN = 0x22000000, LENGTH = 512K

    /* 1 MiB system SRAM */
    SRAM_S_CBUS    : ORIGIN = 0x14000000, LENGTH = 1M
    SRAM_S_SBUS    : ORIGIN = 0x34000000, LENGTH = 1M
    SRAM_NS_CBUS   : ORIGIN = 0x04000000, LENGTH = 1M
    SRAM_NS_SBUS   : ORIGIN = 0x24000000, LENGTH = 1M

    /* 5 MiB SoC memory (SRAM; the "P" in the part number) */
    SOCMEM_S_CBUS  : ORIGIN = 0x16000000, LENGTH = 5M
    SOCMEM_S_SBUS  : ORIGIN = 0x36000000, LENGTH = 5M
    SOCMEM_NS_CBUS : ORIGIN = 0x06000000, LENGTH = 5M
    SOCMEM_NS_SBUS : ORIGIN = 0x26000000, LENGTH = 5M
}
