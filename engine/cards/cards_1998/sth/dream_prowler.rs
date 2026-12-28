// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Prowler {2}{U}{U}
//! Creature — Illusion, 1/5
//!
//! This creature can't be blocked as long as it's attacking alone.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DreamProwler
    .abilities(&[Ability::rule_change(&UNBLOCKABLE).only_if(&Condition::AttackingAlone(this()))])
    .card();
