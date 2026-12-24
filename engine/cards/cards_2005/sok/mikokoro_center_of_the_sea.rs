// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikokoro, Center of the Sea
//! Legendary Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Each player draws a card.
// End of the generated card header.
// Phase draft 258dfd79a648: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MikokoroCenterOfTheSea
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&draw(each_player(), 1)),
    ])
    .card();
