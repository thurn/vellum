// Generated from the card store by `just card header`: notes go below the end marker.
//! Flubs, the Fool {G}{U}{R}
//! Legendary Creature — Frog Scout, 0/5
//!
//! You may play an additional land on each of your turns.
//! Whenever you play a land or cast a spell, draw a card if you have no cards in hand. Otherwise,
//! discard a card.
// End of the generated card header.
// Provisional (unread 153cdcdcddb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlubsTheFool
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&const { Trigger::plays_from(Players::You, ZoneSet::ALL) }).effect(
            &if_else(
                Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &draw(you(), 1),
                &discard(you(), 1),
            ),
        ),
    ])
    .card();
