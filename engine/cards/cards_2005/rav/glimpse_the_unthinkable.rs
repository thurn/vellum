// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Unthinkable {U}{B}
//! Sorcery
//!
//! Target player mills ten cards.
// End of the generated card header.
// Provisional (unread 6efb8266f5b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseTheUnthinkable
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 10))])
    .card();
