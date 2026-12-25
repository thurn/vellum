// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Bridge {6}
//! Legendary Artifact
//!
//! {8}, {T}: Search your library for a permanent card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread e808263a99a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarBridge
    .abilities(&[
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::Types(Types::PERMANENT),
            Found::OntoBattlefield,
        )),
    ])
    .card();
