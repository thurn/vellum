// Generated from the card store by `just card header`: notes go below the end marker.
//! Forked Lightning {3}{R}
//! Sorcery
//!
//! Forked Lightning deals 4 damage divided as you choose among one, two, or three target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForkedLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 3))
        .effect(&deal_divided(4))])
    .card();
