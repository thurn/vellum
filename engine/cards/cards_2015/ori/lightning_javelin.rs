// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Javelin {3}{R}
//! Sorcery
//!
//! Lightning Javelin deals 3 damage to any target. Scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 2b3ce950d281, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningJavelin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), scry(you(), 1)]))])
    .card();
