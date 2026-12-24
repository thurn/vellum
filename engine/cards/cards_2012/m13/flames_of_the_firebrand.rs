// Generated from the card store by `just card header`: notes go below the end marker.
//! Flames of the Firebrand {2}{R}
//! Sorcery
//!
//! Flames of the Firebrand deals 3 damage divided as you choose among one, two, or three targets.
// End of the generated card header.
// Provisional (unread a216ad5e9c3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamesOfTheFirebrand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&deal_divided(3))])
    .card();
