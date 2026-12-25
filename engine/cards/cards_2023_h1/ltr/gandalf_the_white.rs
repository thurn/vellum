// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf the White {3}{W}{W}
//! Legendary Creature — Avatar Wizard, 4/5
//!
//! Flash
//! You may cast legendary spells and artifact spells as though they had flash.
//! If a legendary permanent or an artifact entering or leaving the battlefield causes a triggered
//! ability of a permanent you control to trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_OR_ARTIFACT: Filter = Filter::AnyOf(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Types(Types::ARTIFACT),
]);

pub static CARD: CardDef = Printed::GandalfTheWhite
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(LEGENDARY_OR_ARTIFACT),
            when: When::AsInstant,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::PermanentEnteringOrLeaving(&LEGENDARY_OR_ARTIFACT),
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
