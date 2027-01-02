//! Rust reimplementation of the Linux DOOM 1.10 engine.
//!
//! The port is being built subsystem-by-subsystem. This crate deliberately
//! keeps the original 16.16 arithmetic and WAD lookup rules explicit.

pub mod fixed;
pub mod wad;

pub const VERSION: u32 = 110;
pub const TICRATE: u32 = 35;
pub const SCREEN_WIDTH: usize = 320;
pub const SCREEN_HEIGHT: usize = 200;
