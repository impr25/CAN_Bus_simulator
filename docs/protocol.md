# Serial Wire Protocol Specification (ASCII SLCAN + Extensions)

This document is the shared contract between `host-sim` (laptop) and `firmware` (BBC micro:bit v2). Both crates must implement this spec identically.

## 1. Transport Settings
- **Interface:** USB CDC serial via micro:bit v2 onboard DAPLink chip (`UARTE0`: TX `P0.06`, RX `P1.08`).
- **Baud rate:** `115200` baud (default for v1), `8N1`, no flow control.
- **Line delimiter:** Carriage return `\r` (`0x0D`) terminates every command and response. Both crates ignore leading/trailing `\n` (`0x0A`) so manual testing in Windows serial monitors sending CRLF works cleanly.
- **Character set:** Printable ASCII (except `\x07` BEL for NACK).

### Command-Response Ordering & Reconnect Resync
- **One in-flight command at a time:** Because standard SLCAN ACKs (`\r`) carry no sequence number, `host-sim` sends one control/slot command and waits for its response (`\r`, `\x07`, `V:...`, `H:...`, or `N...`) with a timeout (e.g., `200 ms`) before sending the next command, while continuously demultiplexing unsolicited RX frames (`t`/`T`/`d`/`D`/`b`/`B`) in between.
- **Connect/reconnect flush:** On opening or reconnecting the COM port, `host-sim` sends a bare `\r` (or ignores any initial stray NACK) to clear partial bytes in the UART buffer before issuing `V\r`.
- **NACK diagnostics:** Every wire rejection replies strictly with `\x07` for SLCAN compatibility; firmware logs the exact rejection reason via `defmt::warn!` (`BadSyntax`, `TableFull`, `ZeroPeriod`, `BusClosed`, `UnsupportedFd`, `UnsupportedRtr`) over RTT.

### Throughput Notes
- Classical CAN 2.0 max ASCII frame (`t12380011223344556677\r`) = **22 bytes** (~520 frames/s total at 115,200 baud).
- Firmware-timed periodic TX means steady cyclic traffic does **not** consume USB bandwidth unless signals change or RX frames are echoed back.
- Future CAN FD 64-byte ASCII frame (~135 bytes) ≈ ~85 frames/s at 115,200 baud; plan to test higher baud (e.g., `921600`) or an optional binary framing mode in Phase 8.

---

## 2. Response & Unsolicited Line Demultiplexing

Received CAN frames can arrive at any time—even while the laptop is waiting for a command ACK. The host parser routes every `\r`-terminated line by its **first byte**:

| Line Form | Meaning |
|---|---|
| `` (empty line before `\r`) | **ACK** — last command succeeded |
| `\x07` (BEL) | **NACK** — command invalid or rejected |
| `t`, `T`, `d`, `D`, `b`, `B` | **Unsolicited RX CAN / CAN FD frame** (or mock loopback echo) |
| `V:` | Firmware version response (`V:<name>-<semver>-<backend>\r`) |
| `H:` | Heartbeat / health stats (`H:<tx_ok>,<rx_ok>,<tx_err>,<rx_err>,<active_slots>,<uptime_ms>\r`) |
| `N` | Device serial / identifier response |

---

## 3. Standard SLCAN Commands

| Command | Syntax | Description | Example |
|---|---|---|---|
| Set bitrate | `S<0..8>\r` | `S0`=10k, `S1`=20k, `S2`=50k, `S3`=100k, `S4`=125k, `S5`=250k, `S6`=500k, `S7`=800k, `S8`=1M | `S6\r` |
| Open bus | `O\r` | Open bus in normal or selected `Y:` mode | `O\r` |
| Listen-only | `L\r` | Open bus in listen-only mode (no ACK/TX on real bus) | `L\r` |
| Close bus | `C\r` | Stop bus activity immediately | `C\r` |
| Version | `V\r` | Query firmware version and active backend | `V\r` → `V:MB2-CAN-0.1-MOCK\r` |
| Serial | `N\r` | Query device identifier | `N\r` |
| 11-bit Classic TX | `t<III><L><DD...>\r` | 3 hex ID digits (`000`–`7FF`), 1 hex length (`0`–`8`), `2*L` hex data digits. Requires bus open (`O`); returns `\x07` if closed (`C`) or listen-only (`L`). | `t1232AABB\r` |
| 29-bit Classic TX | `T<IIIIIIII><L><DD...>\r` | 8 hex ID digits (`00000000`–`1FFFFFFF`), 1 hex length (`0`–`8`), `2*L` hex data digits. Requires bus open (`O`). | `T18DAF11080210010000000000\r` |

> **Out of scope in v1:** Standard SLCAN Remote Transmission Request (RTR) frames (`r`, `R`) are not used in v1 and return `\x07` (NACK).

---

## 4. Reserved CAN FD Frame Syntax (Future Phase 8)

| Prefix | Meaning |
|---|---|
| `d<III><L><DD...>\r` | 11-bit CAN FD frame, no BRS |
| `D<IIIIIIII><L><DD...>\r` | 29-bit CAN FD frame, no BRS |
| `b<III><L><DD...>\r` | 11-bit CAN FD frame, with BRS |
| `B<IIIIIIII><L><DD...>\r` | 29-bit CAN FD frame, with BRS |

### DLC-to-Byte-Length Table (CAN FD)
| DLC Hex | `0`–`8` | `9` | `A` | `B` | `C` | `D` | `E` | `F` |
|---|---|---|---|---|---|---|---|---|
| Payload Bytes | 0–8 | 12 | 16 | 20 | 24 | 32 | 48 | 64 |

In v1 (Classical mode), FD frames are parsed into an explicit unsupported-mode error and answered with `\x07` (NACK).

---

## 5. Custom Extensions (Periodic Scheduler, Mode, Health)

| Command | Syntax | Behavior | Example |
|---|---|---|---|
| **Set/Update Periodic Slot** | `P:<period_ms>:<slcan_frame>\r` | Adds or updates a slot keyed by `(id, is_extended)`. Existing slot updates payload/period **without resetting `next_deadline`**. Requires bus open (`O`); `period_ms == 0`, bus closed/listen-only, or table full (`> 32` slots) → NACK (`\x07`). | `P:100:t12380011223344556677\r` |
| **Remove Periodic Slot** | `X:<t\|T><ID>\r` | Deletes slot matching frame kind and hex ID (`t` = 3 hex digits, `T` = 8 hex digits). | `X:t123\r` |
| **Clear All Slots** | `K\r` | Stops and removes all periodic slots immediately. | `K\r` |
| **Select Backend Mode** | `Y:<0\|1\|2>\r` | `0` = Normal real bus, `1` = Controller internal loopback, `2` = Firmware virtual mock loopback (v1 default). | `Y:2\r` |
| **Heartbeat / Stats** | `H\r` | Returns `H:<tx_ok>,<rx_ok>,<tx_err>,<rx_err>,<active_slots>,<uptime_ms>\r` and resets the host-timeout watchdog timer (if enabled). | `H\r` |
| **Host-Timeout Watchdog** | `W:<timeout_ms>\r` | Configures firmware disconnect safety watchdog. `0` = disabled (default for standalone serial-monitor debug). Non-zero (e.g., `W:5000\r`) clears all periodic slots and closes the bus if no `H\r` arrives within `timeout_ms`. | `W:5000\r` |

---

## 6. Byte-Level Walkthrough Example

To send ID `0x100` (decimal 256), 8 bytes `E0 2E 50 00 00 00 00 00`, every `100 ms`:

```text
P:100:t1008E02E500000000000\r
│ │   ││  │└──────────────┴── 16 hex chars = 8 data bytes
│ │   ││  └────────────────── 1 hex char  = length 8
│ │   │└──┴────────────────── 3 hex chars = 11-bit ID 0x100
│ │   └────────────────────── 't' = 11-bit Classical CAN
│ └────────────────────────── decimal period in milliseconds
└──────────────────────────── 'P' = periodic slot command
```
