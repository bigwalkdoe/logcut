//! Shared, UI-free core for the `logcut` binary.

#[cfg(feature = "cli")]
pub mod agent;
pub mod core;
#[cfg(feature = "http")]
pub mod http;
#[cfg(feature = "cli")]
pub mod license;
#[cfg(feature = "arcvanti-license-sdk")]
pub mod license_sdk;

#[cfg(feature = "mcp")]
pub mod mcp;
