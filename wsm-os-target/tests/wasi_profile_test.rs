//! Guards for the minimal shared WASI profile proposal (`docs/wasi-minimal-profile.md`).
//!
//! The proposal is not ratified. These tests only require that the three
//! statements of the same policy — prose, Lisp projection, JSON projection —
//! agree with the constants in `wsm-os-target/src/wasi.rs`, and that the
//! conformance rule refuses what the prose says it refuses.

use wsm_os_target::wasi::{
    WASI_ALLOWED_IMPORTS, WASI_DEFERRED_IMPORTS, WASI_IMPORT_MODULE, WASI_PROFILE_STATUS,
    WASI_PROHIBITED_IMPORTS, WASI_READABLE_FDS, WASI_REQUIRED_EXPORTS, WASI_WRITABLE_FDS,
    WasiImportVerdict, check_module_imports, classify_import, imports_conform, render_wasi_profile,
    render_wasi_profile_json,
};

const COMMITTED_LISP: &str = include_str!("../../wasi-profile.lisp");
const COMMITTED_JSON: &str = include_str!("../../wasi-profile.json");
const PROPOSAL: &str = include_str!("../../docs/wasi-minimal-profile.md");

fn sorted(items: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = items.iter().map(|item| (*item).to_string()).collect();
    out.sort();
    out
}

/// The names listed inside one `<!-- wasi-profile:NAME -->` region of the prose.
fn prose_region(marker: &str) -> Vec<String> {
    let open = format!("<!-- wasi-profile:{marker} -->");
    let close = format!("<!-- /wasi-profile:{marker} -->");
    let mut out: Vec<String> = Vec::new();
    let mut inside = false;
    let mut opened = false;
    for line in PROPOSAL.lines() {
        let line = line.trim();
        if line == open {
            inside = true;
            opened = true;
            continue;
        }
        if line == close {
            inside = false;
            continue;
        }
        if inside && !line.is_empty() {
            out.push(line.to_string());
        }
    }
    assert!(opened, "proposal lost the `{marker}` region");
    out.sort();
    out
}

#[test]
fn committed_lisp_projection_is_current() {
    assert_eq!(
        render_wasi_profile(),
        COMMITTED_LISP,
        "wasi-profile.lisp is stale; regenerate it from the constants"
    );
}

#[test]
fn committed_json_projection_is_current() {
    assert_eq!(
        render_wasi_profile_json(),
        COMMITTED_JSON,
        "wasi-profile.json is stale; regenerate it from the constants"
    );
}

#[test]
fn proposal_prose_cannot_drift_from_the_machine_readable_profile() {
    assert_eq!(
        prose_region("allowed-imports"),
        sorted(WASI_ALLOWED_IMPORTS)
    );
    assert_eq!(
        prose_region("deferred-imports"),
        sorted(WASI_DEFERRED_IMPORTS)
    );
    assert_eq!(
        prose_region("prohibited-imports"),
        sorted(WASI_PROHIBITED_IMPORTS)
    );
}

#[test]
fn every_allowed_and_deferred_import_has_exactly_one_justification_row() {
    let mut documented: Vec<String> = Vec::new();
    for line in PROPOSAL.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("| `") {
            if let Some(end) = rest.find('`') {
                documented.push(rest[..end].to_string());
            }
        }
    }
    documented.sort();

    let mut expected: Vec<String> = Vec::new();
    for name in WASI_ALLOWED_IMPORTS
        .iter()
        .chain(WASI_DEFERRED_IMPORTS.iter())
    {
        expected.push((*name).to_string());
    }
    expected.sort();

    assert_eq!(
        documented, expected,
        "each allowed/deferred import needs exactly one justification row"
    );
}

#[test]
fn the_profile_still_declares_itself_an_unratified_proposal() {
    assert_eq!(WASI_PROFILE_STATUS, "proposal-awaiting-owner-ratification");
    assert!(PROPOSAL.contains(WASI_PROFILE_STATUS));
    assert!(PROPOSAL.contains("#39"));
    assert!(COMMITTED_LISP.contains("(ratified . false)"));
    assert!(COMMITTED_JSON.contains("\"ratified\": false"));
    assert!(COMMITTED_JSON.contains("\"status\": \"proposal-awaiting-owner-ratification\""));
}

#[test]
fn import_sets_are_sorted_duplicate_free_and_disjoint() {
    // Import sets are canonically sorted so the projections diff cleanly.
    // Exports are not: `memory` before `_start` is the order a host uses.
    for set in [
        WASI_ALLOWED_IMPORTS,
        WASI_DEFERRED_IMPORTS,
        WASI_PROHIBITED_IMPORTS,
    ] {
        let mut sorted_copy = set.to_vec();
        sorted_copy.sort_unstable();
        assert_eq!(sorted_copy, set.to_vec(), "import set must stay sorted");

        let before = sorted_copy.len();
        sorted_copy.dedup();
        assert_eq!(before, sorted_copy.len(), "import set repeats a name");
    }

    assert_eq!(WASI_REQUIRED_EXPORTS, &["memory", "_start"]);

    for name in WASI_ALLOWED_IMPORTS {
        assert!(
            !WASI_DEFERRED_IMPORTS.contains(name),
            "{name} is both allowed and deferred"
        );
        assert!(
            !WASI_PROHIBITED_IMPORTS.contains(name),
            "{name} is both allowed and prohibited"
        );
    }
    for name in WASI_DEFERRED_IMPORTS {
        assert!(
            !WASI_PROHIBITED_IMPORTS.contains(name),
            "{name} is both deferred and prohibited"
        );
    }
    assert_eq!(WASI_IMPORT_MODULE, "wasi_snapshot_preview1");
}

#[test]
fn stdio_only_module_conforms() {
    let module = [
        (WASI_IMPORT_MODULE, "fd_write"),
        (WASI_IMPORT_MODULE, "fd_read"),
        (WASI_IMPORT_MODULE, "proc_exit"),
    ];
    assert_eq!(check_module_imports(&module), Ok(()));
    assert!(imports_conform(&module));
}

#[test]
fn an_empty_import_section_conforms() {
    assert!(imports_conform(&[]));
}

#[test]
fn host_descriptor_policy_is_readable_stdin_and_writable_stdio_only() {
    assert_eq!(WASI_READABLE_FDS, &[0]);
    assert_eq!(WASI_WRITABLE_FDS, &[1, 2]);
    for fd in WASI_READABLE_FDS {
        assert!(
            !WASI_WRITABLE_FDS.contains(fd),
            "fd {fd} must not be both readable and writable"
        );
    }
}

#[test]
fn deferred_imports_are_refused_exactly_like_unknown_ones() {
    for name in WASI_DEFERRED_IMPORTS {
        let module = [(WASI_IMPORT_MODULE, *name)];
        let violation =
            check_module_imports(&module).expect_err("a deferred import must be refused in v0");
        assert_eq!(violation.name, *name);
        assert_eq!(violation.verdict, WasiImportVerdict::Deferred);
    }

    let invented = [(WASI_IMPORT_MODULE, "wsm_debug_dump")];
    let violation = check_module_imports(&invented).expect_err("unknown import must be refused");
    assert_eq!(violation.verdict, WasiImportVerdict::Unknown);
}

#[test]
fn filesystem_network_thread_clock_and_random_imports_are_refused() {
    for name in [
        "path_open",
        "fd_seek",
        "sock_send",
        "proc_raise",
        "poll_oneoff",
        "sched_yield",
        "clock_time_get",
        "random_get",
    ] {
        let module = [(WASI_IMPORT_MODULE, name)];
        assert!(!imports_conform(&module), "v0 must refuse {name}");
    }
}

#[test]
fn a_foreign_import_namespace_is_refused_whatever_the_field_name() {
    for namespace in ["env", "wsm", "wasi_unstable", ""] {
        let module = [(namespace, "fd_write")];
        let violation =
            check_module_imports(&module).expect_err("a foreign namespace must be refused");
        assert_eq!(violation.verdict, WasiImportVerdict::Prohibited);
        assert_eq!(violation.module, namespace);
    }
}

#[test]
fn the_first_offending_import_is_the_one_reported() {
    let module = [
        (WASI_IMPORT_MODULE, "fd_write"),
        (WASI_IMPORT_MODULE, "path_open"),
        (WASI_IMPORT_MODULE, "sock_send"),
    ];
    let violation = check_module_imports(&module).expect_err("this module must be refused");
    assert_eq!(violation.name, "path_open");
    assert_eq!(
        classify_import(WASI_IMPORT_MODULE, "fd_write"),
        WasiImportVerdict::Allowed
    );
}
