#![cfg(feature = "derive")]
#![forbid(unsafe_code)]

use enum_ordinalize::Ordinalize;

#[cfg(feature = "traits")]
#[test]
fn implicit_successors_preserve_shift_precedence() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Ordinalize)]
    #[repr(u8)]
    enum Shift {
        First = 1 << 2,
        Second,
        Third,
    }

    assert_eq!([Shift::First as u8, Shift::Second as u8, Shift::Third as u8], Shift::VALUES);
    for variant in [Shift::First, Shift::Second, Shift::Third] {
        assert_eq!(variant as u8, variant.ordinal());
        assert_eq!(Some(variant), Shift::from_ordinal(variant as u8));
    }
    assert_eq!(None, Shift::from_ordinal(8));
}

#[cfg(feature = "traits")]
#[test]
fn implicit_successors_preserve_bitwise_precedence() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Ordinalize)]
    #[repr(i16)]
    enum Bitwise {
        First = 1 | 4,
        Second,
        Third,
    }

    assert_eq!(
        [Bitwise::First as i16, Bitwise::Second as i16, Bitwise::Third as i16],
        Bitwise::VALUES
    );
    for variant in [Bitwise::First, Bitwise::Second, Bitwise::Third] {
        assert_eq!(variant as i16, variant.ordinal());
        assert_eq!(Some(variant), Bitwise::from_ordinal(variant as i16));
    }
    assert_eq!(None, Bitwise::from_ordinal(8));
}

#[test]
fn inherent_methods_preserve_shift_precedence() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Ordinalize)]
    #[ordinalize(impl_trait = false)]
    #[ordinalize(ordinal(pub const fn ordinal))]
    #[ordinalize(from_ordinal(pub const fn from_ordinal))]
    #[ordinalize(values(pub const VALUES))]
    #[repr(u8)]
    enum Shift {
        First = 8 >> 1,
        Second,
        Third,
    }

    assert_eq!([Shift::First as u8, Shift::Second as u8, Shift::Third as u8], Shift::VALUES);
    for variant in [Shift::First, Shift::Second, Shift::Third] {
        assert_eq!(variant as u8, variant.ordinal());
        assert_eq!(Some(variant), Shift::from_ordinal(variant as u8));
    }
    assert_eq!(None, Shift::from_ordinal(2));
}

#[cfg(feature = "traits")]
#[test]
fn ordinary_literal_and_additive_successors_keep_their_values() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Ordinalize)]
    #[repr(u8)]
    enum Control {
        First = 4,
        Second,
        Third = 1 + 7,
        Fourth,
    }

    assert_eq!(
        [Control::First as u8, Control::Second as u8, Control::Third as u8, Control::Fourth as u8],
        Control::VALUES
    );
    for variant in [Control::First, Control::Second, Control::Third, Control::Fourth] {
        assert_eq!(variant as u8, variant.ordinal());
        assert_eq!(Some(variant), Control::from_ordinal(variant as u8));
    }
}
