// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmuring Volume {3}
//! Artifact — Book
//!
//! {T}: Add one mana of any color.
//! {2}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft abbcf826e49f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurmuringVolume
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
