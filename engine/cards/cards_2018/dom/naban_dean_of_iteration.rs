// Generated from the card store by `just card header`: notes go below the end marker.
//! Naban, Dean of Iteration {1}{U}
//! Legendary Creature — Human Wizard, 2/1
//!
//! If a Wizard you control entering causes a triggered ability of a permanent you control to
//! trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NabanDeanOfIteration
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
            cause: TriggerCause::PermanentEntering(&Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                yours(),
            ])),
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])
    .card();
