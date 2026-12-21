# `firmware` Progress & AI Handoff Snapshot

> **Purpose of this file:** Live implementation status for `firmware/` alone.
> For architecture & roadmap see [../project.md](../project.md). For wire spec see [../docs/protocol.md](../docs/protocol.md).
> For AI onboarding rules see [AGENTS.md](AGENTS.md). For learning concepts see [README.md](README.md).

## 1. Current Snapshot
- **Crate:** `firmware` (`no_std`, target `thumbv7em-none-eabihf`, BBC micro:bit v2 / `nRF52833`)
- **Current Phase:** Phase 0 Complete → Ready to start **Phase 1** (`micro:bit v2 Alive + USB UART Echo`)
- **Overall Status:** `Scaffolded (Deps Configured, Pre-Phase 1)`
- **Last Updated:** `2026-12-21`
- **Toolchain / Target Verified:** `rustc 1.98.0-nightly`, `thumbv7em-none-eabihf` installed, `probe-rs 0.24.0` installed *(upgrade to `>= 0.27` recommended for `defmt 1.x` RTT logs)*

## 2. Phase Progress (This Crate Only)
| Phase | Milestone | Status | Evidence / Notes |
|---|---|---|---|
| Phase 0 | Environment & Repo Skeleton | `Done` | Folder layout, `memory.x`, `build.rs`, `.cargo/config.toml`, `Cargo.toml` Phase 1–2 deps resolved in `Cargo.lock`, Phase 8 deps feature-gated |
| Phase 1 | micro:bit v2 Alive + USB UART Echo | `Planned` | Ready to switch `src/main.rs` to `#![no_std]`/`#![no_main]`, uncomment linker `rustflags`, and bring up LED heartbeat + `UARTE0` echo |
| Phase 2 | Firmware SLCAN Parser + Mock Loopback | `Planned` | `src/protocol/mod.rs` and `src/can/mock.rs` are currently comment stubs |
| Phase 3 | Firmware Periodic TX Scheduler | `Planned` | `src/scheduler/mod.rs` is currently a comment stub |
| Phase 4–6 | Host-side milestones | `N/A (Sibling Crate)` | Tracked in `../host-sim/PROGRESS.md` |
| Phase 7 | Hardening, Watchdog & Polish | `Planned` | Includes `W:<timeout_ms>\r` watchdog and reconnect hardening |
| Phase 8 | Real CAN 2.0 / CAN FD (`mcp2515` / `mcp2518fd`) | `Planned` | Optional deps wired in `Cargo.toml`; driver files are stubs |

## 3. Module Implementation Matrix
| Module / File | State | Implemented Symbols / Behavior | Missing / Next |
|---|---|---|---|
| `Cargo.toml` | `Partial` | Phase 1–2 deps enabled (`microbit-bsp 0.4`, `embassy-nrf 0.4`, `embassy-executor 0.7`, `embassy-time 0.4`, `embassy-sync 0.7`, `defmt 1`, `heapless 0.8`); Phase 8 deps optional behind features; `[profile.dev]`/`[profile.release]` configured | Verify `probe-rs` RTT compatibility once flashing starts |
| `.cargo/config.toml` | `Partial` | Target `thumbv7em-none-eabihf`, `probe-rs` runner, `DEFMT_LOG=info` | Uncomment `rustflags` (`-Tlink.x`, `-Tdefmt.x`) at start of Phase 1 |
| `memory.x` & `build.rs` | `Implemented` | nRF52833 512 KiB Flash / 128 KiB RAM copied to `OUT_DIR` | Ready for Phase 1 linking |
| `src/main.rs` | `Stub` | Module declarations + empty `fn main()` (still lacks `#![no_std]`/`#![no_main]`) | Convert to `#![no_std]`, `#![no_main]`, `#[embassy_executor::main]` in Phase 1 |
| `src/can/mod.rs` & `mock.rs` | `Stub` | Module exports (`mock`, feature-gated `mcp2515`/`mcp2518fd`) | Define FD-ready `CanFrame`, `CanBus` trait, `LoopbackCan` in Phase 2 |
| `src/can/mcp2515.rs` & `mcp2518fd.rs` | `Stub` | Placeholder files | Implement SPI drivers in Phase 8 |
| `src/protocol/mod.rs` | `Stub` | Doc comments only | Implement `no_std` SLCAN + extensions parser/formatter in Phase 2 |
| `src/scheduler/mod.rs` | `Stub` | Doc comments only | Implement 32-slot drift-free periodic TX table in Phase 3 |
| `src/tasks/mod.rs` | `Stub` | Doc comments only | Implement `uart_rx`, `uart_tx`, `can_rx`, `status_led` in Phases 1–3 |

## 4. Cross-Crate Contract Sync (`../docs/protocol.md`)
| Contract Area | `docs/protocol.md` Section | This Crate Status | Sibling Crate (`host-sim`) Sync Note |
|---|---|---|---|
| Transport (`115200 8N1`, `\r`, ignore `\n`, connect flush) | §1 | `Not Started` | Aligned (both `Not Started`) |
| Handshake & Bus Control (`V`, `N`, `S0..S8`, `Y`, `O`, `L`, `C`) | §3, §5 | `Not Started` | Aligned (both `Not Started`) |
| Classic Frames (`t`, `T`), Bus-Closed/RTR NACK, Unsolicited RX | §2, §3 | `Not Started` | Aligned (both `Not Started`) |
| Periodic Scheduler (`P:`, `X:`, `K`, `H`) | §5 | `Not Started` | Aligned (both `Not Started`) |
| Host-Timeout Watchdog (`W:<timeout_ms>\r`) | §5 | `Not Started` | Aligned (both `Not Started`) |
| FD Frame Syntax Rejection (`d`, `D`, `b`, `B` → `\x07`) | §4 | `Not Started` | Aligned (both `Not Started`) |

## 5. Verified Commands & Last Check Results
Run from `firmware/`:

| Command | Last Result | Date | Notes |
|---|---|---|---|
| `cargo check --offline` | `Fail (Expected Pre-Phase 1)` | `2026-12-21` | 3 expected errors (`E0463` missing `#![no_std]`, no prelude, no `#[panic_handler]`) because `src/main.rs` is still boilerplate. All Phase 1–2 crates resolve cleanly offline; Phase 8 `mcp25xx` no longer produces unused-dep warning. |
| `cargo run` (flash via `probe-rs`) | `Not Run` | — | Awaits Phase 1 `#![no_std]` entry point and linker `rustflags` |

## 6. Known Issues, Blockers & Active Decisions
- **[Open — Toolchain]** Installed `probe-rs 0.24.0` predates `defmt 1.x` (used by `microbit-bsp 0.4` + `embassy-nrf 0.4`). Upgrade `probe-rs` to `>= 0.27` before expecting `defmt` RTT logs in Phase 1.
- **[Open — Phase 1 Prep]** `src/main.rs` does not yet compile for `thumbv7em-none-eabihf` until `#![no_std]`, `#![no_main]`, `use {defmt_rtt as _, panic_probe as _};`, and linker `rustflags` in `.cargo/config.toml` are enabled.
- **[Note — Hardware]** DAPLink USB UART has no RTS/CTS flow control (`115200` baud max reliable); plan MCP2515/MCP2518FD hardware RX filters in Phase 8. Also note `P8` (`P0.10`) requires `nfc-pins-as-gpio` if used as CAN `INT`.

## 7. Resume Queue (Exact Next Steps)
1. **[Next — Phase 1a]** Uncomment `rustflags` (`-Tlink.x`, `-Tdefmt.x`) in `.cargo/config.toml`, convert `src/main.rs` to `#![no_std]` / `#![no_main]` with `#[embassy_executor::main]`, `defmt-rtt`, and `panic-probe`, and blink a heartbeat on the micro:bit v2 5×5 LED matrix — *Done when:* `cargo check` succeeds with 0 errors and `cargo run` blinks the LED matrix with RTT logs visible.
2. **[Phase 1b]** Wire `UARTE0` (`P0.06` TX, `P1.08` RX) at `115200` baud (`8N1`) in `src/tasks/mod.rs` to echo `\r`-terminated lines back to a serial monitor — *Done when:* typing lines at `115200` baud echoes cleanly alongside the LED heartbeat.
3. **[Phase 2 Prep]** Add a thin `src/lib.rs` (`#![cfg_attr(not(test), no_std)]`) exporting `protocol` and `scheduler` so pure parsing/slot-table unit tests can run on the host via `cargo test --lib --target x86_64-pc-windows-msvc`.
