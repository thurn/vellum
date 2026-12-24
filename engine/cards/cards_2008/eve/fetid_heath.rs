// Generated from the card store by `just card header`: notes go below the end marker.
//! Fetid Heath
//! Land
//!
//! {T}: Add {C}.
//! {W/B}, {T}: Add {W}{W}, {W}{B}, or {B}{B}.
// End of the generated card header.
// Phase draft 7375754ef47c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FetidHeath
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{W/B}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index()) | (1 << ManaColor::Black.index()),
                2,
            )],
        ),
    ])
    .card();
