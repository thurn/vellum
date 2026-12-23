// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterbending Lesson {3}{U}
//! Sorcery — Lesson
//!
//! Draw three cards. Then discard a card unless you waterbend {2}. (While paying a waterbend cost,
//! you can tap your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterbendingLesson
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        unless(
            &discard(you(), 1),
            you(),
            Cost::of(ManaCost::generic(2), &[CostPart::waterbend(2)]),
        ),
    ]))])
    .card();
