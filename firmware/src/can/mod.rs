//! CAN domain types (FD-ready `CanFrame`), `CanBus` trait, and backend modules.
//!
//! Planned implementation: Phase 2 (`mock`), Phase 8 (`mcp2515`, `mcp2518fd`).

pub mod mock;

#[cfg(feature = "mcp2515")]
pub mod mcp2515;

#[cfg(feature = "mcp2518fd")]
pub mod mcp2518fd;
