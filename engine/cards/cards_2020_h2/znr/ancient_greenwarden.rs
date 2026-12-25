// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Greenwarden {4}{G}{G}
//! Creature — Elemental, 5/7
//!
//! Reach (This creature can block creatures with flying.)
//! You may play lands from your graveyard.
//! If a land entering causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
// End of the generated card header.
// Provisional (unread 5fe324000e90, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientGreenwarden
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::PermanentEntering(&Filter::Types(Types::LAND)),
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
