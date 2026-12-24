// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathartic Adept {U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Target player mills a card.
// End of the generated card header.
// Provisional (unread b89957b8cefc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharticAdept
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 1))])
    .card();
