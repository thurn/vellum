// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Cave
//! Land — Urza's Cave
//!
//! {T}: Add {C}.
//! {3}, {T}, Sacrifice this land: Search your library for a land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Phase draft 32f697c3355e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
