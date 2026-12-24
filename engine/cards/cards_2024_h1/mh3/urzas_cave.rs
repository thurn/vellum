// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Cave
//! Land — Urza's Cave
//!
//! {T}: Add {C}.
//! {3}, {T}, Sacrifice this land: Search your library for a land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 32f697c3355e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasCave
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::Types(Types::LAND),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ])
    .card();
