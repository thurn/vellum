// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmuring Volume {3}
//! Artifact — Book
//!
//! {T}: Add one mana of any color.
//! {2}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread abbcf826e49f, rulings, ui): `just set debt` says what is left to settle.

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
