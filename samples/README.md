# `samples/` — Teaching Inputs & Example DBC Files

## Purpose
Provides self-contained sample inputs so you can learn, unit-test, and demo the entire simulator pipeline without needing a proprietary vehicle `.dbc` file or a physical ECU.

## Concepts Learned
- Anatomy of a Vector `.dbc` file: `BO_` (messages), `SG_` (signals), bit start/length, `@1+` (Intel unsigned), `@0+` (Motorola unsigned), `(factor,offset)`, `[min|max]`, `BA_` attributes (`GenMsgCycleTime`, `GenSigStartValue`), and `VAL_` enum tables.

## Files & Responsibilities
- [demo_powertrain.dbc](demo_powertrain.dbc) — Synthetic 3-message Classical CAN 2.0 powertrain database:
  - `0x100` (`EngineData`, 8 bytes, 100 ms): `EngineRPM`, `ThrottlePos`, `CoolantTemp`, `EngineRunning`
  - `0x200` (`VehicleDynamics`, 8 bytes, 50 ms): `VehicleSpeed`, `BrakePressed`, `SteeringAngle` (signed!)
  - `0x300` (`TransmissionStatus`, 8 bytes, 500 ms): `Gear` (enum `VAL_`), `FaultActive`

## Data Flow
Loaded by `host-sim/src/dbc/` at startup (via `--dbc samples/demo_powertrain.dbc` or interactive startup prompt).

## How to Run / Test
Once Phase 4 is implemented:
```powershell
cd ..\host-sim
cargo test
cargo run -- --dbc ..\samples\demo_powertrain.dbc --virtual
```

## Common Pitfalls / Notes
- Note the difference between **Intel (`@1`)** little-endian bit numbering and **Motorola (`@0`)** big-endian bit numbering—both are exercised intentionally in `demo_powertrain.dbc`.
- `CoolantTemp` uses offset `-40` (raw `0` = `-40 °C`, raw `130` = `90 °C`), a classic automotive convention.
- `VehicleSpeed` is packed with Motorola byte order (`@0+`), while `SteeringAngle` uses signed two's-complement (`@1-`).
