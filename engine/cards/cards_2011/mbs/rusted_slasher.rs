// Generated from the card store by `just card header`: notes go below the end marker.
//! Rusted Slasher {4}
//! Artifact Creature — Phyrexian Horror, 4/1
//!
//! Sacrifice an artifact: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 56d378db8352, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustedSlasher
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
