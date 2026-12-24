// Generated from the card store by `just card header`: notes go below the end marker.
//! Supreme Verdict {1}{W}{W}{U}
//! Sorcery
//!
//! This spell can't be countered.
//! Destroy all creatures.
// End of the generated card header.
// Provisional (unread 7c77381fd1fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupremeVerdict
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
    ])
    .card();
