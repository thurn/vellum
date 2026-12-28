// Generated from the card store by `just card header`: notes go below the end marker.
//! Yamabushi's Storm {1}{R}
//! Sorcery
//!
//! Yamabushi's Storm deals 1 damage to each creature. If a creature dealt damage this way would die
//! this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YamabushisStorm
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::Fixed(1),
        },
        exile_instead_if_dies_this_turn(those()),
    ]))])
    .card();
