// Generated from the card store by `just card header`: notes go below the end marker.
//! Nath's Elite {4}{G}
//! Creature — Elf Warrior, 4/2
//!
//! All creatures able to block this creature do so.
//! When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this
//! creature. (Each clashing player reveals the top card of their library, then puts that card on
//! their choice of the top or bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NathsElite
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        }),
        when_enters(&sequence(&[
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
