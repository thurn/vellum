// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Sliver {3}{G}
//! Creature — Sliver, 2/2
//!
//! This spell can't be countered.
//! Sliver spells can't be countered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootSliver
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Subtype(Subtype::Sliver),
            }),
            when: When::Never,
        }),
    ])
    .card();
