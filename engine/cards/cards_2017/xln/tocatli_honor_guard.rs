// Generated from the card store by `just card header`: notes go below the end marker.
//! Tocatli Honor Guard {1}{W}
//! Creature — Human Soldier, 1/3
//!
//! Creatures entering don't cause abilities to trigger.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SILENT_ENTRIES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggers(Filter::Types(Types::CREATURE)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TocatliHonorGuard
    .abilities(&[Ability::rule_change(&SILENT_ENTRIES)])
    .card();
