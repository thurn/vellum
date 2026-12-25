// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildwood Geist {4}{G}
//! Creature — Spirit, 3/3
//!
//! During your turn, this creature gets +2/+2.
// End of the generated card header.
// Provisional (unread c46be9b0d7b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildwoodGeist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
