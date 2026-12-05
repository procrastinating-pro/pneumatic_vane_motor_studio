//! Wypisuje raport Markdown presetu: `cargo run -p pvm-core --example raport -- standard`
fn main() {
    let p = match std::env::args().nth(1).as_deref() {
        Some("micro") => pvm_core::Preset::Micro,
        Some("heavy") => pvm_core::Preset::Heavy,
        _ => pvm_core::Preset::Standard,
    };
    match pvm_core::design(&pvm_core::DesignInput::preset(p)) {
        Ok(r) => print!("{}", pvm_core::report::markdown(&r)),
        Err(e) => eprintln!("{e}"),
    }
}
