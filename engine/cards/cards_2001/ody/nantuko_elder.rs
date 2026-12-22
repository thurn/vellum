// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Elder {2}{G}
//! Creature — Insect Druid, 1/2
//!
//! {T}: Add {C}{G}.
// End of the generated card header.
// Phase draft f65e02c59b0d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoElder
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[
            Term::of(ManaColor::Colorless, 1),
            Term::one(ManaColor::Green),
        ],
    )])
    .card();
