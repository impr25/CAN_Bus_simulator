# `firmware/src/can/` — CAN Trait & Hardware Backends

## Purpose
Defines the FD-ready `CanFrame` type and `CanBus` abstraction so the rest of the firmware works identically with today's mock loopback backend and tomorrow's real SPI CAN hardware (`MCP2515` or `MCP2518FD`).

## Concepts Learned
- Trait-based Hardware Abstraction Layer (HAL) decoupling application logic from silicon.
- Conditional compilation using Cargo features (`#[cfg(feature = "mcp2515")]`).
- Zero-heap fixed-size CAN FD buffers (`[u8; 64]` + `len`).

## Files & Responsibilities
- `mod.rs` — Module exports and planned `CanFrame` / `CanBus` trait definitions.
- `mock.rs` — `LoopbackCan` echoing TX frames back as RX frames (v1 default, `mock-can` feature).
- `mcp2515.rs` — Future Classical CAN 2.0 SPI driver (`mcp2515` feature, Phase 8a).
- `mcp2518fd.rs` — Future CAN FD SPI driver (`mcp2518fd` feature, Phase 8b).

## Data Flow
Receives transmit requests from `scheduler` and `tasks::uart_rx`; yields received frames to `tasks::can_rx`.

## How to Run / Test
```powershell
cd firmware
cargo check
cargo check --no-default-features --features mcp2515
cargo check --no-default-features --features mcp2518fd
```

## Common Pitfalls / Notes
- Check crystal oscillator frequency (8 MHz vs 16 MHz) when bringing up `mcp2515.rs` in Phase 8.
- Follow the 3.3 V safety checklist in [docs/hardware-wiring.md](../../../docs/hardware-wiring.md).
