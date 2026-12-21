# `firmware/src/protocol/` — `no_std` ASCII SLCAN Codec

## Purpose
Parses incoming `\r`-terminated ASCII commands from the laptop without heap allocation and formats outgoing responses (`\r` ACK, `\x07` NACK, `V:...`, `H:...`, and RX CAN frames).

## Concepts Learned
- Parsing protocols in `no_std` using byte slices (`&[u8]`) and `heapless::String` / `heapless::Vec`.
- Rejecting malformed commands gracefully without panicking on a microcontroller.

## Files & Responsibilities
- `mod.rs` — Planned command parser, frame formatter, and error codes.

## Data Flow
Receives raw line buffers from `tasks::uart_rx`, emits typed commands to `scheduler`/`can`, and formats responses/RX frames for `tasks::uart_tx`.

## How to Run / Test
Verify live over USB serial in Phase 2 (115,200 baud, `8N1`): send `V\r`, `S6\r`, `Y:2\r`, `O\r`, `t1232AABB\r`.

## Common Pitfalls / Notes
- Keep command syntax strictly aligned with [docs/protocol.md](../../../docs/protocol.md) and `host-sim/src/protocol/`.
- Bound line buffer sizes (e.g., 160 bytes) so a noisy serial line or future 64-byte FD frame never overflows RAM.
- Ignore leading/trailing `\n` around `\r` so Windows serial monitors sending CRLF work cleanly, and log specific NACK causes via `defmt::warn!` while keeping `\x07` on the wire.
