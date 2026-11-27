//! Regenerate the committed Lisp projection from the Rust ABI constants.
//!
//! Usage (from the repository root):
//!   cargo run -p wsm-os-target --example emit_projection > target-contract.lisp

fn main() {
    print!("{}", wsm_os_target::render_contract());
}
