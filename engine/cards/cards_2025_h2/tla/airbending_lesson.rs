// Generated from the card store by `just card header`: notes go below the end marker.
//! Airbending Lesson {2}{W}
//! Instant — Lesson
//!
//! Airbend target nonland permanent. (Exile it. While it's exiled, its owner may cast it for {2}
//! rather than its mana cost.)
//! Draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirbendingLesson
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&sequence(&[airbend(target()), draw(you(), 1)]))])
    .card();
