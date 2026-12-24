// Generated from the card store by `just card header`: notes go below the end marker.
//! Bright Reprisal {4}{W}
//! Instant
//!
//! Destroy target attacking creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 22821e2e0d97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrightReprisal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
