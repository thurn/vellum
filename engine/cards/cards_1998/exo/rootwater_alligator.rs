// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Alligator {3}{G}
//! Creature — Crocodile, 3/2
//!
//! Sacrifice a Forest: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 1b248e23fa60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterAlligator
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Forest,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
