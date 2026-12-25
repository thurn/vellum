// Generated from the card store by `just card header`: notes go below the end marker.
//! Yarok, the Desecrated {2}{B}{G}{U}
//! Legendary Creature — Elemental Horror, 3/5
//!
//! Deathtouch, lifelink
//! If a permanent entering causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
// End of the generated card header.
// Provisional (unread 89c73284864e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YarokTheDesecrated
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
            cause: TriggerCause::PermanentEntering(&Filter::Any),
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])
    .card();
