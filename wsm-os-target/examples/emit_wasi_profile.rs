//! Regenerate the committed WASI profile projections from the Rust constants.
//!
//! Usage (from the repository root):
//!   cargo run -p wsm-os-target --example emit_wasi_profile > wasi-profile.lisp
//!   cargo run -p wsm-os-target --example emit_wasi_profile -- --json > wasi-profile.json

fn main() {
    let json = std::env::args().skip(1).any(|arg| arg == "--json");
    if json {
        print!("{}", wsm_os_target::wasi::render_wasi_profile_json());
    } else {
        print!("{}", wsm_os_target::wasi::render_wasi_profile());
    }
}
