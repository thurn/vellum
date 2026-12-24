// Generated from the card store by `just card header`: notes go below the end marker.
//! Rend Flesh {2}{B}
//! Instant — Arcane
//!
//! Destroy target non-Spirit creature.
// End of the generated card header.
// Provisional (unread 7e27d67fcc32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RendFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
