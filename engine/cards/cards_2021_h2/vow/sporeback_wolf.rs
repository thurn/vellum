// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporeback Wolf {1}{G}
//! Creature — Wolf, 2/2
//!
//! During your turn, this creature gets +0/+2.
// End of the generated card header.
// Provisional (unread 1011645afdd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SporebackWolf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
