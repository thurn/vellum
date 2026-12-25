// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrotechnics {4}{R}
//! Sorcery
//!
//! Pyrotechnics deals 4 damage divided as you choose among any number of targets.
// End of the generated card header.
// Provisional (unread 5f8971e11731, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyrotechnics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 4))
        .effect(&deal_divided(4))])
    .card();
