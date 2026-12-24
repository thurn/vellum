// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Tranquil Light {W}
//! Legendary Enchantment — Shrine
//!
//! {5}{W}: Tap target creature. This ability costs {1} less to activate for each Shrine you
//! control.
// End of the generated card header.
// Provisional (unread 41c280a2e6d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumOfTranquilLight
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{W}")))
        .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Shrine),
            Filter::Whose(&Players::You),
        ]))))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
