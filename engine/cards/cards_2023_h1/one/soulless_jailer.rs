// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulless Jailer {2}
//! Artifact Creature — Phyrexian Golem, 0/4
//!
//! Permanent cards in graveyards can't enter the battlefield.
//! Players can't cast noncreature spells from graveyards or exile.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoullessJailer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::EnterFromZone {
                objects: Filter::Types(Types::PERMANENT),
                from: ZoneSet::of(Zone::Graveyard),
            },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastFromZone {
                zones: ZoneSet::of(Zone::Graveyard).union(ZoneSet::of(Zone::Exile)),
                spells: noncreature(),
            },
            when: When::Never,
        }),
    ])
    .card();
