// Generated from the card store by `just card header`: notes go below the end marker.
//! Smash {2}{R}
//! Instant
//!
//! Destroy target artifact.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 70bf4a227f5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
