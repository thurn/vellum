// Generated from the card store by `just card header`: notes go below the end marker.
//! The Eternity Elevator {5}
//! Legendary Artifact — Spacecraft
//!
//! {T}: Add {C}{C}{C}.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery.)
//! 20+ | {T}: Add X mana of any one color, where X is the number of charge counters on The Eternity
//! Elevator.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEternityElevator
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<20>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Counters(
            this(),
            CounterKind::Charge,
        ))],
    )])
    .card();
