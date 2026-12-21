# `host-sim` Progress & AI Handoff Snapshot

> **Purpose of this file:** Live implementation status for `host-sim/` alone.
> For architecture & roadmap see [../project.md](../project.md). For wire spec see [../docs/protocol.md](../docs/protocol.md).
> For AI onboarding rules see [AGENTS.md](AGENTS.md). For learning concepts see [README.md](README.md).

## 1. Current Snapshot
- **Crate:** `host-sim` (`std`, host desktop binary + library)
- **Current Phase:** Phase 0 Complete — awaiting **Phase 4** (`Host Foundation: Model, SLCAN, Virtual Bus & DBC`) *(can also be developed independently ahead of firmware using `VirtualCanTransport`)*
- **Overall Status:** `Scaffolded (Boilerplate Only)`
- **Last Updated:** `2026-12-21`
- **Toolchain / Target Verified:** `rustc 1.98.0-nightly`, `x86_64-pc-windows-msvc` installed

## 2. Phase Progress (This Crate Only)
| Phase | Milestone | Status | Evidence / Notes |
|---|---|---|---|
| Phase 0 | Environment & Repo Skeleton | `Done` | Crate layout, `src/lib.rs`, `src/main.rs`, 7 module stubs & per-folder `README.md`s created; `samples/demo_powertrain.dbc` ready (including `ECU_POWERTRAIN` RX message) |
| Phase 1–3 | Firmware milestones | `N/A (Sibling Crate)` | Tracked in `../firmware/PROGRESS.md` |
| Phase 4 | Host Foundation: Model, SLCAN, Virtual Bus & DBC | `Planned` | Dependencies currently commented out in `Cargo.toml` |
| Phase 5 | Host Signal Modifier Engine | `Planned` | `src/engine/mod.rs` is a stub |
| Phase 6 | Full `ratatui` TUI | `Planned` | `src/app/mod.rs` and `src/ui/mod.rs` are stubs |
| Phase 7 | Hardening, Reconnect & Polish | `Planned` | Includes `W:<timeout_ms>\r` watchdog integration and disconnect recovery |

## 3. Module Implementation Matrix
| Module / File | State | Implemented Symbols / Behavior | Missing / Next |
|---|---|---|---|
| `Cargo.toml` | `Stub` | Package metadata only; all Phase 4 & Phase 6 crates commented out | Uncomment Phase 4 crates (`clap`, `dbc-rs`, `serialport`, `serde`, `toml`, `anyhow`, `thiserror`) when starting Phase 4 |
| `src/lib.rs` | `Implemented` | Exports `app`, `dbc`, `engine`, `model`, `protocol`, `transport`, `ui` | Ready for unit/integration tests |
| `src/main.rs` | `Stub` | Empty `fn main()` | Add CLI flag parsing, panic hook, and app startup in Phases 4–6 |
| `src/model/mod.rs` | `Stub` | Comment placeholder | Implement FD-ready `CanFrame`, `SignalState`, `MessageState`, `Preset` (Phase 4) |
| `src/protocol/mod.rs` | `Stub` | Comment placeholder | Implement SLCAN + extensions encoder/decoder & RX demuxer (Phase 4) |
| `src/dbc/mod.rs` | `Stub` | Comment placeholder | Wrap `dbc-rs`, load `samples/demo_powertrain.dbc`, handle raw `GenSigStartValue` & `BU_` TX node filtering (Phase 4) |
| `src/transport/mod.rs` | `Stub` | Comment placeholder | Implement `Transport` trait, `VirtualCanTransport`, and `SerialTransport` (Phase 4) |
| `src/engine/mod.rs` | `Stub` | Comment placeholder | Implement Static, Hold/Pulse, Toggle, Ramp, Multi-Signal Scenarios with injected time (Phase 5) |
| `src/app/mod.rs` | `Stub` | Comment placeholder | Implement Elm-style state machine & event loop (Phase 6) |
| `src/ui/mod.rs` | `Stub` | Comment placeholder | Implement `ratatui` startup wizard, signal table, modifier modal, TX/RX log pane (Phase 6) |

## 4. Cross-Crate Contract Sync (`../docs/protocol.md`)
| Contract Area | `docs/protocol.md` Section | This Crate Status | Sibling Crate (`firmware`) Sync Note |
|---|---|---|---|
| Transport (`115200 8N1`, `\r`, ignore `\n`, 1 in-flight cmd, connect flush) | §1 | `Not Started` | Aligned (both `Not Started`) |
| Handshake & Bus Control (`V`, `N`, `S0..S8`, `Y`, `O`, `L`, `C`) | §3, §5 | `Not Started` | Aligned (both `Not Started`) |
| Classic Frames (`t`, `T`) & Unsolicited RX Demux | §2, §3 | `Not Started` | Aligned (both `Not Started`) |
| Periodic Scheduler (`P:`, `X:`, `K`, `H`) | §5 | `Not Started` | Aligned (both `Not Started`) |
| Host-Timeout Watchdog (`W:<timeout_ms>\r`) | §5 | `Not Started` | Aligned (both `Not Started`) |
| FD Frame DLC Mapping (`9..F` ↔ `12..64`) | §4 | `Not Started` | Aligned (both `Not Started`) |

## 5. Verified Commands & Last Check Results
Run from `host-sim/`:

| Command | Last Result | Date | Notes |
|---|---|---|---|
| `cargo check --offline` | `Pass` | `2026-12-21` | Finished cleanly in 0.13s (boilerplate only, zero warnings) |
| `cargo test --offline` | `Fail (Missing MSVC Linker)` | `2026-12-21` | `error: linker 'link.exe' not found` in sandboxed shell — verify Visual Studio Build Tools (Desktop development with C++) is installed and on `PATH` (or run from a VS Developer PowerShell) before Phase 4 testing |

## 6. Known Issues, Blockers & Active Decisions
- **[Open — Windows Linker]** `cargo test` requires MSVC `link.exe` (`Visual Studio Build Tools` with C++ workload) for `x86_64-pc-windows-msvc` executables/test binaries. Verify `link.exe` availability outside the sandbox or install VS Build Tools before starting Phase 4.
- **[Note — DBC Verification]** In Phase 4, test `dbc-rs` against `../samples/demo_powertrain.dbc` (`BA_ "GenMsgCycleTime"`, raw `BA_ "GenSigStartValue"`, `VAL_` enums, Intel `@1+`, Motorola `@0+`, signed `@1-`, and `BU_` sender nodes `SIM_HOST` vs `ECU_POWERTRAIN`). Fall back to `can-dbc` inside `src/dbc/` if `dbc-rs` lacks any needed attribute.

## 7. Resume Queue (Exact Next Steps)
1. **[Next — Env Check]** Verify `cargo test` links cleanly in a normal Windows terminal with MSVC Build Tools (`link.exe`) available — *Done when:* `cd host-sim; cargo test` compiles and passes (0 tests, exit 0).
2. **[Phase 4a]** Uncomment Phase 4 dependencies in `Cargo.toml` and implement `src/model/mod.rs` (FD-ready `CanFrame` with Classical `len <= 8` validation) + `src/protocol/mod.rs` (SLCAN + `P:`/`X:`/`K`/`Y:`/`H`/`W:` codec + unsolicited RX demux) — *Done when:* unit tests pass for 11-bit, 29-bit, FD DLC `9..F`, malformed inputs, and CRLF tolerance.
3. **[Phase 4b]** Implement `src/dbc/mod.rs` and `src/transport/mod.rs` (`VirtualCanTransport` + `SerialTransport`) — *Done when:* round-trip encode/decode unit tests pass on all 4 messages of `../samples/demo_powertrain.dbc`, including raw `GenSigStartValue` conversion and `SIM_HOST` vs `ECU_POWERTRAIN` node filtering.
