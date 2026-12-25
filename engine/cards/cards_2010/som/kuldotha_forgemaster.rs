// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuldotha Forgemaster {5}
//! Artifact Creature — Construct, 3/5
//!
//! {T}, Sacrifice three artifacts: Search your library for an artifact card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 231a1f4c9fe4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KuldothaForgemaster
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 3),
    ]))
    .effect(&search(
        you(),
        Filter::Types(Types::ARTIFACT),
        Found::OntoBattlefield,
    ))])
    .card();
