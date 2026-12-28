// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo, Worldly Warrior {7}{W}
//! Legendary Creature — Mutant Ninja Turtle, 5/5
//!
//! Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
//! Double strike (This creature deals both first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeonardoWorldlyWarrior
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::affinity(&RuleChange::costs_less_for_each(
        &Amount::Count(&permanents(creature_you_control())),
    ))])
    .card();
