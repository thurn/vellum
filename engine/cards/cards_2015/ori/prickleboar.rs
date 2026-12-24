// Generated from the card store by `just card header`: notes go below the end marker.
//! Prickleboar {4}{R}
//! Creature — Boar, 3/3
//!
//! During your turn, this creature gets +2/+0 and has first strike. (It deals combat damage before
//! creatures without first strike.)
// End of the generated card header.
// Provisional (unread 14c46c63d786, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Prickleboar
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
