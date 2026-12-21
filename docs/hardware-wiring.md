# Hardware Wiring & Safety Guide (BBC micro:bit v2 -> Real ECU)

> **v1 Status:** No external CAN hardware is attached yet. The micro:bit v2 runs in **mock/loopback mode** over USB only. Use this guide when upgrading to Phase 8 (real `CAN_H` / `CAN_L` wires).

## 1. Why You Cannot Wire micro:bit v2 Directly to `CAN_H` / `CAN_L`
The BBC micro:bit v2 uses a **Nordic nRF52833** microcontroller. It has:
- **No** internal CAN controller peripheral.
- **No** differential CAN transceiver (`CAN_H` / `CAN_L` physical layer).

Connecting GPIO pins straight to an ECU's CAN bus will fail to communicate and can permanently damage the micro:bit.

---

## 2. micro:bit v2 Pinout Reference

| Function | micro:bit Pin | nRF52833 GPIO | Schematic / Note |
|---|---|---|---|
| USB UART TX (MCU → DAPLink) | Internal | `P0.06` | Schematic net `UART_INT_RX` (named from interface chip perspective) |
| USB UART RX (DAPLink → MCU) | Internal | `P1.08` | Schematic net `UART_INT_TX` (named from interface chip perspective) |
| SPI SCK | Edge Pin `13` | `P0.17` | Default hardware SPI clock |
| SPI MISO | Edge Pin `14` | `P0.01` | Default hardware SPI MISO |
| SPI MOSI | Edge Pin `15` | `P0.13` | Default hardware SPI MOSI |
| SPI CS (proposed) | Edge Pin `16` | `P1.02` | Dedicated chip-select output |
| CAN INT (proposed) | Edge Pin `8` | `P0.10` | Active-low interrupt input from CAN controller. **Note:** `P0.10` doubles as nRF52833 `NFC2`—enable `embassy-nrf` feature `nfc-pins-as-gpio` if using `P8` in bare-metal Rust (or choose another free pin such as `P1`/`P2`). |
| Power | Edge `3V` / `GND` | `3.3 V` / `0 V` | Max micro:bit 3 V rail current is limited—power 5 V/dual-supply CAN transceivers from an external regulated supply, never pull heavy dominant TX current through the micro:bit rail. |

### DAPLink UART Throughput Caveat (Real Bus RX)
The micro:bit v2 USB serial link runs through the onboard DAPLink chip (`KL27`) without RTS/CTS flow control, where `115200` baud is the reliable ceiling (~500 Classical 8-byte ASCII frames/s). On a heavily loaded real ECU bus (1,500+ RX frames/s), configure **hardware RX acceptance filters/masks** on the MCP2515/MCP2518FD so only relevant ECU IDs are forwarded over USB.

---

## 3. Recommended Future Bill of Materials

### Option A — Classical CAN 2.0 (Phase 8a)
- micro:bit edge-connector breakout board (male headers for jumper wires)
- **MCP2515** SPI CAN controller module (check soldered crystal: usually **8 MHz** or **16 MHz**)
- **3.3 V-safe CAN transceiver**, one of:
  - `SN65HVD230` (3.3 V native)
  - `TJA1051T/3` (`VDD = 5 V`, `VIO = 3.3 V`)
  - `MCP2562` (`VDD = 5 V`, `VIO = 3.3 V`)

> **3.3 V Safety Warning:** Many inexpensive blue MCP2515 boards include a **TJA1050** powered at **5 V**. Never feed a 5 V `RXD` or `SO` signal straight into the 3.3 V nRF52833 GPIO. Use a 3.3 V-native transceiver or proper level shifting.

### Option B — CAN FD Upgrade (Phase 8b)
- **MCP2517FD** or **MCP2518FD** SPI CAN FD controller module (3.3 V logic compatible)
- CAN FD transceiver rated for 2–5 Mbps (e.g., **MCP2562FD** with `VIO = 3.3 V`)

---

## 4. Real ECU Connection Checklist
1. Confirm **logic voltages** with a multimeter before connecting `MISO` / `INT` to the micro:bit (`<= 3.3 V`).
2. Use a **twisted pair** for `CAN_H` and `CAN_L`.
3. Measure resistance across **unpowered** `CAN_H`–`CAN_L`: expect **~60 Ω** (two **120 Ω** termination resistors, one at each end of the bus).
4. Once powered (bus idle/recessive), verify `CAN_H` and `CAN_L` both sit around **~2.5 V** relative to common `GND`.
5. Establish an appropriate common `GND` reference between the transceiver and ECU bench power supply (`12 V`/`24 V`), and use a **USB isolator** to protect your laptop/micro:bit from ground loops.
6. Verify ECU wake-up requirements (`KL15` ignition pin and/or Network Management keep-alive frames) and check whether target messages require **E2E alive counters / CRCs**.
7. Test first against a **second active CAN node** (e.g., a USB-CAN analyzer like CANable / PCAN-USB) so frames receive a hardware ACK and bitrate/crystal timing are verified before connecting to a production or vehicle ECU.
