# `host-sim/src/model/` — Domain Models (FD-Ready)

## Purpose
Defines the core data structures used across `host-sim`, designed to support Classical CAN 2.0 in v1 and CAN FD (up to 64 bytes, BRS/ESI flags) later without refactoring.

## Concepts Learned
- Designing future-proof Rust structs and enums with explicit invariants (e.g., 11-bit vs 29-bit CAN IDs, Classic vs FD length rules).
- Keeping domain models free of I/O, UI, and protocol formatting details.
- Serialization/deserialization with `serde` and `toml` for signal default presets.

## Files & Responsibilities
- `mod.rs` — Planned `CanFrame` (`[u8; 64]` + `len`, `is_fd`, `brs`, `esi`), `SignalState`, `MessageState`, and `Preset`.

## Data Flow
Created by `dbc` and `protocol`, mutated by `app`/`engine`, and displayed by `ui`. Mirrors the conceptual `CanFrame` inside `firmware/src/can/`.

## How to Run / Test
```powershell
cd host-sim
cargo test model
```

## Common Pitfalls / Notes
- In v1 Classical CAN mode, reject frames with `len > 8` or `is_fd == true` explicitly instead of silently truncating bytes.
