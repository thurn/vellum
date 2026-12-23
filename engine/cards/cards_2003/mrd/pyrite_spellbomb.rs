// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrite Spellbomb {1}
//! Artifact
//!
//! {R}, Sacrifice this artifact: It deals 2 damage to any target.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 97b89fe52b5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyriteSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
