# `firmware/src/tasks/` — Embassy Async Tasks

## Purpose
Holds the concurrent Embassy tasks that run cooperatively on the micro:bit v2 (`uart_rx`, `uart_tx`, `can_rx`, and `status_led`) and communicate through bounded typed channels.

## Concepts Learned
- Cooperative multitasking (`async`/`await` on a single Cortex-M4F core, no RTOS threads required).
- Decoupling producer/consumer rates using `embassy_sync::channel::Channel`.
- Configuring micro:bit v2 `UARTE0` on `P0.06` (TX) and `P1.08` (RX).

## Files & Responsibilities
- `mod.rs` — Planned task entry points (`#[embassy_executor::task]`).

## Data Flow
- `uart_rx`: DAPLink USB UART → line buffer → `protocol` parser → control/TX channels.
- `can_rx`: `can::CanBus` RX → TX-line channel.
- `uart_tx`: drains ACK/NACK/stats/RX-frame messages → DAPLink USB UART.
- `status_led`: displays heartbeat, TX/RX blink, or error pattern on the 5×5 LED matrix.

## How to Run / Test
First verified in Phase 1 with LED heartbeat + USB UART echo at `115200` baud.

## Common Pitfalls / Notes
- Keep `uart_tx` as the **sole owner** of the UART TX handle so responses never interleave mid-line.
- Size channels carefully so a burst of RX frames drops or counts cleanly rather than deadlocking the scheduler.
