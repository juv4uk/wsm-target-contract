#![no_std]

//! Machine-readable target ABI shared by CML emission and the wsm-os runtime.
//!
//! This crate defines an independent freestanding representation. It is not
//! Rust's `my_lisp::Value` layout and it does not inherit host pointers from
//! `my_lisp::layout::NanBox`.
//!
//! Contract 12.0 boundary: SENS owns language identity. This crate owns only
//! representation and import names; retired flat-eight routes are absent from
//! the active ABI rather than renamed or reused.

extern crate alloc;

use alloc::format;
use alloc::string::String;

pub mod wasi;

pub const CONTRACT_SCHEMA: &str = "wsm-os-target-v1";
pub const CONTRACT_VERSION: u16 = 12;
pub const ARCHITECTURE: &str = "x86_64";
pub const ENDIANNESS: &str = "little";
pub const WORD_BITS: u8 = 64;
pub const POINTER_BITS: u8 = 64;
pub const TAG_BITS: u8 = 3;
pub const TAG_MASK: Word = (1 << TAG_BITS) - 1;
pub const PAYLOAD_BITS: u8 = WORD_BITS - TAG_BITS;

/// Byte-exact WSM projection of this crate's ABI constants.
///
/// Consumers that need to record the contract in evidence should use this
/// value rather than carrying a second editable `target-contract.wsm` copy.
pub const CONTRACT_PROJECTION: &str = include_str!("../../target-contract.lisp");

pub type Word = u64;

/// Bounded closure descriptor owned by the active runtime closure arena.
/// `definition_id` is image-local; `environment_ref` is an owned WSM value.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClosureDescriptor {
    pub definition_id: u32,
    pub environment_ref: Word,
}

impl ClosureDescriptor {
    #[inline(always)]
    pub const fn new(definition_id: u32, environment_ref: Word) -> Self {
        Self {
            definition_id,
            environment_ref,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Cons = 0,
    Nil = 1,
    True = 2,
    Fixnum = 3,
    Symbol = 4,
    Closure = 5,
    Capability = 6,
    /// Opaque handle into a runtime-owned, session-local boxed-value table.
    /// The tagged word carries only a non-zero handle id; the concrete kind
    /// (String, game handle, compatibility Rational, PredicateBit, or
    /// exact-width NumericWord) is a discriminant stored *inside* the boxed
    /// object the handle refers to, not in these bits. Boxed is transport and
    /// ownership only; SENS remains the sole semantic authority.
    ///
    /// A game-engine handle is deliberately NOT `Tag::Capability`: that tag's
    /// `CapabilityDescriptor.instance` field is a hard `u8` (max 255), which
    /// a session can trivially exceed with live RTTI references, and its
    /// nonce carries an unforgeability guarantee the host engine does not
    /// actually provide for a value obtained via a plain host function call.
    /// `Boxed` makes no such promise, which is the honest fit here.
    ///
    /// This is the last tag value the current 3-bit tag space has free.
    Boxed = 7,
}

pub const NIL: Word = Tag::Nil as Word;
pub const TRUE: Word = Tag::True as Word;
pub const FIXNUM_MIN: i64 = -(1_i64 << (PAYLOAD_BITS - 1));
pub const FIXNUM_MAX: i64 = (1_i64 << (PAYLOAD_BITS - 1)) - 1;
pub const SYMBOL_ID_MAX: Word = (1_u64 << PAYLOAD_BITS) - 1;
pub const CAPABILITY_ID_MAX: Word = (1_u64 << PAYLOAD_BITS) - 1;
pub const BOXED_HANDLE_MAX: Word = (1_u64 << PAYLOAD_BITS) - 1;
pub const PREDICATE_BIT_BITS: u8 = 1;

/// First bounded target profile for exact-width SENS numeric-word transport.
/// Width/value meaning stays with SENS; this crate only preserves width and bits.
pub const NUMERIC_WORD_SUPPORTED_WIDTHS: [u16; 5] = [12, 24, 48, 96, 192];
pub const NUMERIC_WORD_MAX_WIDTH_BITS: u16 = 192;
pub const NUMERIC_WORD_LIMB_BITS: u8 = 64;
pub const NUMERIC_WORD_MAX_LIMBS: usize = 3;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxedKind {
    String = 1,
    GameHandle = 2,
    Rational = 3,
    /// Representation-only carrier for an exact one-bit predicate result.
    ///
    /// The runtime owns two canonical singleton boxed objects per runtime
    /// context (bit 0 and bit 1). The target contract does not assign their
    /// language meaning; SENS owns that semantic law. Keeping the carrier
    /// boxed avoids aliasing either bit with NIL, Fixnum 0/1, Symbol(t), or
    /// the retired Tag::True representation. Discriminant 4 stays retired and
    /// is never reassigned: an archived flat-eight route is not an ABI route.
    PredicateBit = 5,
    /// Opaque exact-width numeric bit word. Width and limbs are preserved
    /// independently; signed interpretation and all arithmetic belong to SENS.
    NumericWord = 6,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxedPredicateBit {
    pub kind: BoxedKind,
    pub bit: u8,
}

impl BoxedPredicateBit {
    #[inline(always)]
    pub const fn new(bit: u8) -> Option<Self> {
        if bit <= 1 {
            Some(Self {
                kind: BoxedKind::PredicateBit,
                bit,
            })
        } else {
            None
        }
    }

    #[inline(always)]
    pub const fn exact_bit(self) -> u8 {
        self.bit
    }
}

/// Runtime-owned, immutable descriptor for one exact-width numeric word.
///
/// This is a target storage shape, not a mathematical interpretation. The
/// exact domain law (including signed interpretation) is owned by SENS. Limbs
/// are stored least-significant first; unused bits above width_bits and unused
/// limbs must be zero. The first target profile is bounded to D12/D24/D48/D96/D192.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumericWordDescriptor {
    pub kind: BoxedKind,
    reserved0: u8,
    pub width_bits: u16,
    reserved: u32,
    pub limbs: [u64; NUMERIC_WORD_MAX_LIMBS],
}

impl NumericWordDescriptor {
    /// Validate and construct a canonical target descriptor without assigning
    /// language meaning to the supplied width or payload.
    pub const fn new(width_bits: u16, limbs: [u64; NUMERIC_WORD_MAX_LIMBS]) -> Option<Self> {
        if !is_supported_numeric_word_width(width_bits) {
            return None;
        }
        let count = (width_bits as usize + NUMERIC_WORD_LIMB_BITS as usize - 1)
            / NUMERIC_WORD_LIMB_BITS as usize;
        let used_top_bits = (width_bits as usize) % NUMERIC_WORD_LIMB_BITS as usize;
        if used_top_bits != 0 && (limbs[count - 1] >> used_top_bits) != 0 {
            return None;
        }
        let mut index = count;
        while index < NUMERIC_WORD_MAX_LIMBS {
            if limbs[index] != 0 {
                return None;
            }
            index += 1;
        }
        Some(Self {
            kind: BoxedKind::NumericWord,
            reserved0: 0,
            width_bits,
            reserved: 0,
            limbs,
        })
    }

    pub const fn limb_count(self) -> usize {
        (self.width_bits as usize + NUMERIC_WORD_LIMB_BITS as usize - 1)
            / NUMERIC_WORD_LIMB_BITS as usize
    }

    pub const fn limb(self, index: usize) -> Option<u64> {
        if index < self.limb_count() {
            Some(self.limbs[index])
        } else {
            None
        }
    }
}

pub const fn is_supported_numeric_word_width(width_bits: u16) -> bool {
    width_bits == 12
        || width_bits == 24
        || width_bits == 48
        || width_bits == 96
        || width_bits == 192
}

pub const fn numeric_word_limb_count(width_bits: u16) -> Option<usize> {
    if is_supported_numeric_word_width(width_bits) {
        Some(
            (width_bits as usize + NUMERIC_WORD_LIMB_BITS as usize - 1)
                / NUMERIC_WORD_LIMB_BITS as usize,
        )
    } else {
        None
    }
}

/// Canonical `t` represented as Symbol(SYMBOL_ID_MAX) sentinel.
pub const CANONICAL_T: Word = (SYMBOL_ID_MAX << TAG_BITS) | Tag::Symbol as Word;

pub const CONS_ALIGNMENT: usize = 16;
pub const CONS_BYTES: usize = 16;
pub const CONS_CAR_OFFSET: usize = 0;
pub const CONS_CDR_OFFSET: usize = 8;
pub const CLOSURE_ALIGNMENT: usize = 16;
pub const CLOSURE_BYTES: usize = 16;
pub const CLOSURE_DEFINITION_ID_OFFSET: usize = 0;
pub const CLOSURE_ENVIRONMENT_REF_OFFSET: usize = 8;

pub const CALLING_CONVENTION: &str = "sysv-amd64-integer";
pub const ENTRY_SYMBOL: &str = "wsm_entry";
pub const ENTRY_CONTEXT_REGISTER: &str = "rdi";
pub const RESULT_REGISTER: &str = "rax";
pub const STACK_ALIGNMENT_BEFORE_CALL: usize = 16;
pub const RED_ZONE_ALLOWED: bool = false;

pub const RUNTIME_IMPORTS: &[&str] = &[
    "wsm_cons",
    "wsm_car",
    "wsm_cdr",
    "wsm_closure_new",
    "wsm_closure_definition",
    "wsm_closure_environment",
    "wsm_pci_config_capability",
    "wsm_pci_config_read16",
    "wsm_mmio_capability",
    "wsm_mmio_read32",
    "wsm_mmio_write32",
    "wsm_rational_new",
    "wsm_rational_numerator",
    "wsm_rational_denominator",
    "wsm_numeric_word_new",
    "wsm_numeric_word_width",
    "wsm_numeric_word_limb_count",
    "wsm_numeric_word_limb",
    "wsm_predicate_bit_0",
    "wsm_predicate_bit_1",
    "wsm_predicate_bit_bits",
    "wsm_atom_predicate_bit",
    "wsm_eq_predicate_bit",
    "wsm_fail",
];

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    OutOfMemory = 1,
    Type = 2,
    InvalidSymbol = 3,
    AbiViolation = 4,
    NumericOverflow = 5,
}

/// Encode a signed 61-bit fixnum. Values outside the target ABI fail closed.
pub const fn encode_fixnum(value: i64) -> Option<Word> {
    if value < FIXNUM_MIN || value > FIXNUM_MAX {
        None
    } else {
        Some(((value as Word) << TAG_BITS) | Tag::Fixnum as Word)
    }
}

pub const fn decode_fixnum(word: Word) -> Option<i64> {
    if tag(word) == Tag::Fixnum as Word {
        Some((word as i64) >> TAG_BITS)
    } else {
        None
    }
}

/// Encode a non-zero image-local interned symbol id.
pub const fn encode_symbol(id: Word) -> Option<Word> {
    if id == 0 || id > SYMBOL_ID_MAX {
        None
    } else {
        Some((id << TAG_BITS) | Tag::Symbol as Word)
    }
}

pub const fn decode_symbol(word: Word) -> Option<Word> {
    if tag(word) == Tag::Symbol as Word {
        let id = word >> TAG_BITS;
        if id != 0 {
            return Some(id);
        }
    }
    None
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityKind {
    PciConfig = 1,
    Mmio = 2,
    Dma = 3,
    Interrupt = 4,
}

pub const CAPABILITY_KIND_BITS: u8 = 8;
pub const CAPABILITY_INSTANCE_BITS: u8 = 8;
pub const CAPABILITY_NONCE_BITS: u8 =
    PAYLOAD_BITS - CAPABILITY_KIND_BITS - CAPABILITY_INSTANCE_BITS; // 61 - 16 = 45 bits

pub const CAPABILITY_KIND_MASK: Word = (1 << CAPABILITY_KIND_BITS) - 1;
pub const CAPABILITY_INSTANCE_MASK: Word = (1 << CAPABILITY_INSTANCE_BITS) - 1;
pub const CAPABILITY_NONCE_MAX: Word = (1 << CAPABILITY_NONCE_BITS) - 1;

/// Bounded, unforgeable capability descriptor carrying kind, instance, and provenance nonce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityDescriptor {
    pub kind: CapabilityKind,
    pub instance: u8,
    pub nonce: Word,
}

impl CapabilityDescriptor {
    pub const fn new(kind: CapabilityKind, instance: u8, nonce: Word) -> Option<Self> {
        if nonce == 0 || nonce > CAPABILITY_NONCE_MAX {
            None
        } else {
            Some(Self {
                kind,
                instance,
                nonce,
            })
        }
    }

    pub const fn to_id(self) -> Word {
        let kind_bits = (self.kind as Word) & CAPABILITY_KIND_MASK;
        let instance_bits = (self.instance as Word) & CAPABILITY_INSTANCE_MASK;
        (self.nonce << (CAPABILITY_KIND_BITS + CAPABILITY_INSTANCE_BITS))
            | (instance_bits << CAPABILITY_KIND_BITS)
            | kind_bits
    }

    pub const fn from_id(id: Word) -> Option<Self> {
        let kind_raw = (id & CAPABILITY_KIND_MASK) as u8;
        let instance = ((id >> CAPABILITY_KIND_BITS) & CAPABILITY_INSTANCE_MASK) as u8;
        let nonce = id >> (CAPABILITY_KIND_BITS + CAPABILITY_INSTANCE_BITS);
        let kind = match kind_raw {
            1 => CapabilityKind::PciConfig,
            2 => CapabilityKind::Mmio,
            3 => CapabilityKind::Dma,
            4 => CapabilityKind::Interrupt,
            _ => return None,
        };
        if nonce == 0 || nonce > CAPABILITY_NONCE_MAX {
            None
        } else {
            Some(Self {
                kind,
                instance,
                nonce,
            })
        }
    }
}

/// Encode a non-zero image-local capability handle. The numeric handle is not
/// authority by itself: every privileged ABI import must validate it against
/// the capabilities provisioned by the machine substrate.
#[inline(always)]
pub const fn encode_capability(id: Word) -> Option<Word> {
    if id == 0 || id > CAPABILITY_ID_MAX {
        None
    } else {
        Some((id << TAG_BITS) | Tag::Capability as Word)
    }
}

#[inline(always)]
pub const fn decode_capability(word: Word) -> Option<Word> {
    if tag(word) == Tag::Capability as Word {
        let id = word >> TAG_BITS;
        if id != 0 {
            return Some(id);
        }
    }
    None
}

/// Encode a verified capability descriptor into an opaque capability Word.
#[inline(always)]
pub const fn encode_capability_descriptor(descriptor: CapabilityDescriptor) -> Option<Word> {
    encode_capability(descriptor.to_id())
}

/// Decode and validate the internal capability descriptor from a capability Word.
#[inline(always)]
pub const fn decode_capability_descriptor(word: Word) -> Option<CapabilityDescriptor> {
    if let Some(id) = decode_capability(word) {
        CapabilityDescriptor::from_id(id)
    } else {
        None
    }
}

/// Encode a non-zero, runtime-owned boxed-value handle. The handle is
/// **session-local**, not image-local like `Symbol`/`Closure`: it indexes a
/// runtime table (e.g. an append-only, non-interning string/vector arena)
/// that is created fresh per host session and does not survive across
/// sessions or processes. The concrete boxed kind (String today) is a
/// discriminant carried by the table entry itself, not by this word.
#[inline(always)]
pub const fn encode_boxed(handle: Word) -> Option<Word> {
    if handle == 0 || handle > BOXED_HANDLE_MAX {
        None
    } else {
        Some((handle << TAG_BITS) | Tag::Boxed as Word)
    }
}

#[inline(always)]
pub const fn decode_boxed(word: Word) -> Option<Word> {
    if tag(word) == Tag::Boxed as Word {
        let handle = word >> TAG_BITS;
        if handle != 0 {
            return Some(handle);
        }
    }
    None
}

pub const fn tag(word: Word) -> Word {
    word & TAG_MASK
}

/// Structural cons-pointer check. Heap ownership/range is a runtime check.
pub const fn is_aligned_cons_pointer(word: Word) -> bool {
    word != 0 && tag(word) == Tag::Cons as Word && word.is_multiple_of(CONS_ALIGNMENT as Word)
}

/// Tag an aligned runtime-owned descriptor pointer as a closure value.
#[inline(always)]
pub const fn encode_closure_pointer(pointer: Word) -> Option<Word> {
    if pointer != 0 && pointer.is_multiple_of(CLOSURE_ALIGNMENT as Word) {
        Some(pointer | Tag::Closure as Word)
    } else {
        None
    }
}

/// Recover the untagged descriptor address. Arena ownership remains a runtime check.
#[inline(always)]
pub const fn decode_closure_pointer(word: Word) -> Option<Word> {
    if tag(word) == Tag::Closure as Word {
        Some(word & !TAG_MASK)
    } else {
        None
    }
}

pub const fn is_false(word: Word) -> bool {
    word == NIL
}

/// Render the byte-exact Lisp projection from these constants.
///
/// Regenerate `target-contract.lisp` with:
/// `cargo run -p wsm-os-target --example emit_projection > target-contract.lisp`.
/// The committed-projection test then enforces byte parity.
pub fn render_contract() -> String {
    let runtime_imports = RUNTIME_IMPORTS.join(" ");
    let numeric_word_widths = format!(
        "{} {} {} {} {}",
        NUMERIC_WORD_SUPPORTED_WIDTHS[0],
        NUMERIC_WORD_SUPPORTED_WIDTHS[1],
        NUMERIC_WORD_SUPPORTED_WIDTHS[2],
        NUMERIC_WORD_SUPPORTED_WIDTHS[3],
        NUMERIC_WORD_SUPPORTED_WIDTHS[4],
    );
    format!(
        "; generated projection of crates/wsm-os-target; do not edit numeric values by hand\n\
((kind . wsm-os-target-contract)\n\
 (schema . \"{CONTRACT_SCHEMA}\")\n\
 (version . {CONTRACT_VERSION})\n\
 (architecture . {ARCHITECTURE})\n\
 (endianness . {ENDIANNESS})\n\
 (word . ((bits . {WORD_BITS}) (pointer-bits . {POINTER_BITS}) (tag-bits . {TAG_BITS}) (tag-mask . {TAG_MASK}) (payload-bits . {PAYLOAD_BITS})))\n\
 (tags . ((cons . {}) (nil . {}) (true . {}) (fixnum . {}) (symbol . {}) (closure . {}) (capability . {}) (boxed . {})))\n\
 (immediates . ((nil . {NIL}) (true . {TRUE})))\n\
 (fixnum . ((minimum . {FIXNUM_MIN}) (maximum . {FIXNUM_MAX}) (encoding . signed-shift-left-3-or-tag)))\n\
 (symbol . ((minimum-id . 1) (maximum-id . {SYMBOL_ID_MAX}) (scope . image-local-interned)))\n\
 (boxed . ((minimum-handle . 1) (maximum-handle . {BOXED_HANDLE_MAX}) (scope . session-local-runtime-table) (discriminant-location . inside-boxed-object) (kinds-defined-so-far . (string game-handle rational predicate-bit numeric-word)) (forgeable-by-wsm . false) (ownership . runtime-owned-table) (tag-space-remaining . 0)))\n\
 (numeric-word . ((boxed-kind . {}) (max-width-bits . {NUMERIC_WORD_MAX_WIDTH_BITS}) (supported-widths . ({numeric_word_widths})) (limb-bits . {NUMERIC_WORD_LIMB_BITS}) (limb-order . little-endian) (limb-count . ceil-width-over-64) (unused-high-bits . zero) (copy-in . true) (ownership . runtime-owned-table) (semantics . external)))\n\
 (predicate-bit . ((boxed-kind . {}) (bits . {PREDICATE_BIT_BITS}) (allowed . (0 1)) (word-tag . boxed) (canonicalization . runtime-context-singletons) (word-identity . stable-within-runtime-context) (legacy-true-alias . false) (nil-alias . false) (fixnum-alias . false) (semantics . external)))\n\
 (current-predicate-operations . ((atom-import . wsm_atom_predicate_bit) (eq-import . wsm_eq_predicate_bit) (result-carrier . predicate-bit) (semantics . external)))\n\
 (cons . ((bytes . {CONS_BYTES}) (alignment . {CONS_ALIGNMENT}) (car-offset . {CONS_CAR_OFFSET}) (cdr-offset . {CONS_CDR_OFFSET}) (zero-pointer . invalid) (ownership . bounded-runtime-heap)))\n\
 (closure . ((bytes . {CLOSURE_BYTES}) (alignment . {CLOSURE_ALIGNMENT}) (definition-id-offset . {CLOSURE_DEFINITION_ID_OFFSET}) (environment-ref-offset . {CLOSURE_ENVIRONMENT_REF_OFFSET}) (definition-scope . image-local) (ownership . bounded-runtime-closure-arena)))\n\
 (capability . ((minimum-id . 1) (maximum-id . {CAPABILITY_ID_MAX}) (scope . boot-provisioned) (forgeable-by-wsm . false) (privileged-use . runtime-validated)))\n\
 (calling-convention . ((name . {CALLING_CONVENTION}) (entry . {ENTRY_SYMBOL}) (context-register . {ENTRY_CONTEXT_REGISTER}) (result-register . {RESULT_REGISTER}) (stack-alignment-before-call . {STACK_ALIGNMENT_BEFORE_CALL}) (red-zone . forbidden)))\n\
 (runtime-imports . ({runtime_imports}))\n\
 (errors . ((out-of-memory . {}) (type . {}) (invalid-symbol . {}) (abi-violation . {}) (numeric-overflow . {})))\n\
 (truth . ((false-value . nil) (fixnum-zero . true)))\n\
 (target-scope . ((semantics . sens-contract-12) (semantic-authority . \"juv4uk/sens:contracts/language-contract-12.lisp\") (compiler-provenance . consumer-evidence) (runtime-provenance . consumer-evidence)))\n\
 )\n",
        Tag::Cons as u8,
        Tag::Nil as u8,
        Tag::True as u8,
        Tag::Fixnum as u8,
        Tag::Symbol as u8,
        Tag::Closure as u8,
        Tag::Capability as u8,
        Tag::Boxed as u8,
        BoxedKind::NumericWord as u8,
        BoxedKind::PredicateBit as u8,
        ErrorCode::OutOfMemory as u32,
        ErrorCode::Type as u32,
        ErrorCode::InvalidSymbol as u32,
        ErrorCode::AbiViolation as u32,
        ErrorCode::NumericOverflow as u32,
    )
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::*;
    use std::format;
    use std::string::String;

    #[test]
    fn fixnum_boundaries_round_trip() {
        for value in [FIXNUM_MIN, -1, 0, 1, FIXNUM_MAX] {
            let encoded = encode_fixnum(value).expect("boundary must encode");
            assert_eq!(decode_fixnum(encoded), Some(value));
        }
        assert_eq!(encode_fixnum(FIXNUM_MIN - 1), None);
        assert_eq!(encode_fixnum(FIXNUM_MAX + 1), None);
    }

    #[test]
    fn symbols_are_non_zero_image_local_ids() {
        assert_eq!(encode_symbol(0), None);
        assert_eq!(decode_symbol(encode_symbol(1).unwrap()), Some(1));
        assert_eq!(
            decode_symbol(encode_symbol(SYMBOL_ID_MAX).unwrap()),
            Some(SYMBOL_ID_MAX)
        );
    }

    #[test]
    fn capabilities_are_distinct_non_zero_handles() {
        assert_eq!(encode_capability(0), None);
        let capability = encode_capability(1).unwrap();
        assert_eq!(decode_capability(capability), Some(1));
        assert_eq!(decode_fixnum(capability), None);
        assert_eq!(decode_symbol(capability), None);
        assert_eq!(decode_capability(TRUE), None);
    }

    #[test]
    fn capability_descriptors_round_trip_and_reject_forgery() {
        let desc = CapabilityDescriptor::new(CapabilityKind::PciConfig, 0, 0x1234_5678).unwrap();
        let word = encode_capability_descriptor(desc).unwrap();
        assert_eq!(decode_capability_descriptor(word), Some(desc));

        // Different kind
        let mmio_desc = CapabilityDescriptor::new(CapabilityKind::Mmio, 1, 0x1234_5678).unwrap();
        let mmio_word = encode_capability_descriptor(mmio_desc).unwrap();
        assert_ne!(word, mmio_word);
        let decoded_mmio = decode_capability_descriptor(mmio_word).unwrap();
        assert_eq!(decoded_mmio.kind, CapabilityKind::Mmio);
        assert_eq!(decoded_mmio.instance, 1);

        // Zero or overflowing nonce fails
        assert_eq!(
            CapabilityDescriptor::new(CapabilityKind::PciConfig, 0, 0),
            None
        );
        assert_eq!(
            CapabilityDescriptor::new(CapabilityKind::PciConfig, 0, CAPABILITY_NONCE_MAX + 1),
            None
        );

        // Invalid kind rejected in from_id
        assert_eq!(CapabilityDescriptor::from_id(0), None);
        // Nonce is 0 in from_id
        assert_eq!(CapabilityDescriptor::from_id(1), None);
    }

    #[test]
    fn truth_and_pointer_shapes_are_distinct() {
        assert!(is_false(NIL));
        assert!(!is_false(TRUE));
        assert!(!is_false(encode_fixnum(0).unwrap()));
        assert!(!is_aligned_cons_pointer(0));
        assert!(is_aligned_cons_pointer(0x1000));
        assert!(!is_aligned_cons_pointer(0x1008));
    }

    #[test]
    fn closure_descriptor_is_metadata_not_a_runtime_value() {
        let descriptor = ClosureDescriptor::new(7, NIL);
        assert_eq!(descriptor.definition_id, 7);
        assert_eq!(descriptor.environment_ref, NIL);
        assert_eq!(core::mem::size_of::<ClosureDescriptor>(), 16);
    }

    #[test]
    fn closure_pointer_tag_round_trips_without_claiming_ownership() {
        let encoded = encode_closure_pointer(0x1000).unwrap();
        assert_eq!(tag(encoded), Tag::Closure as Word);
        assert_eq!(decode_closure_pointer(encoded), Some(0x1000));
        assert_eq!(encode_closure_pointer(0), None);
        assert_eq!(encode_closure_pointer(0x1008), None);
        assert_eq!(decode_closure_pointer(TRUE), None);
    }

    #[test]
    fn flat_eight_routes_are_absent_from_the_active_abi() {
        let projection = render_contract();
        for token in [
            "sid8",
            "wsm_sid8_new",
            "wsm_sid8_bits",
            "external-my-lisp-contract",
        ] {
            assert!(
                !projection.contains(token),
                "Contract 12.0 prohibits an active flat-eight route: {token}"
            );
        }
        for import in ["wsm_sid8_new", "wsm_sid8_bits"] {
            assert!(
                !RUNTIME_IMPORTS.contains(&import),
                "retired import must not be ratified: {import}"
            );
        }
        assert!(
            projection.contains("(semantics . sens-contract-12)"),
            "target scope must name SENS Contract 12 as semantic authority"
        );
        assert!(
            projection.contains(
                "(semantic-authority . \"juv4uk/sens:contracts/language-contract-12.lisp\")"
            ),
            "target scope must point at the normative SENS contract"
        );
        let active_kinds = [
            BoxedKind::String as u8,
            BoxedKind::GameHandle as u8,
            BoxedKind::Rational as u8,
            BoxedKind::PredicateBit as u8,
            BoxedKind::NumericWord as u8,
        ];
        assert_eq!(
            active_kinds,
            [1, 2, 3, 5, 6],
            "discriminant 4 stays retired"
        );
    }

    #[test]
    fn numeric_word_descriptor_preserves_width_and_canonical_limbs() {
        let d12 = NumericWordDescriptor::new(12, [0x0fff, 0, 0]).unwrap();
        let d24 = NumericWordDescriptor::new(24, [0x0fff, 0, 0]).unwrap();
        assert_eq!(d12.kind, BoxedKind::NumericWord);
        assert_eq!(d12.width_bits, 12);
        assert_eq!(d12.limb_count(), 1);
        assert_eq!(d12.limb(0), Some(0x0fff));
        assert_eq!(d12.limb(1), None);
        assert_ne!(d12, d24, "equal payloads at D12/D24 retain distinct width");
        assert_eq!(core::mem::size_of::<NumericWordDescriptor>(), 32);
        assert_eq!(core::mem::align_of::<NumericWordDescriptor>(), 8);
    }

    #[test]
    fn numeric_word_descriptor_accepts_only_the_bounded_domain_profile() {
        for width in NUMERIC_WORD_SUPPORTED_WIDTHS {
            assert!(is_supported_numeric_word_width(width));
            assert_eq!(
                numeric_word_limb_count(width),
                Some((width as usize + 63) / 64)
            );
        }
        for width in [0, 8, 11, 13, 36, 64, 128, 256] {
            assert!(!is_supported_numeric_word_width(width));
            assert_eq!(numeric_word_limb_count(width), None);
            assert!(NumericWordDescriptor::new(width, [0; 3]).is_none());
        }
    }

    #[test]
    fn numeric_word_descriptor_rejects_nonzero_padding_bits_and_unused_limbs() {
        assert!(NumericWordDescriptor::new(12, [0x1000, 0, 0]).is_none());
        assert!(NumericWordDescriptor::new(24, [0, 1 << 24, 0]).is_none());
        assert!(NumericWordDescriptor::new(96, [0, 1 << 32, 0]).is_none());
        assert!(NumericWordDescriptor::new(12, [0, 0, 1]).is_none());
    }

    #[test]
    fn numeric_word_imports_are_separate_from_rational_and_predicate_bit() {
        for symbol in [
            "wsm_numeric_word_new",
            "wsm_numeric_word_width",
            "wsm_numeric_word_limb_count",
            "wsm_numeric_word_limb",
        ] {
            assert!(RUNTIME_IMPORTS.contains(&symbol));
        }
        assert_eq!(BoxedKind::NumericWord as u8, 6);
        assert_eq!(BoxedKind::Rational as u8, 3);
        assert_eq!(BoxedKind::PredicateBit as u8, 5);
    }

    #[test]
    fn predicate_bit_boxed_payload_is_exactly_one_bit() {
        let bit0 = BoxedPredicateBit::new(0).expect("bit 0 is representable");
        let bit1 = BoxedPredicateBit::new(1).expect("bit 1 is representable");
        assert_eq!(bit0.kind, BoxedKind::PredicateBit);
        assert_eq!(bit1.kind, BoxedKind::PredicateBit);
        assert_eq!(bit0.exact_bit(), 0);
        assert_eq!(bit1.exact_bit(), 1);
        assert_eq!(BoxedPredicateBit::new(2), None);
        assert_eq!(BoxedKind::PredicateBit as u8, 5);
        assert_eq!(core::mem::size_of::<BoxedPredicateBit>(), 2);
    }

    #[test]
    fn predicate_bit_projection_requires_context_singletons_without_truth_aliases() {
        let projection = render_contract();
        assert!(projection.contains("(canonicalization . runtime-context-singletons)"));
        assert!(projection.contains("(legacy-true-alias . false)"));
        assert!(projection.contains("(nil-alias . false)"));
        assert!(projection.contains("(fixnum-alias . false)"));
        for import in [
            "wsm_predicate_bit_0",
            "wsm_predicate_bit_1",
            "wsm_predicate_bit_bits",
        ] {
            assert!(RUNTIME_IMPORTS.contains(&import));
        }
    }

    #[test]
    fn current_predicate_operations_are_distinct_from_historical_truth_abi() {
        let projection = render_contract();
        for import in ["wsm_atom_predicate_bit", "wsm_eq_predicate_bit"] {
            assert!(RUNTIME_IMPORTS.contains(&import));
        }
        assert!(!RUNTIME_IMPORTS.contains(&"wsm_atom"));
        assert!(!RUNTIME_IMPORTS.contains(&"wsm_eq"));
        assert!(!projection.contains("wsm_atom "));
        assert!(!projection.contains("wsm_eq "));

        assert!(projection.contains(
            "(current-predicate-operations . ((atom-import . wsm_atom_predicate_bit) (eq-import . wsm_eq_predicate_bit) (result-carrier . predicate-bit) (semantics . external)))"
        ));
        assert!(!projection.contains("(no ."));
        assert!(!projection.contains("(yes ."));
    }

    #[test]
    fn boxed_handles_are_distinct_non_zero_session_local_ids() {
        assert_eq!(encode_boxed(0), None);
        let boxed = encode_boxed(1).unwrap();
        assert_eq!(decode_boxed(boxed), Some(1));
        assert_eq!(decode_fixnum(boxed), None);
        assert_eq!(decode_symbol(boxed), None);
        assert_eq!(decode_capability(boxed), None);
        assert_eq!(decode_boxed(TRUE), None);
        assert_eq!(
            decode_boxed(encode_boxed(BOXED_HANDLE_MAX).unwrap()),
            Some(BOXED_HANDLE_MAX)
        );
    }

    #[test]
    fn tag_values_are_unique_and_fit_mask() {
        let tags = [
            Tag::Cons,
            Tag::Nil,
            Tag::True,
            Tag::Fixnum,
            Tag::Symbol,
            Tag::Closure,
            Tag::Capability,
            Tag::Boxed,
        ];
        for (index, left) in tags.iter().enumerate() {
            assert!((*left as Word) <= TAG_MASK);
            for right in &tags[index + 1..] {
                assert_ne!(*left as u8, *right as u8);
            }
        }
    }

    #[test]
    fn committed_wsm_projection_is_current() {
        assert_eq!(CONTRACT_PROJECTION, render_contract());
    }

    #[test]
    fn numeric_word_projection_is_domain_qualified_and_representation_only() {
        let projection = render_contract();
        assert!(projection.contains("(version . 12)"));
        assert!(projection.contains("(supported-widths . (12 24 48 96 192))"));
        assert!(projection.contains("(limb-order . little-endian)"));
        assert!(projection.contains("(semantics . external)"));
        assert!(projection.contains("wsm_numeric_word_new"));
    }

    #[test]
    fn error_projection_covers_every_ratified_error_code() {
        let projection = render_contract();
        for (name, code) in [
            ("out-of-memory", ErrorCode::OutOfMemory),
            ("type", ErrorCode::Type),
            ("invalid-symbol", ErrorCode::InvalidSymbol),
            ("abi-violation", ErrorCode::AbiViolation),
            ("numeric-overflow", ErrorCode::NumericOverflow),
        ] {
            let expected = format!("({name} . {})", code as u32);
            assert!(
                projection.contains(&expected),
                "target projection omitted ratified error code: {expected}"
            );
        }
    }
}
