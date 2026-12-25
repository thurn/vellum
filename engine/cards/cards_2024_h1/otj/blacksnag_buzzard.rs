// Generated from the card store by `just card header`: notes go below the end marker.
//! Blacksnag Buzzard {2}{B}
//! Creature — Bird, 2/1
//!
//! Flying
//! This creature enters with a +1/+1 counter on it if a creature died this turn.
//! Plot {1}{B} (You may pay {1}{B} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (unread 9c8d5241fed6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlacksnagBuzzard
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::plot(mana("{1}{B}")),
    ])
    .card();
