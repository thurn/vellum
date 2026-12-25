// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Dominaria {2}{W}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, you gain 4 life and draw a card.
//!
//! Serra Faithkeeper
//! Creature — Angel, 4/4
//!
//! Flying, vigilance
// End of the generated card header.
// Provisional (unread 89d5aaa0375a, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfDominaria,
    PrintedShape::InvasionOfDominaria,
    &[
        Printed::InvasionOfDominaria
            .abilities(&[
                Ability::siege(),
                when_enters(&sequence(&[gain_life(you(), 4), draw(you(), 1)])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::And])]),
        Printed::SerraFaithkeeper.keywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
    ],
);
