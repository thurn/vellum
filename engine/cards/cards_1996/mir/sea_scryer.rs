// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Scryer {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {U}.
// End of the generated card header.
// Phase draft d7ce95a93673: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaScryer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Blue),
        ),
    ])
    .card();
