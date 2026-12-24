// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunneler Wurm {6}{G}{G}
//! Creature — Wurm, 6/6
//!
//! Discard a card: Regenerate this creature.
// End of the generated card header.
// Provisional (unread d7688e15a4f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TunnelerWurm
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
