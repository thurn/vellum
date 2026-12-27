// Generated from the card store by `just card header`: notes go below the end marker.
//! Impelled Giant {4}{R}{R}
//! Creature — Giant Warrior, 3/3
//!
//! Trample
//! Tap an untapped red creature you control other than this creature: This creature gets +X/+0
//! until end of turn, where X is the power of the creature tapped this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ImpelledGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[creature(), Filter::Colors(Colors::RED)]),
            other: true,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&modify(
        this(),
        &[Modification::pt_by(
            &Amount::Power(Objects::Paid(CostAction::Tap)),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
        Duration::EndOfTurn,
    ))])
    .card();
