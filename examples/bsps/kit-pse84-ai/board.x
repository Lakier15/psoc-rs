/* KIT_PSE84_AI memory layout for the secure CM33 image, booted by extended boot from the external
   QSPI flash on SMIF0 (XIP). Mirrors the ModusToolbox KIT_PSE84_AI BSP memory map
   (cymem_gnu_CM33_0_S.ld). The part's on-chip memories come from ld/pse8x4/<part>.x.

   - Extended boot launches the secure CM33 image from the slot "m33s_nvm" in external flash:
     0x18100000 (secure C-AHB alias, used for execution) / 0x70100000 (secure S-AHB alias, used for
     programming). The slot is 2 MiB, and its MCUboot trailer lives in the next 256 KiB
     ("m33s_trailer"), so the signing slot size is 0x240000.
   - The image starts with a 0x400-byte MCUboot header, filled in by the signing step
     (`edgeprotecttools image-metadata`). The vector table must immediately follow it, so FLASH
     starts after the header and the vector table alignment is reduced to 0x400.
   - RAM is the secure SRAM of the BSP's "m33s_code" + "m33s_data" regions. The first 8 KiB of SRAM
     are left alone: the BSP doesn't allocate 0x0-0x1000 and uses 0x1000-0x2000 as secure shared
     memory. */

MEMORY {
    /* External QSPI flash (SMIF0), m33s_nvm slot, after the MCUboot header */
    QSPI_M33S_CBUS : ORIGIN = 0x18100400, LENGTH = 0x200000 - 0x400
    /* m33s_code_S + m33s_data_S */
    SRAM_M33S      : ORIGIN = 0x34002000, LENGTH = 0x56000
}

REGION_ALIAS("FLASH", QSPI_M33S_CBUS);
REGION_ALIAS("RAM", SRAM_M33S);

/* Load (programming) address of FLASH: the same slot through the S-AHB alias. */
__FLASH_LMA = 0x70100400;
__VECTOR_TABLE_ALIGN = 0x400;
