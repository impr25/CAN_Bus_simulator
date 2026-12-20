# `firmware/src/scheduler/` — Periodic CAN TX Scheduler

## Purpose
Stores up to 32 active cyclic CAN messages and transmits each one on an accurate firmware schedule (`embassy_time::Instant` / `Timer::at`), independent of USB serial jitter.

## Concepts Learned
- Fixed-capacity slot tables in `no_std` (32 slots × ~84 bytes ≈ 2.7 KiB of the nRF52833's 128 KiB RAM).
- Drift-free periodic scheduling (`next_deadline += period` vs naive `sleep(period)`).
- Phase-preserving updates: changing a frame's bytes updates the slot **in place** without resetting `next_deadline`.

## Files & Responsibilities
- `mod.rs` — Planned `PeriodicSlot`, `Scheduler` table (`upsert`, `remove`, `clear`, `next_due`), and async runner.

## Data Flow
Receives slot updates (`P:`), removals (`X:`), and clears (`K`) from `tasks::uart_rx`; dispatches due frames to `can::CanBus` and updates TX counters reported by `H\r`.

## How to Run / Test
Verify in Phase 3 via serial monitor: `P:500:t12320001\r` emits every 500 ms; `P:500:t123200FF\r` updates bytes without phase reset; `K\r` stops all slots.

## Common Pitfalls / Notes
- Reject `period_ms == 0` so a bad command cannot spin the scheduler in a tight loop and starve UART tasks.
- If a slot falls behind deadline (e.g., bus congested), clamp recovery so it does not burst dozens of stale catch-up frames.
