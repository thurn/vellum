// Generated from the card store by `just card header`: notes go below the end marker.
//! Thryx, the Sudden Storm {3}{U}{U}
//! Legendary Creature — Elemental Giant, 4/5
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! Spells you cast with mana value 5 or greater cost {1} less to cast and can't be countered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXPENSIVE: Filter = mana_value_at_least(5);

pub static CARD: CardDef = Printed::ThryxTheSuddenStorm
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            EXPENSIVE,
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                // "Mana value 5 or greater" as the engine reads it of a spell that would be
                // countered: not 4 or less.
                filter: Filter::Not(&mana_value_at_most(4)),
            }),
            when: When::Never,
        }),
    ])
    .card();
