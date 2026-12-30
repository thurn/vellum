// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishadan Brigand {4}{U}
//! Creature — Human Pirate, 3/2
//!
//! Flying
//! When this creature enters, each opponent sacrifices a permanent of their choice unless they pay
//! {3}.
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishadanBrigand
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&each_may_pay(
            Players::EachOpponent,
            Cost::mana(mana("{3}")),
            &sacrifice_chosen(Players::Unpaid, Filter::Any, 1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
