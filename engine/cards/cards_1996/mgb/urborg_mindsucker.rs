// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Mindsucker {2}{B}
//! Creature — Horror, 2/2
//!
//! {B}, Sacrifice this creature: Target opponent discards a card at random. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft b14d6ad2a33d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgMindsucker
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&discard_at_random(target_player(), Amount::Fixed(1))),
    ])
    .card();
