// Generated from the card store by `just card header`: notes go below the end marker.
//! Obliterate {6}{R}{R}
//! Sorcery
//!
//! This spell can't be countered.
//! Destroy all artifacts, creatures, and lands. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 399e8745899f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Obliterate
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ])))),
    ])
    .card();
