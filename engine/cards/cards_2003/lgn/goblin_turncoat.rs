// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Turncoat {1}{B}
//! Creature — Goblin Mercenary, 2/1
//!
//! Sacrifice a Goblin: Regenerate this creature.
// End of the generated card header.
// Provisional (unread ae54810c9924, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTurncoat
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
