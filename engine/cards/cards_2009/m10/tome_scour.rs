// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Scour {U}
//! Sorcery
//!
//! Target player mills five cards.
// End of the generated card header.
// Provisional (unread 16cdd7ef0d3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeScour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 5))])
    .card();
