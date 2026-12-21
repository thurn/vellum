// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolate Lighthouse
//! Land
//!
//! {T}: Add {C}.
//! {1}{U}{R}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft f4c5f6c09dc3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesolateLighthouse
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{U}{R}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
