// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Secret Streams {3}{U}
//! Creature — Merfolk Warrior, 2/3
//!
//! Creatures you control with +1/+1 counters on them can't be blocked.
// End of the generated card header.
// Provisional (unread 39a4b7a0ea8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfSecretStreams
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ]))),
        when: When::AsUsual,
    })])
    .card();
