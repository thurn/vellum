// Generated from the card store by `just card header`: notes go below the end marker.
//! Loan Shark {3}{U}
//! Creature — Shark Rogue, 3/4
//!
//! When this creature enters, if you've cast two or more spells this turn, draw a card.
//! Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (unread c33f0ee011da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoanShark
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&draw(you(), 1)),
        Ability::plot(mana("{3}{U}")),
    ])
    .card();
