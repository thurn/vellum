// Generated from the card store by `just card header`: notes go below the end marker.
//! River Serpent {5}{U}
//! Creature — Serpent, 5/5
//!
//! This creature can't attack unless there are five or more cards in your graveyard.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread ac600e192443, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverSerpent
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(5),
        ))),
        Ability::cycling(mana("{U}")),
    ])
    .card();
