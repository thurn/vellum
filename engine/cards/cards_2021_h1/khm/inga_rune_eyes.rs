// Generated from the card store by `just card header`: notes go below the end marker.
//! Inga Rune-Eyes {3}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! When Inga Rune-Eyes enters, scry 3.
//! When Inga Rune-Eyes dies, draw three cards if three or more creatures died this turn.
// End of the generated card header.
// Provisional (unread e4748573f93d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IngaRuneEyes
    .abilities(&[
        when_enters(&scry(you(), 3)),
        Ability::triggered(&Trigger::DIES).effect(&if_then(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &draw(you(), 3),
        )),
    ])
    .card();
