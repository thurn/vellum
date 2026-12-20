// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathartic Adept {U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Target player mills a card.
// End of the generated card header.
// Phase draft b89957b8cefc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharticAdept
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 1))])
    .card();
