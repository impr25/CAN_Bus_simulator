# `firmware/` — BBC micro:bit v2 Embedded Bridge Crate (`no_std`, Embassy)

## Purpose
Runs on the BBC micro:bit v2 (`nRF52833`) to bridge ASCII SLCAN commands from the laptop over USB serial (`UARTE0`) to a swappable `CanBus` backend, while executing low-jitter firmware-timed periodic CAN transmissions.

## Concepts Learned
- Bare-metal Rust (`#![no_std]`, `#![no_main]`), Cortex-M4F target (`thumbv7em-none-eabihf`), and linker scripts (`memory.x`).
- Asynchronous embedded concurrency with **Embassy** (`async fn` tasks + bounded channels + `Timer::at`).
- Hardware abstraction via traits and Cargo features (`mock-can` now → `mcp2515` → `mcp2518fd`).
- Flashing and RTT debug logging via `probe-rs`.

## Files & Responsibilities
- [AGENTS.md](AGENTS.md) — Self-contained AI agent instructions and non-negotiable invariants for this crate.
- [PROGRESS.md](PROGRESS.md) — Live implementation status, module matrix, verified check outputs, and 6-month handoff resume queue.
- `Cargo.toml` — Crate metadata, feature flags (`mock-can`, `mcp2515`, `mcp2518fd`), Phase 1–2 dependencies (aligned with `microbit-bsp 0.4` / `defmt 1.x`), optional Phase 8 CAN driver dependencies, and embedded profiles.
- `.cargo/config.toml` — Cross-compilation target and `probe-rs run --chip nRF52833_xxAA` runner.
- `memory.x` — nRF52833 Flash (512 KiB) and RAM (128 KiB) regions.
- `build.rs` — Copies `memory.x` into `OUT_DIR` for the linker.
- `src/main.rs` — Entry point boilerplate (becomes `#![no_std]` + `#[embassy_executor::main]` in Phase 1).
- [src/can/](src/can/README.md) — FD-ready `CanFrame`, `CanBus` trait, mock loopback, and future SPI drivers.
- [src/protocol/](src/protocol/README.md) — Zero-heap `no_std` ASCII SLCAN parser/formatter.
- [src/scheduler/](src/scheduler/README.md) — Fixed-capacity (32-slot) periodic TX table.
- [src/tasks/](src/tasks/README.md) — Embassy async tasks (`uart_rx`, `uart_tx`, `can_rx`, `status_led`).

## Data Flow
USB UART (`P1.08` RX) → `tasks::uart_rx` → `protocol` → `scheduler` / `can::CanBus`  
`can::CanBus` RX → `tasks::can_rx` → `protocol` → `tasks::uart_tx` → USB UART (`P0.06` TX)

## How to Run / Test
`thumbv7em-none-eabihf` is already installed on this machine (one-time setup on a new machine: `rustup target add thumbv7em-none-eabihf`).
Check/flash from `firmware/` (flashing activates in Phase 1; upgrade `probe-rs` to `>= 0.27` for `defmt 1.x` RTT logs):
```powershell
cd firmware
cargo check
probe-rs list
```

## Common Pitfalls / Notes
- Never connect micro:bit GPIOs straight to `CAN_H` / `CAN_L`! See [docs/hardware-wiring.md](../docs/hardware-wiring.md).
- `probe-rs` RTT logs use the debug interface, so they can run at the same time as `host-sim` using the COM port.
- Because `build.target` is pinned to `thumbv7em-none-eabihf` in `.cargo/config.toml`, `cargo check` requires that rustup target installed.
