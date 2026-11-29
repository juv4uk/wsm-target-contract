//! Guards for the minimal shared WASI profile proposal (`docs/wasi-minimal-profile.md`).
//!
//! The proposal is not ratified. These tests only require that the three
//! statements of the same policy — prose, Lisp projection, JSON projection —
//! agree with the constants in `wsm-os-target/src/wasi.rs`, and that the
//! conformance rule refuses what the prose says it refuses, under the tier the
//! caller names.

use wsm_os_target::wasi::WASI_ALLOWED_IMPORTS;
use wsm_os_target::wasi::WASI_COLLECTOR_ADDED_IMPORTS;
use wsm_os_target::wasi::WASI_COLLECTOR_ALLOWED_IMPORTS;
use wsm_os_target::wasi::WASI_COLLECTOR_DEFERRED_IMPORTS;
use wsm_os_target::wasi::WASI_COLLECTOR_PROHIBITED_IMPORTS;
use wsm_os_target::wasi::WASI_DEFAULT_TIER;
use wsm_os_target::wasi::WASI_DEFERRED_IMPORTS;
use wsm_os_target::wasi::WASI_IMPORT_MODULE;
use wsm_os_target::wasi::WASI_PROFILE_STATUS;
use wsm_os_target::wasi::WASI_PROHIBITED_IMPORTS;
use wsm_os_target::wasi::WASI_READABLE_FDS;
use wsm_os_target::wasi::WASI_REQUIRED_EXPORTS;
use wsm_os_target::wasi::WASI_TIERS;
use wsm_os_target::wasi::WASI_WRITABLE_FDS;
use wsm_os_target::wasi::WasiImportVerdict;
use wsm_os_target::wasi::WasiTier;
use wsm_os_target::wasi::admitting_tier;
use wsm_os_target::wasi::check_module_imports;
use wsm_os_target::wasi::check_module_imports_in;
use wsm_os_target::wasi::classify_import;
use wsm_os_target::wasi::classify_import_in;
use wsm_os_target::wasi::imports_conform;
use wsm_os_target::wasi::imports_conform_in;
use wsm_os_target::wasi::parse_tier;
use wsm_os_target::wasi::render_wasi_profile;
use wsm_os_target::wasi::render_wasi_profile_json;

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

/// The `NAME-imports` region the prose and the projection must agree on, for
/// one tier and one import class.
fn region(tier: WasiTier, kind: &str) -> String {
    format!("{}-{kind}-imports", tier.as_str())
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
    for &tier in WasiTier::ALL {
        assert_eq!(
            prose_region(&region(tier, "allowed")),
            sorted(tier.allowed_imports()),
            "prose drift in the {tier:?} allowed set"
        );
        assert_eq!(
            prose_region(&region(tier, "deferred")),
            sorted(tier.deferred_imports()),
            "prose drift in the {tier:?} deferred set"
        );
        assert_eq!(
            prose_region(&region(tier, "prohibited")),
            sorted(tier.prohibited_imports()),
            "prose drift in the {tier:?} prohibited set"
        );
    }
}

#[test]
fn every_allowed_and_deferred_import_of_every_tier_has_one_justification_row() {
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
    documented.dedup();

    let mut expected: Vec<String> = Vec::new();
    for &tier in WasiTier::ALL {
        for name in tier.allowed_imports().iter().chain(tier.deferred_imports()) {
            expected.push((*name).to_string());
        }
    }
    expected.sort();
    expected.dedup();

    assert_eq!(
        documented, expected,
        "each allowed/deferred import of each tier needs exactly one justification row"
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
fn import_sets_are_sorted_duplicate_free_and_disjoint_within_a_tier() {
    // Import sets are canonically sorted so the projections diff cleanly.
    // Exports are not: `memory` before `_start` is the order a host uses.
    for &tier in WasiTier::ALL {
        for set in [
            tier.allowed_imports(),
            tier.deferred_imports(),
            tier.prohibited_imports(),
        ] {
            let mut sorted_copy = set.to_vec();
            sorted_copy.sort_unstable();
            assert_eq!(sorted_copy, set.to_vec(), "import set must stay sorted");

            let before = sorted_copy.len();
            sorted_copy.dedup();
            assert_eq!(before, sorted_copy.len(), "import set repeats a name");
        }

        for (left_name, left) in [
            ("allowed", tier.allowed_imports()),
            ("deferred", tier.deferred_imports()),
        ] {
            for (right_name, right) in [
                ("deferred", tier.deferred_imports()),
                ("prohibited", tier.prohibited_imports()),
            ] {
                if left_name == right_name {
                    continue;
                }
                for name in left {
                    assert!(
                        !right.contains(name),
                        "{name} is both {left_name} and {right_name} in {tier:?}"
                    );
                }
            }
        }
    }

    assert_eq!(WASI_REQUIRED_EXPORTS, &["memory", "_start"]);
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
    for &tier in WasiTier::ALL {
        assert!(
            imports_conform_in(tier, &module),
            "a stdio-only module must conform in {tier:?}"
        );
    }
}

#[test]
fn an_empty_import_section_conforms() {
    assert!(imports_conform(&[]));
    assert!(imports_conform_in(WasiTier::Collector, &[]));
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
        assert_eq!(violation.tier, WasiTier::Witness);
        assert_eq!(violation.verdict, WasiImportVerdict::Deferred);
    }

    let invented = [(WASI_IMPORT_MODULE, "wsm_debug_dump")];
    let violation = check_module_imports(&invented).expect_err("unknown import must be refused");
    assert_eq!(violation.verdict, WasiImportVerdict::Unknown);
    for &tier in WasiTier::ALL {
        let violation = check_module_imports_in(tier, &invented)
            .expect_err("an unknown import must be refused in every tier");
        assert_eq!(violation.verdict, WasiImportVerdict::Unknown);
        assert_eq!(violation.tier, tier);
    }
}

#[test]
fn filesystem_network_thread_clock_and_random_imports_are_refused_by_witness() {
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
    for &tier in WasiTier::ALL {
        for namespace in ["env", "wsm", "wasi_unstable", ""] {
            let module = [(namespace, "fd_write")];
            let violation = check_module_imports_in(tier, &module)
                .expect_err("a foreign namespace must be refused");
            assert_eq!(violation.verdict, WasiImportVerdict::Prohibited);
            assert_eq!(violation.module, namespace);
            assert_eq!(violation.tier, tier);
            assert_eq!(
                admitting_tier(namespace, "fd_write"),
                None,
                "a foreign namespace is no tier's business"
            );
        }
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
    assert_eq!(
        classify_import_in(WasiTier::Collector, WASI_IMPORT_MODULE, "path_open"),
        WasiImportVerdict::Allowed
    );
}

#[test]
fn a_collector_module_with_path_open_passes_collector_and_fails_witness() {
    let module = [
        (WASI_IMPORT_MODULE, "fd_write"),
        (WASI_IMPORT_MODULE, "fd_read"),
        (WASI_IMPORT_MODULE, "path_open"),
        (WASI_IMPORT_MODULE, "fd_close"),
    ];
    assert_eq!(
        check_module_imports_in(WasiTier::Collector, &module),
        Ok(()),
        "a read-only path_open is what the collector tier is for"
    );
    assert!(imports_conform_in(WasiTier::Collector, &module));

    let violation = check_module_imports_in(WasiTier::Witness, &module)
        .expect_err("witness must refuse a collector-only import");
    assert_eq!(violation.name, "path_open");
    assert_eq!(violation.tier, WasiTier::Witness);
    assert_eq!(violation.verdict, WasiImportVerdict::Prohibited);

    // The refusal has to name the tier: "refused" without "under which tier"
    // is not an actionable diagnosis.
    let refusal = violation.to_string();
    assert!(
        refusal.contains("witness"),
        "refusal must name the tier: {refusal}"
    );
    assert!(
        refusal.contains("path_open"),
        "refusal must name the import: {refusal}"
    );

    // `classify_import` keeps its v0 meaning: the witness question.
    assert_eq!(
        classify_import(WASI_IMPORT_MODULE, "path_open"),
        WasiImportVerdict::Prohibited
    );
    assert_eq!(
        admitting_tier(WASI_IMPORT_MODULE, "path_open"),
        Some(WasiTier::Collector)
    );
}

#[test]
fn a_collector_module_declaring_every_added_import_passes_collector() {
    let mut module: Vec<(&str, &str)> = Vec::new();
    for name in WASI_COLLECTOR_ALLOWED_IMPORTS {
        module.push((WASI_IMPORT_MODULE, *name));
    }
    assert_eq!(
        check_module_imports_in(WasiTier::Collector, &module),
        Ok(())
    );
    assert!(
        check_module_imports_in(WasiTier::Witness, &module).is_err(),
        "the collector's five extra imports are not witness imports"
    );
}

#[test]
fn a_collector_module_with_a_write_import_fails_both_tiers() {
    for name in [
        "path_unlink_file",
        "path_create_directory",
        "path_remove_directory",
        "path_rename",
        "path_link",
        "path_symlink",
        "fd_pwrite",
        "fd_allocate",
        "fd_filestat_set_size",
        "fd_filestat_set_times",
        "path_filestat_set_times",
        "fd_seek",
        "fd_readdir",
    ] {
        // The write import on its own is refused by both tiers.
        let alone = [(WASI_IMPORT_MODULE, name)];
        for &tier in WasiTier::ALL {
            let violation = check_module_imports_in(tier, &alone)
                .expect_err("a collector must not be able to mutate or seek");
            assert_eq!(violation.name, name);
            assert_eq!(violation.verdict, WasiImportVerdict::Prohibited);
            assert_eq!(violation.tier, tier);
            assert!(violation.to_string().contains(tier.as_str()));
        }

        // A collector module that also opens a path is still refused: under
        // witness at `path_open` (the first offender), under collector at the
        // write itself.
        let with_open = [
            (WASI_IMPORT_MODULE, "path_open"),
            (WASI_IMPORT_MODULE, name),
        ];
        let witness_violation = check_module_imports_in(WasiTier::Witness, &with_open)
            .expect_err("witness must refuse the collector import first");
        assert_eq!(witness_violation.name, "path_open");
        let collector_violation = check_module_imports_in(WasiTier::Collector, &with_open)
            .expect_err("collector must refuse the write");
        assert_eq!(collector_violation.name, name);
        assert_eq!(collector_violation.tier, WasiTier::Collector);
        assert!(collector_violation.to_string().contains("collector"));
        assert_eq!(admitting_tier(WASI_IMPORT_MODULE, name), None);
    }
}

#[test]
fn the_tier_sets_are_nested_where_they_must_be() {
    // Allowed sets nest: every witness module is also a collector module.
    for name in WASI_ALLOWED_IMPORTS {
        assert!(
            WASI_COLLECTOR_ALLOWED_IMPORTS.contains(name),
            "{name} is a witness import and must stay admitted in collector"
        );
    }

    // The difference is exactly the five promoted names, and each of them was
    // prohibited in witness -- promotion is explicit, never silent.
    for name in WASI_COLLECTOR_ADDED_IMPORTS {
        assert!(
            WASI_COLLECTOR_ALLOWED_IMPORTS.contains(name),
            "{name} is in the added set but not the allowed set"
        );
        assert!(
            !WASI_ALLOWED_IMPORTS.contains(name),
            "{name} is not a witness import"
        );
        assert!(
            WASI_PROHIBITED_IMPORTS.contains(name),
            "{name} must have been prohibited in witness"
        );
    }
    for name in WASI_COLLECTOR_ALLOWED_IMPORTS {
        if !WASI_ALLOWED_IMPORTS.contains(name) {
            assert!(
                WASI_COLLECTOR_ADDED_IMPORTS.contains(name),
                "{name} is collector-allowed without being in the added set"
            );
        }
    }

    // Prohibited sets do not nest, and the exchange is exact in both
    // directions: five names promoted out, seven demoted from deferred.
    for name in WASI_PROHIBITED_IMPORTS {
        if !WASI_COLLECTOR_ADDED_IMPORTS.contains(name) {
            assert!(
                WASI_COLLECTOR_PROHIBITED_IMPORTS.contains(name),
                "{name} is prohibited in witness and must stay prohibited in collector"
            );
        }
    }
    for name in WASI_COLLECTOR_PROHIBITED_IMPORTS {
        if !WASI_DEFERRED_IMPORTS.contains(name) {
            assert!(
                WASI_PROHIBITED_IMPORTS.contains(name),
                "{name} is newly prohibited in collector without being deferred in witness"
            );
        }
    }
    for name in WASI_DEFERRED_IMPORTS {
        assert!(
            WASI_COLLECTOR_PROHIBITED_IMPORTS.contains(name),
            "{name} is deferred in witness and must be prohibited in collector"
        );
    }

    // Deferral is a witness-only holding position; collector states its input.
    assert!(WASI_COLLECTOR_DEFERRED_IMPORTS.is_empty());
}

#[test]
fn every_tier_classifies_the_same_universe_of_names() {
    let mut witness_universe: Vec<String> = Vec::new();
    for set in [
        WASI_ALLOWED_IMPORTS,
        WASI_DEFERRED_IMPORTS,
        WASI_PROHIBITED_IMPORTS,
    ] {
        for name in set {
            witness_universe.push((*name).to_string());
        }
    }
    witness_universe.sort();

    for &tier in WasiTier::ALL {
        let mut universe: Vec<String> = Vec::new();
        for set in [
            tier.allowed_imports(),
            tier.deferred_imports(),
            tier.prohibited_imports(),
        ] {
            for name in set {
                universe.push((*name).to_string());
            }
        }
        universe.sort();
        assert_eq!(universe.len(), 46, "{tier:?} must classify 46 names");
        assert_eq!(
            universe, witness_universe,
            "{tier:?} must classify the same names as witness"
        );
    }
}

#[test]
fn collector_prohibits_ambient_authority_and_non_determinism() {
    for name in [
        "args_get",
        "args_sizes_get",
        "environ_get",
        "environ_sizes_get",
        "clock_res_get",
        "clock_time_get",
        "random_get",
    ] {
        assert_eq!(
            classify_import_in(WasiTier::Witness, WASI_IMPORT_MODULE, name),
            WasiImportVerdict::Deferred,
            "{name} is deferred in witness"
        );
        assert_eq!(
            classify_import_in(WasiTier::Collector, WASI_IMPORT_MODULE, name),
            WasiImportVerdict::Prohibited,
            "{name} must be prohibited, not deferred, in collector"
        );
        let module = [(WASI_IMPORT_MODULE, name)];
        assert!(
            !imports_conform_in(WasiTier::Collector, &module),
            "collector must refuse {name}"
        );
    }
}

#[test]
fn the_tier_identifiers_round_trip_and_the_default_stays_witness() {
    assert_eq!(WASI_TIERS, &["witness", "collector"]);
    assert_eq!(WASI_DEFAULT_TIER, "witness");
    assert_eq!(WasiTier::ALL.len(), WASI_TIERS.len());
    for (index, &tier) in WasiTier::ALL.iter().enumerate() {
        assert_eq!(tier.as_str(), WASI_TIERS[index]);
        assert_eq!(parse_tier(tier.as_str()), Some(tier));
    }
    assert_eq!(parse_tier(WASI_DEFAULT_TIER), Some(WasiTier::Witness));
    assert_eq!(parse_tier("root"), None, "an unknown tier must not default");
    assert_eq!(parse_tier(""), None);
    assert_eq!(WasiTier::Witness.determinism(), "by-construction");
    assert_eq!(WasiTier::Collector.determinism(), "input-tree-hash");
}

#[test]
fn the_projections_carry_every_tier() {
    for line in [
        "(tiers . (witness collector))",
        "(default-tier . witness)",
        "(witness-allowed-imports . (fd_read fd_write proc_exit))",
        "(witness-determinism . by-construction)",
        "(collector-allowed-imports . (",
        "(collector-deferred-imports . ())",
        "(collector-determinism . input-tree-hash)",
        "(witness-record . ((collector-requires . preopened-tree-hash)",
        "(collector-comparable-when . tree-hash-matches)",
        "(refusal-names-tier . true)",
    ] {
        assert!(
            COMMITTED_LISP.contains(line),
            "the Lisp projection lost `{line}`"
        );
    }

    for line in [
        "\"tiers\": [\"witness\", \"collector\"]",
        "\"default_tier\": \"witness\"",
        "\"witness_allowed_imports\": [\"fd_read\", \"fd_write\", \"proc_exit\"]",
        "\"collector_allowed_imports\": [",
        "\"collector_deferred_imports\": []",
        "\"collector_determinism\": \"input-tree-hash\"",
        "\"collector_requires\": \"preopened-tree-hash\"",
        "\"collector_comparable_when\": \"tree-hash-matches\"",
        "\"refusal_names_tier\": true",
    ] {
        assert!(
            COMMITTED_JSON.contains(line),
            "the JSON projection lost `{line}`"
        );
    }

    // Each tier's own identifier must appear in both projections.
    for &tier in WasiTier::ALL {
        assert!(COMMITTED_LISP.contains(tier.as_str()));
        assert!(COMMITTED_JSON.contains(tier.as_str()));
    }
}
