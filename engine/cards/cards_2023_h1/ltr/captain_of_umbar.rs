// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain of Umbar {2}{U}
//! Creature — Human Pirate, 2/3
//!
//! {1}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 5e700bbdb433: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainOfUmbar
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
