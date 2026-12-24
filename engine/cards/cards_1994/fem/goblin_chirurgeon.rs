// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Chirurgeon {R}
//! Creature — Goblin Shaman, 0/2
//!
//! Sacrifice a Goblin: Regenerate target creature.
// End of the generated card header.
// Provisional (unread 43a3c8a7a038, rulings, ui): `just set debt` says what is left to settle.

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
