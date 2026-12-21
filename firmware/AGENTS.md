# `firmware/` — AI Agent Guide (BBC micro:bit v2)

## 1. Crate Identity & Scope
- **Role:** Bare-metal `#![no_std]` Embassy async USB-to-CAN bridge for BBC micro:bit v2 (`nRF52833_xxAA`, target `thumbv7em-none-eabihf`) with low-jitter firmware-timed periodic CAN transmission.
- **Relationship to Sibling Crate:** Independent crate (NO root Cargo workspace). Communicates with `../host-sim/` solely via the ASCII SLCAN + extensions wire contract in [../docs/protocol.md](../docs/protocol.md).
- **Mandatory Cold-Start Reading:**
  1. [PROGRESS.md](PROGRESS.md) — exact current implementation state, verified checks, blockers, and next steps.
  2. [../docs/protocol.md](../docs/protocol.md) — shared serial wire protocol (source of truth).
  3. [../docs/hardware-wiring.md](../docs/hardware-wiring.md) — pinout, 3.3 V safety, and Phase 8 CAN wiring.
  4. [README.md](README.md) — crate architecture and learning concepts.

## 2. Commands (Run Inside `firmware/`)
```powershell
# Default v1 mock/loopback build check
cargo check

# Future hardware feature checks
cargo check --no-default-features --features mcp2515
cargo check --no-default-features --features mcp2518fd

# Check connected micro:bit v2 DAPLink probe
probe-rs list

# Flash and stream defmt RTT logs (Phase 1+)
cargo run
```
*(Once `src/lib.rs` with `#![cfg_attr(not(test), no_std)]` is added for `protocol`/`scheduler`, host unit tests run via `cargo test --lib --target x86_64-pc-windows-msvc`.)*

## 3. Non-Negotiable Invariants
- **`#![no_std]` & zero heap:** Use fixed-capacity `heapless` types and bounded Embassy channels; never add `alloc` unless ADR explicitly changes.
- **FD-ready `CanFrame`:** Store `[u8; 64]` + `len` (`is_fd`, `brs`, `esi`), validate `len <= 8` in v1 Classical mode, and return `\x07` on FD frames (`d`/`D`/`b`/`B`) and RTR frames (`r`/`R`) while logging the rejection reason via `defmt::warn!`.
- **Single UART TX owner:** Only `tasks::uart_tx` writes to `UARTE0` TX (`P0.06`) so ACK/NACK, stats, and unsolicited RX frames never interleave mid-line.
- **Phase-preserving periodic updates:** Updating an existing `P:<ms>:<frame>` slot keyed by `(id, is_extended)` must replace payload/period in place without resetting `next_deadline`. Reject `period_ms == 0` and reject TX/`P:` when bus is closed (`C`) or listen-only (`L`).
- **3.3 V hardware safety:** Never instruct wiring micro:bit GPIO directly to `CAN_H`/`CAN_L` or to a 5 V transceiver output (`TJA1050` `RXD`/`SO`). Note `P8` (`P0.10`) doubles as `NFC2` on `nRF52833` (needs `nfc-pins-as-gpio` if used as CAN `INT`).
- **Dependency alignment:** `microbit-bsp 0.4` + `embassy-nrf 0.4` use `defmt 1.x` and `embassy-sync 0.7`. Keep Phase 8 CAN driver crates optional behind `mcp2515` / `mcp2518fd` features.

## 4. Documentation Maintenance Rule
After any meaningful code, dependency, config, protocol, or milestone change in `firmware/`:
1. Update [../docs/protocol.md](../docs/protocol.md) or [../docs/hardware-wiring.md](../docs/hardware-wiring.md) **first** if any shared contract or pinout changed.
2. Update [PROGRESS.md](PROGRESS.md) with verified module states, command outputs, blockers, sibling sync flags, and exact next steps.
3. Update [README.md](README.md) and any touched `src/<module>/README.md` (preserving all 6 ADR-009 sections).
4. Follow [../.agents/skills/crate-doc-handoff/SKILL.md](../.agents/skills/crate-doc-handoff/SKILL.md).
