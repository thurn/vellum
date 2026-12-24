// Generated from the card store by `just card header`: notes go below the end marker.
//! Embodiment of Spring {U}
//! Creature — Elemental, 0/3
//!
//! {1}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 63b24b99e9ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbodimentOfSpring
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
