// Generated from the card store by `just card header`: notes go below the end marker.
//! Geier Reach Sanitarium
//! Legendary Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Each player draws a card, then discards a card.
// End of the generated card header.
// Provisional (unread 5d6bc5037175, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeierReachSanitarium
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[
                draw(each_player(), 1),
                discard(each_player(), 1),
            ])),
    ])
    .card();
