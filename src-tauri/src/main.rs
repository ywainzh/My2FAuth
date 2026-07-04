//! My2FAuth desktop application entrypoint.

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    my2fauth_lib::run();
}
