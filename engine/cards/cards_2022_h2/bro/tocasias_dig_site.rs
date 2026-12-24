// Generated from the card store by `just card header`: notes go below the end marker.
//! Tocasia's Dig Site
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread cb8bccc09777, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TocasiasDigSite
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
    ])
    .card();
