// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Mindservant {1}
//! Artifact Creature — Myr, 1/1
//!
//! {2}, {T}: Shuffle your library.
// End of the generated card header.
// Provisional (unread ed0509b08cef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrMindservant
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&shuffle(you()))
    ])
    .card();
