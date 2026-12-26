// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Fusillade {3}{R}
//! Sorcery
//!
//! Until end of turn, permanents you control gain "{T}: This permanent deals 1 damage to any
//! target."
// End of the generated card header.
// Provisional (unread a466b688f8bd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameFusillade
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Whose(&Players::You)),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
