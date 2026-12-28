// Generated from the card store by `just card header`: notes go below the end marker.
//! Bebop & Rocksteady {1}{B/G}{B/G}
//! Legendary Creature — Boar Rhino Mutant, 7/5
//!
//! Whenever Bebop & Rocksteady attack or block, sacrifice a permanent unless you discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOLL: Effect = unless(
    &sacrifice_chosen(you(), Filter::Any, 1),
    you(),
    Cost::of_parts(&[CostPart::discard(Filter::Any)]),
);

pub static CARD: CardDef = Printed::BebopRocksteady
    .abilities(&[
        whenever_attacks(&TOLL),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&TOLL)
            .in_paragraph_before(),
    ])
    .card();
