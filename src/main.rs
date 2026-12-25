//! Plumedeck: five quiet games. No ads, no account, no internet.

#![cfg_attr(not(test), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod app;
mod art;
mod cards;
mod gfx;
mod mines;
mod rng;
mod theme;
mod tiles;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Plumedeck is a Windows program. `cargo test` works anywhere.");
}
