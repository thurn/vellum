// Generated from the card store by `just card header`: notes go below the end marker.
//! Morska, Undersea Sleuth {G}{W}{U}
//! Legendary Creature — Vedalken Fish Detective, 2/3
//!
//! You have no maximum hand size.
//! At the beginning of your upkeep, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! Whenever you draw your second card each turn, put two +1/+1 counters on Morska.
// End of the generated card header.
// Provisional (unread ba0c06c9e836, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef =
    Printed::MorskaUnderseaSleuth
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&investigate()),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        ])
        .card()
        .creating(&[&crate::tokens::CLUE]);
