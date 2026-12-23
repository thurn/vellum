// Generated from the card store by `just card header`: notes go below the end marker.
//! Limestone Golem {6}
//! Artifact Creature — Golem, 3/4
//!
//! {2}, Sacrifice this creature: Target player draws a card.
// End of the generated card header.
// Phase draft c3b3ff4ce7dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LimestoneGolem
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
    ])
    .card();
