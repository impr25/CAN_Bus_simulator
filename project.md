# CAN Network Simulator (Rust + BBC micro:bit v2) — Architecture & Execution Plan

> **Status:** Scaffolded (boilerplate, folders, and documentation in place — implementation starts in Phase 1).  
> **Goal:** Learn Rust (desktop CLI/TUI + embedded async Rust) by building a DBC-driven CAN network simulator that runs on a laptop and uses a BBC micro:bit v2 as a low-jitter USB-to-CAN bridge.

---

## 1. Project Overview & Goals

### Problem Statement
Simulate one or more CAN nodes for testing a real ECU. A laptop application loads a `.dbc` database file, lets the user configure default signal values, and provides a live terminal interface to override single or multiple signals—statically, temporarily (hold/pulse), periodically (toggle/square wave), or via ramps/sweeps. A BBC micro:bit v2 stays connected over USB, maintains accurate periodic frame transmission timers, and (once external CAN hardware is attached) puts those frames onto physical `CAN_H` / `CAN_L` wires while forwarding received ECU frames back to the laptop.

### Learning Objectives
1. Idiomatic Rust on both desktop (`std`) and bare-metal Cortex-M (`no_std`, `async/await`).
2. Automotive fundamentals: DBC databases, physical↔raw signal scaling, endianness (Intel/Motorola), Classical CAN 2.0 vs CAN FD framing, and SLCAN.
3. Embedded hardware fundamentals: UART over USB (DAPLink), SPI buses, timers, channels, traits for hardware abstraction, and 3.3 V vs 5 V transceiver safety.
4. Clean project architecture, incremental milestones, and thorough per-folder documentation.

### v1 Scope vs Future Scope
| In Scope (v1) | Future Upgrade Path |
|---|---|
| BBC micro:bit v2 in **mock/loopback mode** (no external CAN module yet) | External **MCP2515 + 3.3 V transceiver** for real Classical CAN 2.0 |
| Classical CAN 2.0 (11-bit Standard & 29-bit Extended IDs, 0–8 bytes) | **MCP2517FD / MCP2518FD + FD transceiver** for real CAN FD (up to 64 bytes, BRS) |
| Bidirectional pipeline (TX simulation + RX decoding & logging) | Real ECU bus interaction, RX-triggered responses |
| Runtime `.dbc` loading + editable defaults + presets | Multi-DBC support, AUTOSAR `.arxml`, cyclic counters/CRC E2E hooks |
| Full-screen `ratatui` TUI with static, hold, toggle, ramp & multi-signal actions | Scriptable scenario files (TOML/YAML), replay of `.blf`/`.asc` logs |

---

## 2. Architectural Decision Records (ADRs)

| ID | Decision | Choice | Summary Rationale |
|---|---|---|---|
| ADR-001 | CAN Hardware Strategy | **Mock/Loopback first** behind a `CanBus` trait | Lets us build and verify the entire laptop↔USB↔firmware pipeline immediately with just a micro:bit v2, then plug in `Mcp2515Can` or `Mcp2518FdCan` later without rewriting core logic. |
| ADR-002 | Embedded Framework | **Embassy async (`embassy-nrf` + `microbit-bsp`)** | Chosen as the *easiest* learning curve for *this* workload (concurrent UART RX, UART TX, multiple periodic TX timers, RX forwarding, and LED status). Blocking HAL code quickly gets messy with manual ring buffers and interrupt flags. |
| ADR-003 | CAN Protocol Scope | **Classical CAN 2.0 bidirectional, FD-ready data model** | Validates `len <= 8` in v1, but stores payloads in FD-sized buffers (`[u8; 64]` + `len`) with `is_fd`/`brs`/`esi` metadata so upgrading to CAN FD is additive instead of a rewrite. |
| ADR-004 | Laptop Interface | **Full-screen TUI (`ratatui` + `crossterm`)** + optional `clap` startup flags | Shows live signals, active timers/overrides, raw hex payloads, and TX/RX logs simultaneously. Optional CLI flags (e.g., `--dbc`, `--port`, `--bitrate`) speed up repeated runs while interactive startup prompts work when flags are omitted. |
| ADR-005 | Periodic TX Scheduling | **Firmware-timed frame TX + Host-timed signal modifiers** | Micro:bit holds the active frame table and transmits on hardware async timers for low jitter and low USB traffic. The laptop computes time-varying signal overrides (holds, toggles, ramps) and pushes updated frame payloads to the micro:bit only when values change. |
| ADR-006 | Repository & Crate Layout | **Strictly 2 independent crates** (no root Cargo workspace) | Honors the 2-crate design and avoids Windows/Cargo friction between `x86_64-pc-windows-msvc` (`std`) and `thumbv7em-none-eabihf` (`no_std`, `panic = "abort"`). |
| ADR-007 | Serial Wire Protocol | **ASCII SLCAN (+ minimal periodic-scheduler extensions)** | Zero shared crate needed, human-readable in any serial monitor for debugging/learning, compatible with standard SLCAN tools for raw frames, and extended cleanly for firmware periodic slots and mock/stats commands. |
| ADR-008 | Runtime DBC Crate | **`dbc-rs`** (primary), evaluated against real sample `.dbc` in Phase 4 | Supports runtime parsing, encoding, decoding, and 64-byte CAN FD lengths. Fallback plan documented in Section 10 if a specific DBC dialect needs extra `BA_` attribute parsing (e.g., pairing with `can-dbc`). |
| ADR-009 | Learning Documentation | **`README.md` in every folder** | Every folder explains its purpose, key concepts learned, file responsibilities, data flow, and how to run/verify it—updated as each phase lands. |

### Why Embassy Async Is Easier Here (ADR-002 Detail)
For a single-purpose demo (like blinking an LED), blocking `microbit-v2` (`nrf52833-hal`) is simpler. However, this project must do **five things concurrently**:
1. Listen for incoming USB serial commands from the laptop.
2. Transmit ACKs, stats, and received CAN frames back to the laptop.
3. Fire independent periodic CAN transmissions (e.g., 10 ms, 50 ms, 100 ms, 1000 ms).
4. Poll/await received CAN frames (mock loopback now, SPI interrupt pin later).
5. Drive the 5×5 LED matrix heartbeat/error status.

With **Embassy**, each of those becomes one small, readable `async fn` task connected by bounded typed channels (`embassy_sync::channel::Channel`), using `Timer::at(...)` for drift-free scheduling.

### Why Two Independent Crates (ADR-006 Detail)
Because `host-sim` targets Windows (`std`) and `firmware` targets Cortex-M4F (`no_std`, `thumbv7em-none-eabihf`, custom linker script `memory.x`, `probe-rs` runner), placing them in a single Cargo workspace requires careful overrides to stop `cargo test` or rust-analyzer from confusing targets and panic strategies. Keeping `host-sim/Cargo.toml` and `firmware/Cargo.toml` independent—with the ASCII SLCAN protocol acting as their contract—keeps build commands predictable for a Rust learner.

---

## 3. System Architecture

### Component Overview
```mermaid
flowchart LR
    subgraph Laptop["Laptop (host-sim crate — std)"]
        UI["TUI (ratatui)\nStartup wizard + Live view"]
        MOD["Signal Modifier Engine\nStatic, Hold, Toggle, Ramp, Scenarios"]
        DBC["DBC Engine (dbc-rs)\nParse, Physical <-> Raw Encode/Decode"]
        STATE["Simulation State\nMessages, Signals, RX/TX Log"]
        HOST_SER["SLCAN Codec + Serial Transport\n(serialport / Virtual Loopback)"]

        UI <--> STATE
        UI --> MOD
        MOD --> DBC
        DBC <--> STATE
        DBC <--> HOST_SER
    end

    USB["USB Cable\nDAPLink CDC UART\n115200 baud (8N1)\nASCII SLCAN + extensions"]
    HOST_SER <--> USB

    subgraph Microbit["BBC micro:bit v2 (firmware crate — no_std, Embassy)"]
        UART_RX["uart_rx_task\n(P1.08 RX) Line parser"]
        UART_TX["uart_tx_task\n(P0.06 TX) Serial writer"]
        SCHED["scheduler_task\nFixed Periodic TX Table\n(max 32 slots)"]
        LED["status_led_task\n5x5 LED heartbeat/errors"]
        BUS["CanBus Trait Abstraction"]

        UART_RX --> SCHED
        UART_RX --> BUS
        SCHED --> BUS
        BUS --> UART_TX
        SCHED --> LED
    end

    USB <--> UART_RX
    UART_TX <--> USB

    subgraph Drivers["CAN Backend (Cargo Feature)"]
        MOCK["v1: LoopbackCan\n(internal ring buffer)"]
        MCP15["Future: Mcp2515Can\n(SPI, Classical CAN 2.0)"]
        MCP18["Future: Mcp2518FdCan\n(SPI, CAN FD up to 64B)"]
    end

    BUS -.-> MOCK
    BUS -.-> MCP15
    BUS -.-> MCP18
    MCP15 --> ECU["Real ECU\n(CAN_H / CAN_L)"]
    MCP18 --> ECU
```

### Runtime Sequence (Startup, Live Ramp, RX Echo)
```mermaid
sequenceDiagram
    participant User
    participant Host as host-sim (Laptop)
    participant FW as firmware (micro:bit v2)
    participant Bus as CanBus (Mock -> Real ECU)

    User->>Host: Pick .dbc, serial port, defaults
    Host->>FW: V\r (handshake / version)
    FW-->>Host: V:MB2-CAN-0.1-MOCK\r
    Host->>FW: S6\r (500 kbps), Y:2\r (Mock mode), O\r (Open)
    FW-->>Host: \r \r \r (ACKs)
    Host->>FW: P:100:t12380011223344556677\r
    FW-->>Host: \r (ACK, slot registered)

    loop Every 100 ms (firmware-timed, zero USB traffic)
        FW->>Bus: transmit(0x123, 8 bytes)
        Bus-->>FW: loopback/ECU RX frame
        FW-->>Host: t12380011223344556677\r
        Host->>Host: Decode via DBC & update TUI log
    end

    User->>Host: Ramp EngineRPM 800 -> 4000 over 5s
    loop Every host tick (e.g. 50 ms) while modifier active
        Host->>Host: Re-encode 0x123 with new RPM
        Host->>FW: P:100:t1238<new_bytes>\r
        Note over FW: Updates payload in-place\nWITHOUT resetting next_deadline
        FW-->>Host: \r
    end

    User->>Host: Quit (q)
    Host->>FW: K\r (clear slots), C\r (close bus)
    FW-->>Host: \r \r
```

---

## 4. Serial Wire Protocol Specification

All commands and responses are printable ASCII terminated by carriage return `\r` (`0x0D`). Line endings make debugging easy using any serial monitor (e.g., PuTTY, CoolTerm, `tio`, or `probe-rs` logs).

### Initial Serial Settings
- **Baud rate:** `115200`, 8 data bits, no parity, 1 stop bit (`8N1`). Both crates tolerate `\n` (CRLF) for manual terminal debugging, and `host-sim` enforces **one in-flight control command at a time** (with timeout + initial `\r` flush on connect) while continuously demultiplexing unsolicited RX frames.
- **Throughput note:** At 115,200 baud (~11.5 KB/s), a Classical 8-byte frame (`t12380011223344556677\r` = 22 bytes) takes ~1.9 ms (~520 frames/s max across TX+RX). Firmware-timed periodic TX means steady traffic does **not** use USB bandwidth—only payload updates and RX frames do. On a busy real ECU bus (Phase 8), use MCP2515/MCP2518FD **hardware RX acceptance filters** because DAPLink (`KL27`) has no RTS/CTS flow control and is unreliable at `921600` baud.

### Responses & Unsolicited Lines
Because RX frames can arrive at any time while the laptop sends commands, the host parser routes every `\r`-terminated line by its **first byte**:
| First Byte / Form | Meaning |
|---|---|
| Empty line (`\r`) | **ACK** — command accepted |
| `\x07` (`BEL`) | **NACK** — command rejected or invalid (optionally log error code later via `E:<code\r>`) |
| `t`, `T`, `d`, `D`, `b`, `B` | **Unsolicited RX CAN/FD frame** (or mock loopback echo) |
| `V:` | Version response (`V:MB2-CAN-0.1-MOCK\r`) |
| `H:` | Heartbeat / stats response (`H:<tx_ok>,<rx_ok>,<tx_err>,<rx_err>,<active_slots>,<uptime_ms>\r`) |
| `N` | Serial/device identifier string |

### Standard SLCAN Commands (Bus Control & One-Shot Frames)
| Command | Description | Example |
|---|---|---|
| `S0`–`S8` | Set Classical CAN nominal bitrate (`S4`=125k, `S5`=250k, `S6`=500k, `S8`=1M) | `S6\r` |
| `O` | Open bus (Normal mode or configured `Y:` mode) | `O\r` |
| `L` | Open bus in Listen-Only mode | `L\r` |
| `C` | Close bus (stops TX immediately) | `C\r` |
| `V` | Query firmware version & active backend (`MOCK` / `MCP2515` / `MCP2518FD`) | `V\r` |
| `N` | Query device serial / identifier | `N\r` |
| `t<III><L><DD...>` | Send 11-bit Classical CAN frame (3 hex ID chars, 1 hex len `0–8`, `2*L` hex data chars) | `t1232AABB\r` |
| `T<IIIIIIII><L><DD...>` | Send 29-bit Classical CAN frame (8 hex ID chars, 1 hex len `0–8`) | `T18DAF11080210010000000000\r` |

### CAN FD Extension (Reserved in Parser, Enabled in Future FD Phase)
| Frame Type | Meaning | Data Length Code (`L`) |
|---|---|---|
| `d<III><L><DD...>` | 11-bit CAN FD frame (no BRS) | `0–8` literal; `9`=12, `A`=16, `B`=20, `C`=24, `D`=32, `E`=48, `F`=64 bytes |
| `D<IIIIIIII><L><DD...>` | 29-bit CAN FD frame (no BRS) | same |
| `b<III><L><DD...>` | 11-bit CAN FD frame (with BRS) | same |
| `B<IIIIIIII><L><DD...>` | 29-bit CAN FD frame (with BRS) | same |

In v1 (`Classical` mode), FD frames parse cleanly into a structured error (`UnsupportedInClassicalMode`) and reply with `\x07` (NACK) rather than crashing or mis-parsing.

### Custom Extensions (Periodic Scheduler, Mock Mode, Health)
Every custom extension reuses standard SLCAN frame syntax so there is only **one** frame parser per crate.
| Command | Syntax | Description | Example |
|---|---|---|---|
| **Set/Update Periodic Slot** | `P:<period_ms>:<slcan_frame>\r` | Registers or updates a periodic TX slot keyed by `(id, is_extended)`. If the slot already exists, updates payload/type/period **without resetting `next_deadline`** (preserves phase!). Requires bus open (`O`); `period_ms == 0`, bus closed/listen-only, or table full → NACK. | `P:100:t12380011223344556677\r` |
| **Remove Periodic Slot** | `X:<t\|T><ID>\r` | Stops and removes a single periodic slot by frame kind (`t`=11-bit, `T`=29-bit) and hex ID. | `X:t123\r` |
| **Clear All Slots** | `K\r` | Removes all periodic TX slots immediately (used on Reset / Pause / Quit). | `K\r` |
| **Select Backend Mode** | `Y:<0\|1\|2>\r` | `0`=Normal hardware bus, `1`=Controller internal loopback (when supported), `2`=Firmware mock virtual loopback (v1 default). | `Y:2\r` |
| **Heartbeat / Stats** | `H\r` | Returns `H:<tx_ok>,<rx_ok>,<tx_err>,<rx_err>,<active_slots>,<uptime_ms>\r` and pets the host-timeout watchdog (if enabled). Host polls ~1×/sec to detect disconnects and show live bus health. | `H\r` |
| **Host-Timeout Watchdog** | `W:<timeout_ms>\r` | `0`=disabled (default for standalone serial debugging); non-zero clears all periodic slots and closes the bus if no `H\r` arrives within `timeout_ms`. | `W:5000\r` |

*(RTR frames `r`/`R` are out of scope in v1 and return `\x07`. Firmware logs exact NACK reasons via `defmt::warn!` over RTT.)*

### Safety Rule on Disconnect / Reset
If the host exits cleanly, it sends `K\r` then `C\r`. If the USB cable is unplugged or the laptop app crashes, a configurable **firmware host-timeout watchdog** (optional toggle, e.g., off during standalone debug, on for real ECU runs) can stop periodic TX after missing `H\r` heartbeats for N seconds so stale signals aren't blasted onto a real vehicle bus indefinitely.

---

## 5. Hardware Notes & Future Upgrade Guide

> [!IMPORTANT]
> The BBC micro:bit v2's **Nordic nRF52833** has **no internal CAN controller** and **no differential CAN transceiver**. Never connect micro:bit GPIO pins directly to an ECU's `CAN_H` or `CAN_L` wires—you will not get valid CAN signaling and risk damaging the board.

### micro:bit v2 Pinout Reference (Verified Against Schematic)
| Function | micro:bit Pin | nRF52833 GPIO | Schematic Note |
|---|---|---|---|
| USB UART TX (MCU → DAPLink) | Internal | `P0.06` | Labeled `UART_INT_RX` on schematic (interface chip perspective) |
| USB UART RX (DAPLink → MCU) | Internal | `P1.08` | Labeled `UART_INT_TX` on schematic (interface chip perspective) |
| SPI SCK (future CAN module) | Edge Pin `13` | `P0.17` | Default edge-connector SPI clock |
| SPI MISO (future CAN module) | Edge Pin `14` | `P0.01` | Default edge-connector SPI MISO |
| SPI MOSI (future CAN module) | Edge Pin `15` | `P0.13` | Default edge-connector SPI MOSI |
| SPI CS (proposed) | Edge Pin `16` | `P1.02` | Dedicated chip-select GPIO |
| CAN INT (proposed) | Edge Pin `8` | `P0.10` | Active-low interrupt line from MCP2515 / MCP2518FD |

### Future Bill of Materials (When Ready for Real ECU Wiring)
- **Edge-connector breakout board** (exposes P8, P13, P14, P15, P16, 3V, GND cleanly to jumper wires).
- **For Classical CAN 2.0 (preferred 3.3 V-safe path):**
  - **MCP2515** SPI CAN controller module (note the oscillator crystal frequency soldered on your board—commonly **8 MHz** or **16 MHz**, required for accurate bit timing!).
  - **Important 3.3 V warning:** Many cheap blue MCP2515 boards pair MCP2515 with a **TJA1050** transceiver powered at **5 V**. Feeding a 5 V `RXD`/`SO` signal into the 3.3 V nRF52833 can damage the MCU! Use either:
    - A **3.3 V-native transceiver** (**SN65HVD230** or **TJA1051T/3**), or
    - A dual-supply transceiver (**MCP2562** / **TJA1051T/3** with `VDD = 5 V`, `VIO = 3.3 V`), or
    - Proper resistor divider / bidirectional level shifter on 5 V → 3.3 V lines.
- **For CAN FD (upgrade path):**
  - **MCP2517FD** or **MCP2518FD** SPI CAN FD controller (3.3 V logic compatible).
  - CAN FD transceiver rated for ≥ 2–5 Mbps (e.g., **MCP2562FD** with `VIO = 3.3 V`).
- **Bus wiring & termination:**
  - Twisted pair for `CAN_H` / `CAN_L`, plus **common `GND` reference** where appropriate.
  - Proper **120 Ω termination resistor** at each physical end of the bus (check whether your ECU or CAN module already has a jumper-selectable 120 Ω resistor so you end up with ~60 Ω measured across `CAN_H`–`CAN_L` with power off).
  - When testing against a real automotive ECU on a bench, avoid sharing an unprotected laptop USB ground with a noisy high-current supply without understanding ground loops.

---

## 6. Proposed Project Structure

Every directory will receive its own learning-focused `README.md` as it is created in its corresponding phase.

```text
CAN_simulator/
├── .gitignore                      # Rust, embedded, log, IDE, and OS ignore rules
├── AGENTS.md                       # Root AI agent instructions & doc-sync rules
├── .agents/                        # Workspace agent customizations
│   ├── README.md                   # Discovery & usage guide
│   └── skills/                     # Custom agent SKILL.md directories
│       ├── README.md               # How to add skills (.agents/skills/<name>/SKILL.md)
│       └── crate-doc-handoff/      # Skill for per-crate PROGRESS.md & 6-month AI handoff
├── project.md                      # This architecture & execution plan (source of truth)
├── README.md                       # Top-level overview, quickstart, and learning map
├── docs/                           # Shared reference docs (not code)
│   ├── README.md                   # Guide to reference docs
│   ├── protocol.md                 # Full SLCAN + extension spec with byte-level examples
│   └── hardware-wiring.md          # micro:bit v2 pinout, 3.3V-safety guide, BOM, ECU checklist
├── samples/                        # Sample inputs for testing without a real ECU
│   ├── README.md                   # Explains the sample DBC signals & expected frame bytes
│   └── demo_powertrain.dbc         # Teaching DBC (SIM_HOST TX messages + ECU_POWERTRAIN RX message)
├── host-sim/                       # CRATE 1: Laptop simulator (std, Windows/macOS/Linux)
│   ├── AGENTS.md                   # Self-contained AI agent entry point for host-sim
│   ├── PROGRESS.md                 # Live implementation status & 6-month handoff snapshot
│   ├── Cargo.toml                  # Dependencies: clap, ratatui, crossterm, serialport, dbc-rs, serde, toml, anyhow, thiserror
│   ├── README.md                   # Crate architecture, threading model, how to run/test
│   └── src/
│       ├── lib.rs                  # Library root exporting modules for binary & tests
│       ├── main.rs                 # Entry point, CLI flag parsing, app startup/shutdown
│       ├── app/                    # Application state machine & event loop
│       │   ├── README.md           # Explains Elm-style TUI loop (Input -> Update -> Render)
│       │   └── mod.rs
│       ├── dbc/                    # DBC loading, defaults extraction, signal encode/decode
│       │   ├── README.md           # Explains Intel/Motorola bit packing, factor/offset, enums
│       │   └── mod.rs
│       ├── model/                  # Domain types: CanFrame (FD-ready), SignalState, Preset
│       │   ├── README.md           # Explains FD-ready model & why no crate sharing is needed
│       │   └── mod.rs
│       ├── engine/                 # Signal modifiers: Static, Hold/Pulse, Toggle, Ramp, Scenarios
│       │   ├── README.md           # Explains tick timing, priority/revert rules, delta encoding
│       │   └── mod.rs
│       ├── protocol/               # ASCII SLCAN + extension encoder/decoder (host side)
│       │   ├── README.md           # Explains framing, DLC mapping, unsolicited RX demux
│       │   └── mod.rs
│       ├── transport/              # SerialTransport (real USB) + VirtualCanTransport (no board needed)
│       │   ├── README.md           # Explains background serial reader thread & channels
│       │   └── mod.rs
│       └── ui/                     # ratatui screens: startup wizard, signal table, editor, logs
│           ├── README.md           # Explains TUI layout, keybindings, widgets
│           └── mod.rs
└── firmware/                       # CRATE 2: BBC micro:bit v2 bridge (no_std, Embassy async)
    ├── AGENTS.md                   # Self-contained AI agent entry point for firmware
    ├── PROGRESS.md                 # Live implementation status & 6-month handoff snapshot
    ├── Cargo.toml                  # Features: default = ["mock-can"], future: "mcp2515", "mcp2518fd"
    ├── .cargo/config.toml          # Target thumbv7em-none-eabihf + probe-rs runner
    ├── memory.x                    # nRF52833 Flash/RAM linker layout
    ├── build.rs                    # Passes memory.x to linker
    ├── README.md                   # Embedded setup, flashing with probe-rs, task architecture
    └── src/
        ├── main.rs                 # Embassy executor startup, spawns tasks, wires channels
        ├── can/                    # CanFrame (FD-ready), CanBus trait, backend implementations
        │   ├── README.md           # Explains HAL traits & why mock->MCP2515->MCP2518FD swaps cleanly
        │   ├── mod.rs              # Traits & FD-ready types
        │   ├── mock.rs             # LoopbackCan (v1 default)
        │   ├── mcp2515.rs          # (Future stub/impl behind feature = "mcp2515")
        │   └── mcp2518fd.rs        # (Future stub/impl behind feature = "mcp2518fd")
        ├── protocol/               # no_std ASCII SLCAN + extension parser/formatter (heapless)
        │   ├── README.md           # Explains zero-heap parsing with fixed buffers
        │   └── mod.rs
        ├── scheduler/              # Fixed-capacity periodic TX table (max 32 slots)
        │   ├── README.md           # Explains drift-free Timer::at & in-place payload updates
        │   └── mod.rs
        └── tasks/                  # Embassy async tasks (uart_rx, uart_tx, can_rx, status_led)
            ├── README.md           # Explains cooperative async multitasking & bounded channels
            └── mod.rs
```

---

## 7. Key Data Structures & Core Workflows (Conceptual)

### FD-Ready `CanFrame` (Mirrored in Both Crates)
- `id: u32` — 11-bit (`0x000..=0x7FF`) or 29-bit (`0x0000_0000..=0x1FFF_FFFF`)
- `is_extended: bool`
- `is_fd: bool` (always `false` in v1 Classical mode)
- `brs: bool` (Bit Rate Switch; `false` in v1)
- `esi: bool` (Error State Indicator; `false` in v1)
- `len: u8` (`0..=8` validated in v1; up to `64` in future FD mode)
- `data: [u8; 64]` (zero-heap fixed buffer; unused tail stays `0`; 32 scheduler slots × ~84 bytes ≈ 2.7 KB out of micro:bit v2's 128 KB RAM)

### Firmware `PeriodicSlot` (Max 32 Slots)
- `active: bool`
- `frame: CanFrame`
- `period_ms: u32`
- `next_deadline: Instant` (using `embassy_time::Instant`)

*Update rule:* Receiving `P:<period_ms>:<frame>` for an existing `(id, is_extended)` replaces `frame` and `period_ms` **in place** while keeping `next_deadline` untouched, preventing phase reset when signals ramp smoothly.

### Host `SignalModifier` Variants (Applied to 1 or Many Signals)
1. **Static Set** — immediately changes the signal's base/target value.
2. **Temporary Hold / Pulse** — overrides signal(s) to target value for `duration_ms`, then automatically reverts to the previous base value.
3. **Periodic Toggle (Square Wave)** — alternates between `value_a` and `value_b` every `half_period_ms`, running either continuously or for a finite `total_duration_ms`.
4. **Ramp / Sweep** — linearly interpolates from `start` to `end` over `duration_ms` (one-shot, ping-pong, or repeating sawtooth).
5. **Multi-Signal Scenario** — applies a named bundle of overrides across multiple signals (potentially spanning multiple CAN message IDs) simultaneously.

### Startup & Defaults Flow
1. Launch `host-sim` (optionally with `--dbc`, `--port`, `--bitrate`, `--defaults`, or `--virtual`).
2. **DBC Selection:** Load `.dbc` from flag or prompt/file-picker inside the TUI.
3. **Transport & Simulated Node Selection:** Auto-list detected serial ports (highlighting micro:bit DAPLink CDC) plus a **Virtual Loopback (No Hardware)** mode for offline testing. Choose which DBC node(s) (`BU_`, e.g., `SIM_HOST`) to simulate as TX so real ECU-transmitted messages (e.g., `ECU_POWERTRAIN`) stay RX-only.
4. **Defaults Screen:** Populate every signal from DBC `GenSigStartValue` (note: raw integer in DBC → convert via `raw * factor + offset`) if available (else `0.0` clamped into `[min, max]`), let the user edit any defaults or load/save a TOML preset file.
5. **Start Simulation:** Run `V` handshake → `S<x>` → `Y:2` (mock) → optional `W:<timeout_ms>` → `O` → register every enabled cyclic TX message via `P:<cycle>:<frame>`.

---

## 8. Phased Execution Roadmap

Build one vertical slice at a time so something always runs and teaches a single concept per phase.

| Phase | Milestone | Key Learning Topics | "Done When..." Verification |
|---|---|---|---|
| **0** | **Environment & Repo Skeleton** | Rust targets (`thumbv7em-none-eabihf`), `probe-rs`, `defmt`, independent crates | `rustc`, `cargo`, `probe-rs` installed; root `README.md`, `docs/`, `samples/demo_powertrain.dbc`, and both crate skeletons exist (each folder has its `README.md`). |
| **1** | **micro:bit v2 Alive + USB UART Echo** | Embassy `#[embassy_executor::main]`, `UARTE0` pins `P0.06`/`P1.08`, 5×5 LED matrix | Flashing `firmware` blinks a heartbeat on the LED matrix and echoes lines typed in a serial monitor at `115200` baud; `defmt` RTT logs work. |
| **2** | **Firmware SLCAN Parser + Mock Loopback** | `#![no_std]` parsing with `heapless`, `CanBus` trait, `LoopbackCan`, bounded channels | Typing `V\r`, `S6\r`, `Y:2\r`, `O\r`, `t1232AABB\r` in a serial monitor returns version, ACKs, and the echoed `t1232AABB\r` frame. Malformed lines return `\x07`. |
| **3** | **Firmware Periodic TX Scheduler** | `embassy_time::Instant` / `Timer::at`, fixed-capacity slot table, phase-preserving updates | Sending `P:500:t12320001\r` emits `t12320001\r` every 500 ms (±1–2 ms). Updating payload via `P:500:t123200FF\r` changes data smoothly without resetting cadence. `X:t123\r` and `K\r` stop TX cleanly. `H\r` reports accurate counters. |
| **4** | **Host Foundation: Model, SLCAN, Virtual Bus & DBC** | `dbc-rs`, bit packing/unpacking, unit testing, `serde`/`toml` presets | `host-sim` parses `samples/demo_powertrain.dbc`, encodes/decodes signals round-trip in unit tests, and talks to both `VirtualCanTransport` and the real micro:bit v2 over USB serial. |
| **5** | **Host Signal Modifier Engine** | State machines, deterministic tick simulation (`Instant`), unit-testing time logic | Unit tests verify Static Set, Temporary Hold/Revert, Periodic Toggle, Ramp/Sweep, and Multi-Signal Scenario outputs and delta-only frame emission. |
| **6** | **Full `ratatui` TUI** | Terminal raw mode, panic-safe restore, Elm-style update/render loop, multi-thread channels | Interactive startup wizard (DBC, port, defaults preset) → live table of messages/signals, active modifier badges, interactive editor, TX/RX decoded log pane, pause/reset/quit cleanly stopping micro:bit TX. |
| **7** | **Hardening, Docs & Polish** | Error handling, reconnect behavior, optional host-timeout watchdog, doc audit | Disconnect/reconnect handled gracefully without panic; all folder `README.md` files match final code; end-to-end walkthrough tested on Windows with micro:bit v2. |
| **8** | *(Future Hardware)* **Real CAN 2.0 / CAN FD** | SPI (`P13`/`P14`/`P15`), `embedded-hal` v1, MCP2515 / MCP2518FD bit timing, 120 Ω bus | Wire 3.3 V-safe MCP2515 module (or MCP2518FD), enable Cargo feature `mcp2515`/`mcp2518fd`, verify real waveforms/frames against a CAN analyzer or ECU. |

### Windows Toolchain Prerequisites (for Phase 0)
- `rustup target add thumbv7em-none-eabihf`
- `probe-rs` CLI (install via `probe-rs` installer / winget / cargo) — works directly with the micro:bit v2 onboard DAPLink probe!
- Verify board shows up in Windows Device Manager as a **COM port** (USB Serial Device / mbed Serial Port) and is detected by `probe-rs list`.
- Recommended crates to pin in Phase 0/1/4 (verify exact latest compatible versions on crates.io when scaffolding):
  - **`firmware`:** `microbit-bsp`, `embassy-executor`, `embassy-nrf`, `embassy-time`, `embassy-sync`, `heapless`, `defmt`, `defmt-rtt`, `panic-probe`, `cortex-m`, `cortex-m-rt` (later: `embedded-can`, `embedded-hal`, `mcp25xx`/`mcp2515`).
  - **`host-sim`:** `clap`, `ratatui`, `crossterm`, `serialport`, `dbc-rs`, `serde`, `toml`, `anyhow`, `thiserror` (note: keep `host-sim` synchronous with `std::thread` + `std::sync::mpsc` channels for serial/tick/UI events—much simpler to learn than adding `tokio` on the desktop when `tokio` isn't needed!).

---

## 9. Testing & Verification Strategy

1. **Host Unit Tests (`cd host-sim; cargo test`):**
   - SLCAN codec round-trip tests (11-bit, 29-bit, DLC 0–8, FD DLC table `9..F`, malformed inputs, unsolicited RX demux).
   - DBC encode/decode round-trip tests (unsigned, signed, Intel little-endian, Motorola big-endian, factor/offset, min/max clamping).
   - Signal modifier engine tests using injected mock time (zero flaky `sleep` tests!).
2. **Firmware Logic Verification:**
   - Keep `protocol` and `scheduler` logic decoupled from hardware peripherals (exposed via a thin `firmware/src/lib.rs` with `#![cfg_attr(not(test), no_std)]` and injected time) so pure parsing and 32-slot scheduling rules can be unit-tested instantly on the host via `cargo test --target x86_64-pc-windows-msvc` in addition to live serial tests on the micro:bit v2.
3. **End-to-End Mock Hardware-in-the-Loop (No External CAN Needed):**
   - Run `host-sim` against the flashed micro:bit v2 in `Y:2` mock mode. Confirm periodic frames echo back at expected intervals, signal ramps update decoded values smoothly in the TUI, `K\r` stops emission, and `H\r` reports zero errors.
4. **Future Real-ECU Safety Checks (Phase 8):**
   - Verify 3.3 V logic levels *before* connecting to micro:bit GPIOs.
   - Verify ~60 Ω resistance across unpowered `CAN_H`–`CAN_L` (two 120 Ω terminators).
   - Test with a USB-CAN analyzer or second CAN node *before* connecting to a vehicle/production ECU.

---

## 10. Risks, Gotchas & Open Details to Verify Later

| Risk / Gotcha | Mitigation |
|---|---|
| **DBC dialect differences** (`BA_` attributes like `GenMsgCycleTime`, `GenSigStartValue`, multiplexing, `VAL_` tables) | In Phase 4, test `dbc-rs` against `samples/demo_powertrain.dbc` *and* your real target `.dbc` (if you have one). If `dbc-rs` lacks a needed attribute/multiplex feature, supplement or swap the parser with `can-dbc` inside `host-sim/src/dbc/` without changing the rest of the app. |
| **Windows COM port exclusive locking** | Only one program can open the micro:bit COM port at a time. Remember to close any serial monitor before running `host-sim`. Note: `probe-rs` RTT logging uses the debug channel separately from the UART COM port, so RTT logs *can* run while `host-sim` uses the COM port! |
| **Terminal corruption on TUI panic** | Install a panic hook in `host-sim/src/main.rs` that always restores `crossterm` raw mode / alternate screen before printing panic info. |
| **DAPLink UART baud limit for future CAN FD** | `115200` baud is very comfortable for Classical CAN 2.0 mock/scheduler updates, but 64-byte ASCII FD frames are large. Benchmark higher baud rates or add an optional compact binary framing mode in Phase 8. |
| **5 V vs 3.3 V damage on micro:bit GPIOs** | Never attach a 5 V-powered TJA1050 `RXD` pin directly to the nRF52833. Stick to 3.3 V-native transceivers (`SN65HVD230`, `TJA1051T/3`, `MCP2562`/`MCP2562FD` with `VIO = 3.3 V`). |
| **Host timer jitter / USB latency on ramps** | Smooth ramps run at a configurable host update rate (e.g., 20–50 ms). The micro:bit still owns the exact bus frame period (`P:<ms>:...`), so bus timing stays rock-solid. |
| **No default cycle time in some DBC messages** | Messages missing `GenMsgCycleTime` default to manual/on-demand (or user-editable cycle time in the Defaults/TUI screen). |

---

## 11. Documentation & AI-Handoff Standard

Documentation is separated into three clear layers (enforced by `.agents/skills/crate-doc-handoff/SKILL.md`):
1. **AI Onboarding (`AGENTS.md`):** Placed at repo root and inside both `firmware/` and `host-sim/` so any AI agent opening either crate alone knows its invariants, commands, and doc rules immediately.
2. **Live Crate Progress (`firmware/PROGRESS.md`, `host-sim/PROGRESS.md`):** Dated, self-contained per-crate handoff snapshot tracking implemented vs stubbed modules, cross-crate `docs/protocol.md` sync state, last verified command outputs, blockers, and exact next steps.
3. **Per-Folder Learning Docs (`README.md`):** Because this project is built for learning, **every directory created** contains a `README.md` with these six short sections:
   1. **Purpose** — What this folder is responsible for (1–2 sentences).
   2. **Concepts Learned** — The Rust, embedded, or CAN concepts illustrated here.
   3. **Files & Responsibilities** — One-line role for each file in the folder.
   4. **Data Flow** — How inputs enter and outputs leave this module.
   5. **How to Run / Test** — Exact command(s) for verifying just this area.
   6. **Common Pitfalls / Notes** — Gotchas encountered and why decisions were made.

---

## 12. Decision Log / Next Action

- **Next action:** Once you review and approve (or tweak) this `project.md`, we begin **Phase 0**: check your installed Rust/probe-rs toolchain on Windows, create the folder skeleton with per-folder `README.md` files, add `docs/protocol.md`, `docs/hardware-wiring.md`, and `samples/demo_powertrain.dbc`, and then start **Phase 1** (micro:bit v2 LED heartbeat + USB UART echo).
