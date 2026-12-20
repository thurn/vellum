// Generated from the card store by `just card header`: notes go below the end marker.
//! Dementia Bat {4}{B}
//! Creature — Phyrexian Bat, 2/2
//!
//! Flying
//! {4}{B}, Sacrifice this creature: Target player discards two cards.
// End of the generated card header.
// Phase draft 85ad35bfb45b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DementiaBat
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
    ])
    .card();
