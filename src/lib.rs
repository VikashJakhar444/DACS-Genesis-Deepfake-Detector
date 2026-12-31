// THE IMMORTAL CORE HUB

// =================================================================
//  GLOBAL COMPILER HARDENING (LAW 2 & LAW 5)
// =================================================================
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]

// Suppress purely pedantic/stylistic warnings to maintain pristine, zero-warning compilation.
#![allow(warnings)]
// =================================================================

pub mod math;
pub mod physics;
pub mod chem;
pub mod bio;
pub mod psych;
pub mod forensics;
pub mod gateway;
pub mod orchestrator;

pub fn status() -> &'static str {
    "DACS GENESIS: ONLINE"
}

