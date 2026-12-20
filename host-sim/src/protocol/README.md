# `host-sim/src/protocol/` — ASCII SLCAN Codec (Host Side)

## Purpose
Encodes host commands (`S`, `O`, `C`, `V`, `Y`, `P`, `X`, `K`, `H`, `t`/`T`) into `\r`-terminated ASCII strings and decodes incoming lines (ACK, NACK, unsolicited RX frames, version, heartbeat stats).

## Concepts Learned
- Writing strict, panic-free protocol parsers returning typed `Result<_, ProtocolError>`.
- Demultiplexing synchronous command ACKs from asynchronous unsolicited RX frames on one serial stream.
- CAN FD DLC encoding table (`9..F` ↔ `12, 16, 20, 24, 32, 48, 64` bytes).

## Files & Responsibilities
- `mod.rs` — Planned command encoder, line parser, and round-trip unit tests.

## Data Flow
Translates between `model::CanFrame` / control commands and raw ASCII byte lines passed to/from `transport`.

## How to Run / Test
```powershell
cd host-sim
cargo test protocol
```

## Common Pitfalls / Notes
- Always check [docs/protocol.md](../../../docs/protocol.md) before changing syntax so `host-sim` and `firmware` never drift apart.
- Trim only `\r` (and tolerate `\n` if someone tests manually with a terminal sending CRLF).
