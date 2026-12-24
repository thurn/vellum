// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilfered Plans {1}{U}{B}
//! Sorcery
//!
//! Target player mills two cards. Draw two cards.
// End of the generated card header.
// Provisional (unread e8b17a8cc739, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilferedPlans
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 2), draw(you(), 2)]))])
    .card();
