# `host-sim/` — Laptop CAN Network Simulator Crate (`std`)

## Purpose
Desktop Rust crate responsible for loading `.dbc` files, managing default signal values and presets, running time-varying signal modifiers (holds, toggles, ramps, multi-signal scenarios), speaking ASCII SLCAN to the BBC micro:bit v2, and rendering the interactive `ratatui` TUI.

## Concepts Learned
- Independent `std` Rust binary + library crate (`lib.rs` + `main.rs`) for clean unit testing.
- Synchronous multi-threading with `std::thread` and `std::sync::mpsc` channels (avoiding unnecessary `tokio` complexity).
- Separating pure domain logic (`model`, `dbc`, `engine`, `protocol`) from I/O (`transport`) and presentation (`ui`).

## Files & Responsibilities
- [AGENTS.md](AGENTS.md) — Self-contained AI agent instructions and non-negotiable invariants for this crate.
- [PROGRESS.md](PROGRESS.md) — Live implementation status, module matrix, verified check outputs, and 6-month handoff resume queue.
- `Cargo.toml` — Crate metadata and planned dependencies (commented out until their phase starts).
- `src/lib.rs` — Library root exporting internal modules for reuse and tests.
- `src/main.rs` — Thin binary entry point (CLI parsing, panic hook, startup/shutdown).
- [src/app/](src/app/README.md) — Application state machine and event loop.
- [src/dbc/](src/dbc/README.md) — `.dbc` loading, defaults extraction, and signal encode/decode.
- [src/engine/](src/engine/README.md) — Signal modifiers (static, hold, toggle, ramp, scenarios).
- [src/model/](src/model/README.md) — FD-ready domain types (`CanFrame`, signals, presets).
- [src/protocol/](src/protocol/README.md) — Host-side ASCII SLCAN + extension codec.
- [src/transport/](src/transport/README.md) — USB serial port and virtual loopback transports.
- [src/ui/](src/ui/README.md) — `ratatui` screens, tables, editors, and live log pane.

## Data Flow
`ui` → `app` → `engine` → `dbc` → `protocol` → `transport` → USB Serial (micro:bit v2)  
USB Serial RX → `transport` → `protocol` → `dbc` → `app` → `ui`

## How to Run / Test
```powershell
cd host-sim
cargo check
cargo test
```

## Common Pitfalls / Notes
- On Windows, close any serial monitor (PuTTY, CoolTerm, etc.) before connecting to the micro:bit COM port—Windows enforces exclusive access.
- Always install a panic hook before entering `crossterm` raw mode in Phase 6 so your terminal is restored if anything panics.
