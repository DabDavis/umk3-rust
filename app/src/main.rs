#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    umk3::cli()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
