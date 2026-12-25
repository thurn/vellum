// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinehorn Minotaur {2}{R}
//! Creature — Minotaur Berserker, 2/3
//!
//! As long as you've drawn two or more cards this turn, this creature has double strike.
// End of the generated card header.
// Provisional (unread 89205107aeb6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinehornMinotaur
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
