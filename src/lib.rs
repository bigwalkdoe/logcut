//! Shared, UI-free core for the `logcut` binary.

#[cfg(feature = "cli")]
pub mod agent;
pub mod core;
#[cfg(feature = "http")]
pub mod http;
#[cfg(feature = "cli")]
pub mod license;
#[cfg(feature = "mcp")]
pub mod mcp;
