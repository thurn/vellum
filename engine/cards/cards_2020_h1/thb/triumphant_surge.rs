// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumphant Surge {3}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater. You gain 3 life.
// End of the generated card header.
// Provisional (unread b6d83e73ccdc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphantSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
