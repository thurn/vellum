// Generated from the card store by `just card header`: notes go below the end marker.
//! Accumulate Wisdom {1}{U}
//! Instant — Lesson
//!
//! Look at the top three cards of your library. Put one of those cards into your hand and the rest
//! on the bottom of your library in any order. Put each of those cards into your hand instead if
//! there are three or more Lesson cards in your graveyard.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSONS: Objects = cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Lesson));

pub static CARD: CardDef = Printed::AccumulateWisdom
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        3,
        Taken::PutIf {
            base: 1,
            condition: &Condition::Compare(
                Amount::Count(&LESSONS),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            instead: 3,
        },
        LibraryOrder::Any,
    ))])
    .card();
