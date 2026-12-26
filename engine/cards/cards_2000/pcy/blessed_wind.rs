// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Wind {7}{W}{W}
//! Sorcery
//!
//! Target player's life total becomes 20.
// End of the generated card header.
// Provisional (unread a2b1e8f19c66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedWind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&set_life(target_player(), Amount::Fixed(20)))])
    .card();
