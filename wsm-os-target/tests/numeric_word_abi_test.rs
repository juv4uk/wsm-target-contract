use wsm_os_target::{
    BoxedKind, NUMERIC_WORD_MAX_LIMBS, NUMERIC_WORD_SUPPORTED_WIDTHS, NumericWordDescriptor,
    RUNTIME_IMPORTS, is_supported_numeric_word_width, numeric_word_limb_count,
};

#[test]
fn d12_signed_boundary_words_round_trip_without_width_loss() {
    // SENS-owned D12 two's-complement bit patterns, transported verbatim.
    let cases = [
        (0, 0_u64),
        (1, 1_u64),
        (-1, 0x0fff_u64),
        (2047, 0x07ff_u64),
        (-2048, 0x0800_u64),
    ];

    for (_semantic_label, bits) in cases {
        let descriptor = NumericWordDescriptor::new(12, [bits, 0, 0]).unwrap();
        assert_eq!(descriptor.kind, BoxedKind::NumericWord);
        assert_eq!(descriptor.width_bits, 12);
        assert_eq!(descriptor.limb_count(), 1);
        assert_eq!(descriptor.limb(0), Some(bits));
        assert_eq!(descriptor.limb(1), None);
    }
}

#[test]
fn equal_payload_at_d12_and_d24_keeps_distinct_domain_width() {
    let d12 = NumericWordDescriptor::new(12, [1, 0, 0]).unwrap();
    let d24 = NumericWordDescriptor::new(24, [1, 0, 0]).unwrap();

    assert_eq!(d12.limbs, d24.limbs);
    assert_ne!(d12.width_bits, d24.width_bits);
    assert_ne!(d12, d24);
}

#[test]
fn d24_promoted_boundary_words_round_trip_as_opaque_bits() {
    // SENS owns why these exact words represent promoted results; this target
    // test verifies only the width-preserving transport boundary.
    let positive = NumericWordDescriptor::new(24, [0x000800, 0, 0]).unwrap();
    let negative = NumericWordDescriptor::new(24, [0x00ff_f7ff, 0, 0]).unwrap();
    assert_eq!(positive.width_bits, 24);
    assert_eq!(positive.limb(0), Some(0x000800));
    assert_eq!(negative.width_bits, 24);
    assert_eq!(negative.limb(0), Some(0x00ff_f7ff));
}

#[test]
fn numeric_word_profile_and_imports_are_machine_readable() {
    assert_eq!(NUMERIC_WORD_SUPPORTED_WIDTHS, [12, 24, 48, 96, 192]);
    assert_eq!(NUMERIC_WORD_MAX_LIMBS, 3);
    assert_eq!(numeric_word_limb_count(12), Some(1));
    assert_eq!(numeric_word_limb_count(96), Some(2));
    assert_eq!(numeric_word_limb_count(192), Some(3));
    assert!(is_supported_numeric_word_width(12));
    assert!(!is_supported_numeric_word_width(384));

    for symbol in [
        "wsm_numeric_word_new",
        "wsm_numeric_word_width",
        "wsm_numeric_word_limb_count",
        "wsm_numeric_word_limb",
    ] {
        assert!(RUNTIME_IMPORTS.contains(&symbol));
    }
}

#[test]
fn numeric_word_kind_does_not_reassign_retired_or_existing_kinds() {
    assert_eq!(BoxedKind::Rational as u8, 3);
    assert_eq!(BoxedKind::PredicateBit as u8, 5);
    assert_eq!(BoxedKind::NumericWord as u8, 6);
}
