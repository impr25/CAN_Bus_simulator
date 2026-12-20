/* Linker memory layout for BBC micro:bit v2 (Nordic nRF52833_xxAA)
 * Flash: 512 KiB starting at 0x00000000
 * RAM:   128 KiB starting at 0x20000000
 */

MEMORY
{
  FLASH : ORIGIN = 0x00000000, LENGTH = 512K
  RAM   : ORIGIN = 0x20000000, LENGTH = 128K
}
