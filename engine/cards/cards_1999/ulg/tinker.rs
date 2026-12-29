// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinker {2}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Search your library for an artifact card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tinker
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::ARTIFACT),
        Found::OntoBattlefield,
    ))])
    .card();
