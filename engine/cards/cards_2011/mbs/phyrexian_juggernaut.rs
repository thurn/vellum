// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Juggernaut {6}
//! Artifact Creature — Phyrexian Juggernaut, 5/5
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread d21fd92398ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianJuggernaut
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
