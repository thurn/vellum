// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldfury Strider {4}{R}
//! Artifact Creature — Golem, 3/5
//!
//! Trample
//! Tap two untapped artifacts and/or creatures you control: Target creature gets +2/+0 until end of
//! turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GoldfuryStrider
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .as_a_sorcery()
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
