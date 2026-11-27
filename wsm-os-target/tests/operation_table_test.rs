use wsm_os_target::RUNTIME_IMPORTS;

const TABLE: &str = include_str!("../../operation-table.lisp");

#[test]
fn historical_flat_operation_table_is_archive_only() {
    assert!(TABLE.contains("(status . archive-only)"));
    assert!(TABLE.contains("(active . false)"));
    assert!(TABLE.contains("(active-runtime-imports . ())"));

    for retired in ["wsm_atom", "wsm_eq"] {
        assert!(
            !RUNTIME_IMPORTS.contains(&retired),
            "legacy import remains active: {retired}"
        );
    }
}

#[test]
fn contract12_predicate_imports_are_active_without_flat_identity_aliases() {
    for import in ["wsm_atom_predicate_bit", "wsm_eq_predicate_bit"] {
        assert!(
            RUNTIME_IMPORTS.contains(&import),
            "missing Contract 12 D1 import: {import}"
        );
    }

    for retired in ["wsm_sid8_new", "wsm_sid8_bits", "wsm_atom", "wsm_eq"] {
        assert!(
            !RUNTIME_IMPORTS.contains(&retired),
            "retired import remains active: {retired}"
        );
    }

    assert!(TABLE.contains("juv4uk/sens:contracts/language-contract-12.lisp"));
    assert!(TABLE.contains("no historical row grants current callability"));
}

#[test]
fn target_mechanism_imports_without_ratified_semantic_identity_stay_unmapped() {
    for mechanism in [
        "wsm_closure_new",
        "wsm_pci_config_capability",
        "wsm_mmio_read32",
        "wsm_rational_new",
        "wsm_fail",
    ] {
        assert!(
            !TABLE.contains(&format!("(historical-target-operation . {mechanism})")),
            "target-only mechanism must not gain an invented semantic identity: {mechanism}"
        );
    }
}
