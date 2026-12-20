// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Ball {3}
//! Artifact
//!
//! {1}, {T}: Scry 2. (Look at the top two cards of your library, then put any number of them on the
//! bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft 25ac0b32a050: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalBall
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&scry(you(), 2))
    ])
    .card();
