// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrak Dragonclaw {2}{G}{U}{R}
//! Legendary Creature — Human Warrior, 6/6
//!
//! Flash
//! This spell can't be countered.
//! Creature spells you control can't be countered.
//! Other creatures you control have trample.
// End of the generated card header.
// Phase draft 1ad448621fc6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurrakDragonclaw
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Types(Types::CREATURE),
            }),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
