// Generated from the card store by `just card header`: notes go below the end marker.
//! Study Break {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 88ace10998a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StudyBreak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[Effect::Tap(target()), learn()]))])
    .card();
