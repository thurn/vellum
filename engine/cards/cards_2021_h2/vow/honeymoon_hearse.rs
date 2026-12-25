// Generated from the card store by `just card header`: notes go below the end marker.
//! Honeymoon Hearse {2}{R}
//! Artifact — Vehicle, 5/5
//!
//! Trample
//! Tap two untapped creatures you control: This Vehicle becomes an artifact creature until end of
//! turn.
// End of the generated card header.
// Provisional (unread e0dea02a3eb1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HoneymoonHearse
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .effect(&modify(
        this(),
        &[Modification::AddTypes(
            Types::ARTIFACT.union(Types::CREATURE),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
