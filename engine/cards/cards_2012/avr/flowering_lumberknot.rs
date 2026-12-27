// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowering Lumberknot {3}{G}
//! Creature — Treefolk, 5/5
//!
//! This creature can't attack or block unless it's paired with a creature with soulbond.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloweringLumberknot
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::PairedWithSoulbond(
        Objects::This,
    )))])
    .card();
