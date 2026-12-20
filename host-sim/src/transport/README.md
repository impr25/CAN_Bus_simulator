# `host-sim/src/transport/` — Serial & Virtual Transports

## Purpose
Abstracts how encoded SLCAN lines move between `host-sim` and either a real BBC micro:bit v2 over USB CDC serial or an in-memory virtual loopback bus (for working without hardware plugged in).

## Concepts Learned
- Trait objects / generics for swappable I/O backends.
- Background reader thread + `std::sync::mpsc` channels to keep the TUI responsive.
- Enumerating USB serial ports and detecting the micro:bit DAPLink CDC device.

## Files & Responsibilities
- `mod.rs` — Planned `Transport` trait, `SerialTransport` (via `serialport`), and `VirtualCanTransport`.

## Data Flow
Accepts outgoing SLCAN commands from `app`, streams `\r`-terminated lines to the serial port (or virtual loop), and pushes incoming lines back to `app` via a channel.

## How to Run / Test
```powershell
cd host-sim
cargo test transport
```

## Common Pitfalls / Notes
- Handle partial reads: a single `read()` call from a COM port may contain half a line or multiple `\r`-terminated lines at once—always buffer until `\r`.
- Detect disconnect errors cleanly instead of spinning in a tight CPU loop.
