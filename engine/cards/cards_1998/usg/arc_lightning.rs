// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Lightning {2}{R}
//! Sorcery
//!
//! Arc Lightning deals 3 damage divided as you choose among one, two, or three targets.
// End of the generated card header.
// Provisional (unread 67dc64bd0717, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&deal_divided(3))])
    .card();
