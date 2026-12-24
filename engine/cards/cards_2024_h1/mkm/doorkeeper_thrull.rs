// Generated from the card store by `just card header`: notes go below the end marker.
//! Doorkeeper Thrull {1}{W}
//! Creature — Thrull, 1/2
//!
//! Flash
//! Flying
//! Artifacts and creatures entering don't cause abilities to trigger.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifacts and creatures entering don't cause abilities to trigger."
static SILENT_ENTRIES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggers(Filter::Types(Types::ARTIFACT.union(Types::CREATURE))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DoorkeeperThrull
    .abilities(&[Ability::rule_change(&SILENT_ENTRIES)])
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .card();
