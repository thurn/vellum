// Generated from the card store by `just card header`: notes go below the end marker.
//! Repel the Darkness {2}{W}
//! Instant
//!
//! Tap up to two target creatures.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 80fb6d002e81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepelTheDarkness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))])
    .card();
