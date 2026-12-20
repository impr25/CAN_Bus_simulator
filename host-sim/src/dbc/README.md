# `host-sim/src/dbc/` — DBC Database & Signal Codec

## Purpose
Loads `.dbc` files at runtime, extracts messages/signals/cycle times/start values/enums, and converts between physical signal values (e.g., `2500.0 rpm`) and raw CAN frame payloads.

## Concepts Learned
- Bit packing/unpacking: Intel (`@1`, little-endian) vs Motorola (`@0`, big-endian) bit numbering.
- Linear scaling: `physical = raw * factor + offset`, signed vs unsigned signals, min/max clamping.
- Wrapping third-party crates behind a clean internal adapter so swapping parsers (`dbc-rs` ↔ `can-dbc`) stays isolated.

## Files & Responsibilities
- `mod.rs` — Planned DBC loader, defaults builder, `encode_message`, and `decode_frame`.

## Data Flow
Reads a `.dbc` file path into memory, exposes metadata to `app`/`ui`, encodes updated signal maps into `model::CanFrame` payloads, and decodes incoming `CanFrame`s into readable signals.

## How to Run / Test
```powershell
cd host-sim
cargo test dbc
```

## Common Pitfalls / Notes
- Check `samples/demo_powertrain.dbc` and any real target `.dbc` file for `BA_` attributes (`GenMsgCycleTime`, `GenSigStartValue`) and multiplexing support during Phase 4.
- Messages without a cycle time default to manual/on-demand TX until the user assigns a period.
