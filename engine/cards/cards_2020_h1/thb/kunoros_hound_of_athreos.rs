// Generated from the card store by `just card header`: notes go below the end marker.
//! Kunoros, Hound of Athreos {1}{W}{B}
//! Legendary Creature — Dog, 3/3
//!
//! Vigilance, menace, lifelink
//! Creature cards in graveyards can't enter the battlefield.
//! Players can't cast spells from graveyards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KunorosHoundOfAthreos
    .keywords(
        Keywords::LIFELINK
            .union(Keywords::MENACE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::EnterFromZone {
                objects: creature(),
                from: ZoneSet::GRAVEYARD,
            },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastFromZone {
                zones: ZoneSet::GRAVEYARD,
                spells: Filter::Any,
            },
            when: When::Never,
        }),
    ])
    .card();
