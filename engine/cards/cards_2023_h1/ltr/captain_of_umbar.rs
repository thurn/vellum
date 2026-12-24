// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain of Umbar {2}{U}
//! Creature — Human Pirate, 2/3
//!
//! {1}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 5e700bbdb433, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainOfUmbar
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
