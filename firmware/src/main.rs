//! BBC micro:bit v2 (`nRF52833`) CAN bridge entry point.
//!
//! Boilerplate only. In Phase 1, once `embassy-executor`, `embassy-nrf`,
//! `microbit-bsp`, `defmt`, and `panic-probe` are enabled in `Cargo.toml`,
//! this file will switch to `#![no_std]`, `#![no_main]`, and
//! `#[embassy_executor::main]`.

mod can;
mod protocol;
mod scheduler;
mod tasks;

fn main() {
    // Phase 1+: initialize micro:bit peripherals, spawn Embassy tasks, wire channels.
}
