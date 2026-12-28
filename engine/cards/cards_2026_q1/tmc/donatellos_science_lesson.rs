// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello's Science Lesson {2}{U}
//! Instant
//!
//! Tap up to two target creatures. Up to two target players each draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonatellosScienceLesson
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to(2, TargetKind::Player, Filter::Any),
        ])
        .effect(&sequence(&[
            Effect::Tap(target()),
            draw(nth_target_player(1), 1),
        ]))])
    .card();
