// Generated from the card store by `just card header`: notes go below the end marker.
//! Snapping Voidcraw {1}{G}{U}
//! Creature — Eldrazi Turtle, 1/3
//!
//! Devoid (This card has no color.)
//! {T}: Add {C}{C}.
//! {3}{C}, {T}: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnappingVoidcraw
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
        Ability::activated(Cost::of(mana("{3}{C}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();
