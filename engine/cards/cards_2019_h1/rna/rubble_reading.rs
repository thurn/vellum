// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubble Reading {3}{R}
//! Sorcery
//!
//! Destroy target land. Scry 2.
// End of the generated card header.
// Provisional (unread 087df6a05ed3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubbleReading
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 2)]))])
    .card();
