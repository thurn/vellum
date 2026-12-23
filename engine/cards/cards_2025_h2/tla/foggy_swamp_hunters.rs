// Generated from the card store by `just card header`: notes go below the end marker.
//! Foggy Swamp Hunters {3}{B}
//! Creature — Human Ranger Ally, 3/4
//!
//! As long as you've drawn two or more cards this turn, this creature has lifelink and menace. (It
//! can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const DREW_TWO: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::FoggySwampHunters
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(DREW_TWO),
        modifications: &[
            Modification::AddKeywords(Keywords::LIFELINK),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .card();
