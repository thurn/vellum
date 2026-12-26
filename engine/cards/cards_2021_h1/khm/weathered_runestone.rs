// Generated from the card store by `just card header`: notes go below the end marker.
//! Weathered Runestone {2}
//! Artifact
//!
//! Nonland permanent cards in graveyards and libraries can't enter the battlefield.
//! Players can't cast spells from graveyards or libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZONES: ZoneSet = ZoneSet::GRAVEYARD.union(ZoneSet::of(Zone::Library));

pub static CARD: CardDef = Printed::WeatheredRunestone
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::EnterFromZone {
                objects: Filter::All(&[Filter::Types(Types::PERMANENT), nonland()]),
                from: ZONES,
            },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastFromZone {
                zones: ZONES,
                spells: Filter::Any,
            },
            when: When::Never,
        }),
    ])
    .card();
