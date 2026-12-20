// src/bin/mod.rs

#[cfg(all(feature = "ape", cosmo))]
extern crate cosmo_compat as _;

#[cfg(feature = "alloc_tracker")]
pub mod alloc_tracker;
pub mod s4;
#[cfg(test)]
pub mod s4_tests;

use std::process::ExitCode;

#[inline(always)]
pub fn main() -> ExitCode {
    s4::main()
}
