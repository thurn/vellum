// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuran Orb {0}
//! Artifact
//!
//! Sacrifice a land: You gain 2 life.
// End of the generated card header.
// Provisional (unread 4e53fa65e41c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZuranOrb
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&gain_life(you(), 2)),
    ])
    .card();
