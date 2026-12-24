// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Portal {6}
//! Artifact
//!
//! {6}, {T}: Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread d01c722670ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarPortal
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::Any,
            Found::ToHand,
        )),
    ])
    .card();
