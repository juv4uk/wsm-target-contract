//! Minimal shared WASI profile — **proposal, awaiting owner ratification**.
//!
//! Issue `juv4uk/wsm-target-contract#39` asks whether this repository should
//! fix the minimal WASI import profile that lets modules from `cml`, `sens`
//! and (potentially) `wsm-lazarus` be exchanged. This module is the
//! machine-readable half of that proposal; `docs/wasi-minimal-profile.md` is
//! the prose half, and a test requires the two to agree.
//!
//! The profile has two **capability tiers**. A tier is a named import policy,
//! not a label a module may assert about itself: the host picks the tier,
//! checks the import section against it, and records the tier next to the
//! verdict.
//!
//! * `witness` — stdio and a termination status. Determinism by construction.
//! * `collector` — `witness` plus read-only access to one tree the host
//!   preopened. Determinism is carried by that tree, not by the profile: a
//!   collector result is comparable only against a witness record whose tree
//!   hash matches.
//!
//! `WASI_ALLOWED_IMPORTS`, `WASI_DEFERRED_IMPORTS` and
//! `WASI_PROHIBITED_IMPORTS` keep their v0 meaning: they are the `witness`
//! tier. `classify_import` therefore still answers the `witness` question, so
//! every v0 caller keeps its exact meaning; `classify_import_in` is the
//! tier-parameterised form.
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

/// Tier identifiers, in ascending order of capability. A module is checked
/// against exactly one tier, and the tier is part of the verdict so a refusal
/// can name it.
pub const WASI_TIERS: &[&str] = &["witness", "collector"];
/// The tier `classify_import`, `check_module_imports` and `imports_conform`
/// check against. It is the weakest tier, so a module that passes it passes
/// every tier.
pub const WASI_DEFAULT_TIER: &str = "witness";

/// File descriptors the host may hand a module for reading.
pub const WASI_READABLE_FDS: &[u8] = &[0];
/// File descriptors the host may hand a module for writing.
pub const WASI_WRITABLE_FDS: &[u8] = &[1, 2];

/// Imports the `witness` tier admits. Stdio and a termination status, nothing
/// else.
pub const WASI_ALLOWED_IMPORTS: &[&str] = &["fd_read", "fd_write", "proc_exit"];

/// Imports the `witness` tier names but does not admit. A module declaring any
/// of these is rejected exactly like an unknown import: deferred is not a soft
/// allow.
pub const WASI_DEFERRED_IMPORTS: &[&str] = &[
    "args_get",
    "args_sizes_get",
    "clock_res_get",
    "clock_time_get",
    "environ_get",
    "environ_sizes_get",
    "random_get",
];

/// Imports the `witness` tier forbids outright. Enumerated rather than matched
/// by prefix so the set is exact and diffable; a host must still reject
/// anything absent from the tier's allowed set.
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

/// Imports the `collector` tier adds to `witness`: read-only access to one tree
/// the host preopened.
///
/// These are exactly the five names the six `wsm-desktop` readers declare
/// beyond stdio, so the set is not a guess about a hypothetical consumer.
pub const WASI_COLLECTOR_ADDED_IMPORTS: &[&str] = &[
    "fd_close",
    "fd_prestat_dir_name",
    "fd_prestat_get",
    "path_filestat_get",
    "path_open",
];

/// Imports the `collector` tier admits: the `witness` set plus
/// `WASI_COLLECTOR_ADDED_IMPORTS`. A strict superset, so every `witness`
/// module also conforms as a collector.
pub const WASI_COLLECTOR_ALLOWED_IMPORTS: &[&str] = &[
    "fd_close",
    "fd_prestat_dir_name",
    "fd_prestat_get",
    "fd_read",
    "fd_write",
    "path_filestat_get",
    "path_open",
    "proc_exit",
];

/// Imports the `collector` tier names but does not admit.
///
/// Empty on purpose. `witness` defers `args_*`, `environ_*`, `clock_*` and
/// `random_get` because a real need might appear once `sens#6354` states its
/// witness inputs; the `collector` premise already names the input — the
/// preopened tree — so ambient authority and non-determinism are not pending
/// questions there, they are contradictions of the tier. They are therefore
/// prohibited in `collector` rather than deferred.
pub const WASI_COLLECTOR_DEFERRED_IMPORTS: &[&str] = &[];

/// Imports the `collector` tier forbids: the `witness` prohibited set minus the
/// five promoted names, plus the seven names `witness` merely defers.
pub const WASI_COLLECTOR_PROHIBITED_IMPORTS: &[&str] = &[
    "args_get",
    "args_sizes_get",
    "clock_res_get",
    "clock_time_get",
    "environ_get",
    "environ_sizes_get",
    "fd_advise",
    "fd_allocate",
    "fd_datasync",
    "fd_fdstat_get",
    "fd_fdstat_set_flags",
    "fd_fdstat_set_rights",
    "fd_filestat_get",
    "fd_filestat_set_size",
    "fd_filestat_set_times",
    "fd_pread",
    "fd_pwrite",
    "fd_readdir",
    "fd_renumber",
    "fd_seek",
    "fd_sync",
    "fd_tell",
    "path_create_directory",
    "path_filestat_set_times",
    "path_link",
    "path_readlink",
    "path_remove_directory",
    "path_rename",
    "path_symlink",
    "path_unlink_file",
    "poll_oneoff",
    "proc_raise",
    "random_get",
    "sched_yield",
    "sock_accept",
    "sock_recv",
    "sock_send",
    "sock_shutdown",
];

/// A capability tier of the profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasiTier {
    /// Stdio and a termination status. Determinism by construction.
    Witness,
    /// `Witness` plus read-only access to one host-preopened tree.
    Collector,
}

impl WasiTier {
    /// Every tier, weakest first.
    pub const ALL: &'static [WasiTier] = &[WasiTier::Witness, WasiTier::Collector];

    /// The tier identifier used in the projections and in refusal messages.
    pub const fn as_str(self) -> &'static str {
        match self {
            WasiTier::Witness => "witness",
            WasiTier::Collector => "collector",
        }
    }

    /// Imports this tier admits.
    pub const fn allowed_imports(self) -> &'static [&'static str] {
        match self {
            WasiTier::Witness => WASI_ALLOWED_IMPORTS,
            WasiTier::Collector => WASI_COLLECTOR_ALLOWED_IMPORTS,
        }
    }

    /// Imports this tier names but does not admit.
    pub const fn deferred_imports(self) -> &'static [&'static str] {
        match self {
            WasiTier::Witness => WASI_DEFERRED_IMPORTS,
            WasiTier::Collector => WASI_COLLECTOR_DEFERRED_IMPORTS,
        }
    }

    /// Imports this tier forbids outright.
    pub const fn prohibited_imports(self) -> &'static [&'static str] {
        match self {
            WasiTier::Witness => WASI_PROHIBITED_IMPORTS,
            WasiTier::Collector => WASI_COLLECTOR_PROHIBITED_IMPORTS,
        }
    }

    /// What carries determinism in this tier.
    pub const fn determinism(self) -> &'static str {
        match self {
            WasiTier::Witness => "by-construction",
            WasiTier::Collector => "input-tree-hash",
        }
    }
}

/// Parse a tier identifier. Unknown names are `None`, never a default: a host
/// that cannot read the tier it was asked for must stop, not pick one.
pub fn parse_tier(name: &str) -> Option<WasiTier> {
    WasiTier::ALL
        .iter()
        .copied()
        .find(|tier| tier.as_str() == name)
}

/// Verdict for one declared import. `Deferred` and `Prohibited` are equally
/// fatal to conformance; the distinction is documentary, not permissive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasiImportVerdict {
    Allowed,
    Deferred,
    Prohibited,
    Unknown,
}

impl WasiImportVerdict {
    /// Stable spelling used in refusal messages and evidence records.
    pub const fn as_str(self) -> &'static str {
        match self {
            WasiImportVerdict::Allowed => "allowed",
            WasiImportVerdict::Deferred => "deferred",
            WasiImportVerdict::Prohibited => "prohibited",
            WasiImportVerdict::Unknown => "unknown",
        }
    }
}

/// The first import that makes a module non-conforming under one tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasiViolation<'a> {
    /// The tier the module was checked against. A refusal names it, because
    /// "refused" without "under which tier" is not actionable.
    pub tier: WasiTier,
    pub module: &'a str,
    pub name: &'a str,
    pub verdict: WasiImportVerdict,
}

impl<'a> WasiViolation<'a> {
    pub const fn new(
        tier: WasiTier,
        module: &'a str,
        name: &'a str,
        verdict: WasiImportVerdict,
    ) -> Self {
        Self {
            tier,
            module,
            name,
            verdict,
        }
    }
}

impl core::fmt::Display for WasiViolation<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} tier refuses {}.{} ({})",
            self.tier.as_str(),
            self.module,
            self.name,
            self.verdict.as_str(),
        )
    }
}

/// Classify one `(module, name)` pair from a decoded import section against one
/// tier.
///
/// A pair from any namespace other than `wasi_snapshot_preview1` is
/// `Prohibited` regardless of the field name: `env`, `wsm` and vendor
/// namespaces are not part of the profile, so a host must never resolve them.
///
/// A name that a stronger tier admits is still `Prohibited` here. That is the
/// whole point of a tier: `path_open` under `witness` is not "allowed for
/// collectors", it is refused, and the refusal says `witness`.
pub fn classify_import_in(tier: WasiTier, module: &str, name: &str) -> WasiImportVerdict {
    if module != WASI_IMPORT_MODULE {
        return WasiImportVerdict::Prohibited;
    }
    if tier.allowed_imports().contains(&name) {
        return WasiImportVerdict::Allowed;
    }
    if tier.deferred_imports().contains(&name) {
        return WasiImportVerdict::Deferred;
    }
    if tier.prohibited_imports().contains(&name) {
        return WasiImportVerdict::Prohibited;
    }
    WasiImportVerdict::Unknown
}

/// Classify one `(module, name)` pair against the `witness` tier.
///
/// Kept with its v0 signature and meaning: the default tier is `witness`, so
/// every existing caller asks the question it always asked.
pub fn classify_import(module: &str, name: &str) -> WasiImportVerdict {
    classify_import_in(WasiTier::Witness, module, name)
}

/// The weakest tier that would admit this import, when any tier would.
///
/// `None` means no tier admits the name, so the refusal is not a tier question
/// and the module has to be fixed rather than promoted. This is what turns a
/// refusal into a diagnosis: `path_open` under `witness` is `Some(Collector)`.
pub fn admitting_tier(module: &str, name: &str) -> Option<WasiTier> {
    if module != WASI_IMPORT_MODULE {
        return None;
    }
    WasiTier::ALL
        .iter()
        .copied()
        .find(|tier| tier.allowed_imports().contains(&name))
}

/// Reference conformance decision over a decoded import section, under one
/// tier.
///
/// `imports` is the full list of `(module, name)` pairs the module declares,
/// in declaration order. Fail-closed: the first non-`Allowed` entry is
/// returned, so the rejection is deterministic and quotable as evidence.
pub fn check_module_imports_in<'a>(
    tier: WasiTier,
    imports: &[(&'a str, &'a str)],
) -> Result<(), WasiViolation<'a>> {
    for &(module, name) in imports {
        let verdict = classify_import_in(tier, module, name);
        if verdict != WasiImportVerdict::Allowed {
            return Err(WasiViolation::new(tier, module, name, verdict));
        }
    }
    Ok(())
}

/// Reference conformance decision under the `witness` tier.
pub fn check_module_imports<'a>(imports: &[(&'a str, &'a str)]) -> Result<(), WasiViolation<'a>> {
    check_module_imports_in(WasiTier::Witness, imports)
}

/// `true` when every import in the list is admitted by the given tier.
pub fn imports_conform_in(tier: WasiTier, imports: &[(&str, &str)]) -> bool {
    check_module_imports_in(tier, imports).is_ok()
}

/// `true` when every import in the list is admitted by `witness`.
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

/// Escape a name for a JSON double-quoted literal (RFC 8259, section 7).
///
/// The profile lists are written by hand into a JSON document, so a quote, a
/// backslash or a control character in an import name would otherwise end the
/// literal early and leave the whole document unparseable.
/// Render one string literal using the current SENS Lisp reader's escape syntax.
///
/// The reader admits quote, backslash, newline, carriage return and tab
/// escapes. It has no \uXXXX escape; reject any other control scalar rather
/// than writing a literal that the consumer cannot reliably read.
fn lisp_string_literal(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other.is_control() => panic!(
                "unsupported control character in Lisp string projection: U+{:04X}",
                other as u32
            ),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn json_escape(item: &str) -> String {
    let mut out = String::with_capacity(item.len());
    for character in item.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            other if (other as u32) >= 0x20 => out.push(other),
            other => out.push_str(&format!("\\u{:04x}", other as u32)),
        }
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
        out.push_str(&json_escape(item));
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
///
/// The three import sets of each tier are flat, one-line, sorted lists so the
/// gate can diff them against the prose without a Lisp reader.
pub fn render_wasi_profile() -> String {
    let mut out = String::new();
    out.push_str(
        "; generated projection of crates/wsm-os-target; do not edit numeric values by hand\n",
    );
    out.push_str("((kind . wsm-wasi-minimal-profile)\n");
    out.push_str(&format!(
        "(schema . {})\n",
        lisp_string_literal(WASI_PROFILE_SCHEMA)
    ));
    out.push_str(&format!("(profile . {WASI_PROFILE_VERSION})\n"));
    out.push_str(&format!("(status . {WASI_PROFILE_STATUS})\n"));
    out.push_str("(ratified . false)\n");
    out.push_str(&format!(
        "(issue . {})\n",
        lisp_string_literal(WASI_PROFILE_ISSUE)
    ));
    out.push_str(&format!(
        "(module-shape . ((layer . {WASI_MODULE_LAYER}) (preview . {WASI_PREVIEW}) (import-module . {WASI_IMPORT_MODULE}) (required-exports . ({})) (start-section . forbidden) (import-kinds . ({})) (component-model . deferred)))\n",
        join(WASI_REQUIRED_EXPORTS, " "),
        join(WASI_IMPORT_KINDS, " ")
    ));
    out.push_str(&format!("(tiers . ({}))\n", join(WASI_TIERS, " ")));
    out.push_str(&format!("(default-tier . {WASI_DEFAULT_TIER})\n"));

    for &tier in WasiTier::ALL {
        out.push_str(&format!(
            "({}-allowed-imports . ({}))\n",
            tier.as_str(),
            join(tier.allowed_imports(), " ")
        ));
        out.push_str(&format!(
            "({}-deferred-imports . ({}))\n",
            tier.as_str(),
            join(tier.deferred_imports(), " ")
        ));
        out.push_str(&format!(
            "({}-prohibited-imports . ({}))\n",
            tier.as_str(),
            join(tier.prohibited_imports(), " ")
        ));
        out.push_str(&format!(
            "({}-determinism . {})\n",
            tier.as_str(),
            tier.determinism()
        ));
    }

    out.push_str(&format!(
        "(host-fd-policy . ((readable . ({})) (writable . ({})) (reject-other-fds . true)))\n",
        join_u8(WASI_READABLE_FDS, " "),
        join_u8(WASI_WRITABLE_FDS, " ")
    ));
    out.push_str(
        "(collector-host-fd-policy . ((readable . (0)) (writable . (1 2)) (preopen-fds . host-assigned) (preopen-discovery . fd_prestat_get) (symlink-follow . forbidden) (path-escape . forbidden) (reject-other-fds . true)))\n",
    );
    out.push_str(
        "(witness-record . ((collector-requires . preopened-tree-hash) (collector-comparable-when . tree-hash-matches) (tier . recorded-with-verdict)))\n",
    );
    out.push_str("(conformance . ((check . import-section) ");
    out.push_str("(tier . host-selected) (tier-parameterised . true) ");
    out.push_str("(refusal-names-tier . true) ");
    out.push_str("(decoder . host-supplied) (reject-policy . fail-closed) ");
    out.push_str("(label-trusted . false) (unknown-import . reject) ");
    out.push_str("(deferred-import . reject) (foreign-module . reject) ");
    out.push_str("(non-function-import . reject)))\n");
    out.push_str(")\n");
    out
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
        "  \"tiers\": [{}],\n",
        json_string_array(WASI_TIERS)
    ));
    out.push_str(&format!("  \"default_tier\": \"{WASI_DEFAULT_TIER}\",\n"));

    for &tier in WasiTier::ALL {
        out.push_str(&format!(
            "  \"{}_allowed_imports\": [{}],\n",
            tier.as_str(),
            json_string_array(tier.allowed_imports())
        ));
        out.push_str(&format!(
            "  \"{}_deferred_imports\": [{}],\n",
            tier.as_str(),
            json_string_array(tier.deferred_imports())
        ));
        out.push_str(&format!(
            "  \"{}_prohibited_imports\": [{}],\n",
            tier.as_str(),
            json_string_array(tier.prohibited_imports())
        ));
        out.push_str(&format!(
            "  \"{}_determinism\": \"{}\",\n",
            tier.as_str(),
            tier.determinism()
        ));
    }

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
    out.push_str("  \"collector_host_fd_policy\": {");
    out.push_str("\"readable\": [0], \"writable\": [1, 2], ");
    out.push_str("\"preopen_fds\": \"host-assigned\", ");
    out.push_str("\"preopen_discovery\": \"fd_prestat_get\", ");
    out.push_str("\"symlink_follow\": \"forbidden\", ");
    out.push_str("\"path_escape\": \"forbidden\", ");
    out.push_str("\"reject_other_fds\": true},\n");
    out.push_str("  \"witness_record\": {");
    out.push_str("\"collector_requires\": \"preopened-tree-hash\", ");
    out.push_str("\"collector_comparable_when\": \"tree-hash-matches\", ");
    out.push_str("\"tier\": \"recorded-with-verdict\"},\n");
    out.push_str("  \"conformance\": {\"check\": \"import-section\", ");
    out.push_str("\"tier\": \"host-selected\", ");
    out.push_str("\"tier_parameterised\": true, ");
    out.push_str("\"refusal_names_tier\": true, ");
    out.push_str("\"decoder\": \"host-supplied\", ");
    out.push_str("\"reject_policy\": \"fail-closed\", ");
    out.push_str("\"label_trusted\": false, ");
    out.push_str("\"unknown_import\": \"reject\", ");
    out.push_str("\"deferred_import\": \"reject\", ");
    out.push_str("\"foreign_module\": \"reject\", ");
    out.push_str("\"non_function_import\": \"reject\"}\n");
    out.push_str("}\n");
    out
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lisp_string_literal_escapes_the_current_reader_syntax() {
        let rendered = lisp_string_literal(
            "quote \" slash \\ newline\n return\r tab\t українська"
        );
        assert_eq!(
            rendered,
            r#""quote \" slash \\ newline\n return\r tab\t українська""#
        );
    }

    #[test]
    #[should_panic(expected = "unsupported control character in Lisp string projection")]
    fn lisp_string_literal_rejects_unrepresentable_control_characters() {
        let _ = lisp_string_literal("prefix\u{0001}suffix");
    }

    /// A quote, a backslash and a newline in an import name must stay inside
    /// one JSON string instead of ending it early.
    #[test]
    fn json_string_array_escapes_quote_backslash_and_newline() {
        let rendered = json_string_array(&["fd\"read", "path\\name", "line\nbreak"]);
        assert_eq!(rendered, r#""fd\"read", "path\\name", "line\nbreak""#);
    }

    /// Every control character below 0x20 is escaped, named or numeric.
    #[test]
    fn json_string_array_escapes_control_characters() {
        let rendered = json_string_array(&["\u{0001}\t\r\u{001f}"]);
        assert_eq!(rendered, r#""\u0001\t\r\u001f""#);
    }

    /// Ordinary import names keep their exact spelling.
    #[test]
    fn json_string_array_leaves_plain_names_untouched() {
        let rendered = json_string_array(&["fd_read", "path_open"]);
        assert_eq!(rendered, r#""fd_read", "path_open""#);
    }
}
