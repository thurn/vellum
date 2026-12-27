// Generated from the card store by `just card header`: notes go below the end marker.
//! Mossbridge Troll {5}{G}{G}
//! Creature — Troll, 5/5
//!
//! If this creature would be destroyed, regenerate it.
//! Tap any number of untapped creatures you control other than this creature with total power 10 or
//! greater: This creature gets +20/+20 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MossbridgeTroll
    .abilities(&[
        Ability::replacing(&Replacement::regenerates_if_destroyed()),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: creature_you_control(),
                other: true,
                measure: Measure::TotalPower(10),
            },
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(20, 20)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
