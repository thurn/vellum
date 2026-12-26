// Generated from the card store by `just card header`: notes go below the end marker.
//! Bargain {2}{W}
//! Sorcery
//!
//! Target opponent draws a card.
//! You gain 7 life.
// End of the generated card header.
// Provisional (unread e2dd91ea3bc6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bargain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(target_player(), 1), gain_life(you(), 7)]))])
    .card();
