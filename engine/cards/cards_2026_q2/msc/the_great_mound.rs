// Generated from the card store by `just card header`: notes go below the end marker.
//! The Great Mound
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}: Create a tapped Vibranium token. (It's an artifact with indestructible and "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
//! {6}, {T}: Draw a card.
// End of the generated card header.
// Provisional (unread eecc11a91399, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::VIBRANIUM;

pub static CARD: CardDef =
    Printed::TheGreatMound
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
                .effect(&create_tapped_tokens(you(), &VIBRANIUM, 1)),
            Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
        ])
        .card()
        .creating(&[&VIBRANIUM]);
