// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesa Lynx {1}{W}
//! Creature — Cat, 2/1
//!
//! During turns other than yours, this creature gets +0/+2.
// End of the generated card header.
// Provisional (unread e4b933d99a8e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesaLynx
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Not(&Condition::TurnOf(Players::You))),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
