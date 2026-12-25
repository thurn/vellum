// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferropede {3}
//! Artifact Creature — Insect, 1/1
//!
//! This creature can't be blocked.
//! Whenever this creature deals combat damage to a player, you may remove a counter from target
//! permanent.
// End of the generated card header.
// Provisional (unread f5d22c509a0b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ferropede
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&may(you(), &remove_any_counters(target(), 1))),
    ])
    .card();
