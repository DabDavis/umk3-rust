// (No terminal window beside the game on Windows.)
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    umk3::cli()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
