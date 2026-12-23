// Generated from the card store by `just card header`: notes go below the end marker.
//! Uthros, Titanic Godcore
//! Land — Planet
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Planet. Station only as a sorcery.)
//! 12+ | {U}, {T}: Add {U} for each artifact you control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UthrosTitanicGodcore
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::mana_of(
        Cost::of(mana("{U}"), &[CostPart::TAP]),
        &[Term::counted(
            ManaColor::Blue,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                yours(),
            ]))),
        )],
    )])
    .card();
