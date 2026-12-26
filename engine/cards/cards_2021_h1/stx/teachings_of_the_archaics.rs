// Generated from the card store by `just card header`: notes go below the end marker.
//! Teachings of the Archaics {2}{U}
//! Sorcery — Lesson
//!
//! If an opponent has more cards in hand than you, draw two cards. Draw three cards instead if an
//! opponent has at least four more cards in hand than you.
// End of the generated card header.

use crate::prelude::*;

const HAND: Amount = Amount::Count(&hand_of(&Players::You));
const MOST_HAND: Amount = Amount::Most(Players::EachOpponent, &HAND);

pub static CARD: CardDef = Printed::TeachingsOfTheArchaics
    .abilities(&[Ability::spell().effect(&if_then(
        Condition::Compare(MOST_HAND, Comparison::MoreThan, HAND),
        &if_else(
            Condition::Compare(MOST_HAND, Comparison::AtLeast, Amount::Plus(4, &HAND)),
            &draw(you(), 3),
            &draw(you(), 2),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
