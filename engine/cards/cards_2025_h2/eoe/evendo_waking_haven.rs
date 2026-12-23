// Generated from the card store by `just card header`: notes go below the end marker.
//! Evendo, Waking Haven
//! Land — Planet
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Planet. Station only as a sorcery.)
//! 12+ | {G}, {T}: Add {G} for each creature you control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvendoWakingHaven
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::mana_of(
        Cost::of(mana("{G}"), &[CostPart::TAP]),
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&permanents(creature_you_control())),
        )],
    )])
    .card();
