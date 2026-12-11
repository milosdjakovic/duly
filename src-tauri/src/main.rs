// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `duly <command>` runs in the terminal, without the window (F033).
    if let Some(code) = duly_lib::command_line() {
        std::process::exit(code);
    }
    duly_lib::run()
}
