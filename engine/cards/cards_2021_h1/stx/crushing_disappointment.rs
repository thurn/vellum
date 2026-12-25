// Generated from the card store by `just card header`: notes go below the end marker.
//! Crushing Disappointment {3}{B}
//! Instant
//!
//! Each player loses 2 life. You draw two cards.
// End of the generated card header.
// Provisional (unread 90d10aad9233, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushingDisappointment
    .abilities(&[Ability::spell()
        .says_you()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[lose_life(each_player(), 2), draw(you(), 2)]))])
    .card();
