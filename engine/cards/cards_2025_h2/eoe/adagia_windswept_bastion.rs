// Generated from the card store by `just card header`: notes go below the end marker.
//! Adagia, Windswept Bastion
//! Land — Planet
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Planet. Station only as a sorcery.)
//! 12+ | {3}{W}, {T}: Create a token that's a copy of target artifact or enchantment you control,
//! except it's legendary. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdagiaWindsweptBastion
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[Modification::grant(0)])),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                yours(),
            ])))
            .as_a_sorcery()
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
    ])
    .excepts(&[CopyException::LEGENDARY])
    .card();
