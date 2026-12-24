// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Hoodlums {5}{B}
//! Creature — Goblin Warrior, 4/1
//!
//! This creature can't block.
//! When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this
//! creature. (Each clashing player reveals the top card of their library, then puts that card on
//! their choice of the top or bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Phase draft 3c2f09137740: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogHoodlums
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        when_enters(&sequence(&[
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .card();
