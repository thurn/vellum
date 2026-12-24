// Generated from the card store by `just card header`: notes go below the end marker.
//! Reduce to Ashes {4}{R}
//! Sorcery
//!
//! Reduce to Ashes deals 5 damage to target creature. If that creature would die this turn, exile
//! it instead.
// End of the generated card header.
// Provisional (unread f149e68743f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReduceToAshes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
