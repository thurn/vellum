// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnathosaur {4}{R}{R}
//! Creature — Dinosaur, 5/4
//!
//! Sacrifice an artifact: This creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 4ce9b9f56080, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gnathosaur
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
