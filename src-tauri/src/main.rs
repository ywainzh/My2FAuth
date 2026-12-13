//! Vaultick desktop application entrypoint.

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    vaultick_lib::run();
}
