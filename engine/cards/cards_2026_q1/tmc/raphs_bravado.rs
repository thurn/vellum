// Generated from the card store by `just card header`: notes go below the end marker.
//! Raph's Bravado {1}{R}
//! Enchantment
//!
//! During your turn, attacking creatures get +1/+0.
// End of the generated card header.
// Provisional (unread ee1c651e970a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaphsBravado
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
