// Generated from the card store by `just card header`: notes go below the end marker.
//! Training Drone {3}
//! Artifact Creature — Drone, 4/4
//!
//! This creature can't attack or block unless it's equipped.
// End of the generated card header.
// Provisional (unread ac8de758cfca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrainingDrone
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Is(
        Objects::This,
        Filter::Equipped,
    )))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
