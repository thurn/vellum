// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Nightbonder {U/B}{U/B}
//! Creature — Human Rogue, 2/2
//!
//! Flash
//! Spells with flash you cast cost {1} less to cast and can't be countered.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningNightbonder
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Keywords(Keywords::FLASH),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::All(&[Filter::Keywords(Keywords::FLASH), Filter::WasCast]),
            }),
            when: When::Never,
        }),
    ])
    .card();
