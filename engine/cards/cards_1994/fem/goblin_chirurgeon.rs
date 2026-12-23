// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Chirurgeon {R}
//! Creature — Goblin Shaman, 0/2
//!
//! Sacrifice a Goblin: Regenerate target creature.
// End of the generated card header.
// Phase draft 43a3c8a7a038: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinChirurgeon
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&regenerate(target())),
    ])
    .card();
