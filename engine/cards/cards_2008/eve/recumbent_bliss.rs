// Generated from the card store by `just card header`: notes go below the end marker.
//! Recumbent Bliss {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! At the beginning of your upkeep, you may gain 1 life.
// End of the generated card header.
// Provisional (unread 781dcbe251d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecumbentBliss
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
