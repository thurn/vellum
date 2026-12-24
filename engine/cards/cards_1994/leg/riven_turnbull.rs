// Generated from the card store by `just card header`: notes go below the end marker.
//! Riven Turnbull {5}{U}{B}
//! Legendary Creature — Human Advisor, 5/7
//!
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread 1ad2d835ec29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RivenTurnbull
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
