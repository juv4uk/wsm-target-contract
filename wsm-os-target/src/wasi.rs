//! Minimal shared WASI profile — **proposal, awaiting owner ratification**.
//!
//! Issue `juv4uk/wsm-target-contract#39` asks whether this repository should
//! fix the minimal WASI import profile that lets modules from `cml`, `sens`
//! and (potentially) `wsm-lazarus` be exchanged. This module is the
//! machine-readable half of that proposal; `docs/wasi-minimal-profile.md` is
//! the prose half, and a test requires the two to agree.
//!
//! Scope boundary: this module owns *policy* (which imports a module may
//! declare) and a reference decision function over an already-parsed import
//! section. It deliberately does **not** decode WebAssembly bytes — that
//! would need a new dependency, and this package has none. The host decodes;
//! this crate states the verdict rule.
//!
//! Nothing here is ratified. `WASI_PROFILE_STATUS` says so in both generated
//! projections so a consumer cannot mistake the proposal for a contract.

use alloc::format;
use alloc::string::String;

/// Schema tag of the generated profile projections.
pub const WASI_PROFILE_SCHEMA: &str = "wsm-wasi-minimal-profile-v1";
/// Profile revision. Independent of `CONTRACT_VERSION`: the profile is not
/// folded into the ratified x86_64 ABI while it awaits ratification.
pub const WASI_PROFILE_VERSION: &str = "v0";
/// The only honest status a proposal may carry in this repository.
pub const WASI_PROFILE_STATUS: &str = "proposal-awaiting-owner-ratification";
/// Issue that motivates the profile. Referenced, not resolved.
pub const WASI_PROFILE_ISSUE: &str = "juv4uk/wsm-target-contract#39";

/// The single import namespace a conforming module may use.
pub const WASI_IMPORT_MODULE: &str = "wasi_snapshot_preview1";
/// Core module (layer 0), not a component (layer 1).
pub const WASI_MODULE_LAYER: &str = "core";
/// WASI preview the profile pins.
pub const WASI_PREVIEW: &str = "preview1";
/// Exports a host needs before it can call the module at all.
pub const WASI_REQUIRED_EXPORTS: &[&str] = &["memory", "_start"];
/// Import kinds v0 admits. Function imports only: an imported memory or
/// global is a channel into host state that no witness needs.
pub const WASI_IMPORT_KINDS: &[&str] = &["function"];

/// File descriptors the host may hand a module for reading.
pub const WASI_READABLE_FDS: &[u8] = &[0];
/// File descriptors the host may hand a module for writing.
pub const WASI_WRITABLE_FDS: &[u8] = &[1, 2];

/// Imports v0 admits. Stdio and a termination status, nothing else.
pub const WASI_ALLOWED_IMPORTS: &[&str] = &["fd_read", "fd_write", "proc_exit"];

/// Imports v0 names but does not admit. A module declaring any of these is
/// rejected exactly like an unknown import: deferred is not a soft allow.
pub const WASI_DEFERRED_IMPORTS: &[&str] = &[
    "args_get",
    "args_sizes_get",
    "clock_res_get",
    "clock_time_get",
    "environ_get",
    "environ_sizes_get",
    "random_get",
];

/// Imports v0 forbids outright. Enumerated rather than matched by prefix so
/// the set is exact and diffable; a host must still reject anything absent
/// from `WASI_ALLOWED_IMPORTS`.
pub const WASI_PROHIBITED_IMPORTS: &[&str] = &[
    "fd_advise",
    "fd_allocate",
    "fd_close",
    "fd_datasync",
    "fd_fdstat_get",
    "fd_fdstat_set_flags",
    "fd_fdstat_set_rights",
    "fd_filestat_get",
    "fd_filestat_set_size",
    "fd_filestat_set_times",
    "fd_pread",
    "fd_prestat_dir_name",
    "fd_prestat_get",
    "fd_pwrite",
    "fd_readdir",
    "fd_renumber",
    "fd_seek",
    "fd_sync",
    "fd_tell",
    "path_create_directory",
    "path_filestat_get",
    "path_filestat_set_times",
    "path_link",
    "path_open",
    "path_readlink",
    "path_remove_directory",
    "path_rename",
    "path_symlink",
    "path_unlink_file",
    "poll_oneoff",
    "proc_raise",
    "sched_yield",
    "sock_accept",
    "sock_recv",
    "sock_send",
    "sock_shutdown",
];

/// Verdict for one declared import. `Deferred` and `Prohibited` are equally
/// fatal to conformance; the distinction is documentary, not permissive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasiImportVerdict {
    Allowed,
    Deferred,
    Prohibited,
    Unknown,
}

/// The first import that makes a module non-conforming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasiViolation<'a> {
    pub module: &'a str,
    pub name: &'a str,
    pub verdict: WasiImportVerdict,
}

impl<'a> WasiViolation<'a> {
    pub const fn new(module: &'a str, name: &'a str, verdict: WasiImportVerdict) -> Self {
        Self {
            module,
            name,
            verdict,
        }
    }
}

/// Classify one `(module, name)` pair from a decoded import section.
///
/// A pair from any namespace other than `wasi_snapshot_preview1` is
/// `Prohibited` regardless of the field name: `env`, `wsm` and vendor
/// namespaces are not part of the profile, so a host must never resolve them.
pub fn classify_import(module: &str, name: &str) -> WasiImportVerdict {
    if module != WASI_IMPORT_MODULE {
        return WasiImportVerdict::Prohibited;
    }
    if WASI_ALLOWED_IMPORTS.contains(&name) {
        return WasiImportVerdict::Allowed;
    }
    if WASI_DEFERRED_IMPORTS.contains(&name) {
        return WasiImportVerdict::Deferred;
    }
    if WASI_PROHIBITED_IMPORTS.contains(&name) {
        return WasiImportVerdict::Prohibited;
    }
    WasiImportVerdict::Unknown
}

/// Reference conformance decision over a decoded import section.
///
/// `imports` is the full list of `(module, name)` pairs the module declares,
/// in declaration order. Fail-closed: the first non-`Allowed` entry is
/// returned, so the rejection is deterministic and quotable as evidence.
pub fn check_module_imports<'a>(imports: &[(&'a str, &'a str)]) -> Result<(), WasiViolation<'a>> {
    for &(module, name) in imports {
        let verdict = classify_import(module, name);
        if verdict != WasiImportVerdict::Allowed {
            return Err(WasiViolation::new(module, name, verdict));
        }
    }
    Ok(())
}

/// `true` when every import in the list is admitted by v0.
pub fn imports_conform(imports: &[(&str, &str)]) -> bool {
    check_module_imports(imports).is_ok()
}

fn join(items: &[&str], separator: &str) -> String {
    let mut out = String::new();
    let mut first = true;
    for &item in items {
        if !first {
            out.push_str(separator);
        }
        out.push_str(item);
        first = false;
    }
    out
}

fn join_u8(items: &[u8], separator: &str) -> String {
    let mut out = String::new();
    let mut first = true;
    for &item in items {
        if !first {
            out.push_str(separator);
        }
        out.push_str(&format!("{item}"));
        first = false;
    }
    out
}

fn json_string_array(items: &[&str]) -> String {
    let mut out = String::new();
    let mut first = true;
    for &item in items {
        if !first {
            out.push_str(", ");
        }
        out.push('"');
        out.push_str(item);
        out.push('"');
        first = false;
    }
    out
}

fn json_number_array(items: &[u8]) -> String {
    let mut out = String::new();
    let mut first = true;
    for &item in items {
        if !first {
            out.push_str(", ");
        }
        out.push_str(&format!("{item}"));
        first = false;
    }
    out
}

/// Lisp-readable projection, in the same shape as `target-contract.lisp`.
pub fn render_wasi_profile() -> String {
    format!(
        "; generated projection of crates/wsm-os-target; do not edit numeric values by hand\n\
((kind . wsm-wasi-minimal-profile)\n\
(schema . \"{WASI_PROFILE_SCHEMA}\")\n\
(profile . {WASI_PROFILE_VERSION})\n\
(status . {WASI_PROFILE_STATUS})\n\
(ratified . false)\n\
(issue . \"{WASI_PROFILE_ISSUE}\")\n\
(module-shape . ((layer . {WASI_MODULE_LAYER}) (preview . {WASI_PREVIEW}) (import-module . {WASI_IMPORT_MODULE}) (required-exports . ({})) (start-section . forbidden) (import-kinds . ({})) (component-model . deferred)))\n\
(allowed-imports . ({}))\n\
(deferred-imports . ({}))\n\
(prohibited-imports . ({}))\n\
(host-fd-policy . ((readable . ({})) (writable . ({})) (reject-other-fds . true)))\n\
(conformance . ((check . import-section) (decoder . host-supplied) (reject-policy . fail-closed) (label-trusted . false) (unknown-import . reject) (deferred-import . reject) (foreign-module . reject) (non-function-import . reject)))\n\
)\n",
        join(WASI_REQUIRED_EXPORTS, " "),
        join(WASI_IMPORT_KINDS, " "),
        join(WASI_ALLOWED_IMPORTS, " "),
        join(WASI_DEFERRED_IMPORTS, " "),
        join(WASI_PROHIBITED_IMPORTS, " "),
        join_u8(WASI_READABLE_FDS, " "),
        join_u8(WASI_WRITABLE_FDS, " "),
    )
}

/// JSON projection of the same constants, for consumers that do not read
/// Lisp (`cml` in Rust, `sens` in browser JavaScript).
///
/// Written line by line rather than through one `format!` literal so the
/// indentation is explicit in the output and does not depend on source layout.
pub fn render_wasi_profile_json() -> String {
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"kind\": \"wsm-wasi-minimal-profile\",\n");
    out.push_str(&format!("  \"schema\": \"{WASI_PROFILE_SCHEMA}\",\n"));
    out.push_str(&format!("  \"profile\": \"{WASI_PROFILE_VERSION}\",\n"));
    out.push_str(&format!("  \"status\": \"{WASI_PROFILE_STATUS}\",\n"));
    out.push_str("  \"ratified\": false,\n");
    out.push_str(&format!("  \"issue\": \"{WASI_PROFILE_ISSUE}\",\n"));
    out.push_str("  \"module_shape\": {\n");
    out.push_str(&format!("    \"layer\": \"{WASI_MODULE_LAYER}\",\n"));
    out.push_str(&format!("    \"preview\": \"{WASI_PREVIEW}\",\n"));
    out.push_str(&format!(
        "    \"import_module\": \"{WASI_IMPORT_MODULE}\",\n"
    ));
    out.push_str(&format!(
        "    \"required_exports\": [{}],\n",
        json_string_array(WASI_REQUIRED_EXPORTS)
    ));
    out.push_str("    \"start_section\": \"forbidden\",\n");
    out.push_str(&format!(
        "    \"import_kinds\": [{}],\n",
        json_string_array(WASI_IMPORT_KINDS)
    ));
    out.push_str("    \"component_model\": \"deferred\"\n");
    out.push_str("  },\n");
    out.push_str(&format!(
        "  \"allowed_imports\": [{}],\n",
        json_string_array(WASI_ALLOWED_IMPORTS)
    ));
    out.push_str(&format!(
        "  \"deferred_imports\": [{}],\n",
        json_string_array(WASI_DEFERRED_IMPORTS)
    ));
    out.push_str(&format!(
        "  \"prohibited_imports\": [{}],\n",
        json_string_array(WASI_PROHIBITED_IMPORTS)
    ));
    out.push_str("  \"host_fd_policy\": {");
    out.push_str(&format!(
        "\"readable\": [{}], ",
        json_number_array(WASI_READABLE_FDS)
    ));
    out.push_str(&format!(
        "\"writable\": [{}], ",
        json_number_array(WASI_WRITABLE_FDS)
    ));
    out.push_str("\"reject_other_fds\": true},\n");
    out.push_str("  \"conformance\": {\"check\": \"import-section\", ");
    out.push_str("\"decoder\": \"host-supplied\", ");
    out.push_str("\"reject_policy\": \"fail-closed\", ");
    out.push_str("\"label_trusted\": false}\n");
    out.push_str("}\n");
    out
}
