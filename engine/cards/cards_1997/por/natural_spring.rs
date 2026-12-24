// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Spring {3}{G}{G}
//! Sorcery
//!
//! Target player gains 8 life.
// End of the generated card header.
// Provisional (unread 8604b7c757a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalSpring
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&gain_life(target_player(), 8))])
    .card();
