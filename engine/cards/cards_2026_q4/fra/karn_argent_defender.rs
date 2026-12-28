// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, Argent Defender {2}
//! Legendary Artifact Creature — Golem, 1/3
//!
//! Artifacts and creatures entering the battlefield don't cause abilities to trigger.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SILENT_ENTRIES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggers(Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ])),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::KarnArgentDefender
    .abilities(&[Ability::rule_change(&SILENT_ENTRIES)])
    .card();
