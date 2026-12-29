// Generated from the card store by `just card header`: notes go below the end marker.
//! Felix Five-Boots {2}{B}{G}{U}
//! Legendary Creature — Ooze Rogue, 5/4
//!
//! Menace, ward {2}
//! If a creature you control dealing combat damage to a player causes a triggered ability of a
//! permanent you control to trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelixFiveBoots
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(yours()),
                cause: TriggerCause::YourCreatureHitsPlayer,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
