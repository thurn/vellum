// Generated from the card store by `just card header`: notes go below the end marker.
//! Rix Maadi, Dungeon Palace
//! Land
//!
//! {T}: Add {C}.
//! {1}{B}{R}, {T}: Each player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread d085516ad05d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RixMaadiDungeonPalace
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{B}{R}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&discard(each_player(), 1)),
    ])
    .card();
