// Generated from the card store by `just card header`: notes go below the end marker.
//! Signpost Scarecrow {4}
//! Artifact Creature — Scarecrow, 2/4
//!
//! Vigilance
//! {2}: Add one mana of any color.
// End of the generated card header.
// Phase draft c8571e274837: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SignpostScarecrow
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::mana(
        Cost::mana(mana("{2}")),
        ManaSet::any_color(1),
    )])
    .card();
