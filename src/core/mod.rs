//! Pure client logic, independent of the game host so it can be unit tested.
//!
//! The core API is wider than any one milestone's hooks use; these items are covered by the
//! unit tests and wired into hooks as their milestone lands.
#![allow(dead_code)]

pub mod commands;
pub mod module;
pub mod registry;
pub mod settings;
