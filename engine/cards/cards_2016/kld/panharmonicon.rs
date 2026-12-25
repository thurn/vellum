// Generated from the card store by `just card header`: notes go below the end marker.
//! Panharmonicon {4}
//! Artifact
//!
//! If an artifact or creature entering causes a triggered ability of a permanent you control to
//! trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (unread 1ca9f53560ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Panharmonicon
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
            cause: TriggerCause::PermanentEntering(&Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            )),
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])
    .card();
