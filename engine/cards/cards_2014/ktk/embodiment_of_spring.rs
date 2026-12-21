// Generated from the card store by `just card header`: notes go below the end marker.
//! Embodiment of Spring {U}
//! Creature — Elemental, 0/3
//!
//! {1}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 63b24b99e9ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
