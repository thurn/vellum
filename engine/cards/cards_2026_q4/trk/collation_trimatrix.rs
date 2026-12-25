// Generated from the card store by `just card header`: notes go below the end marker.
//! Collation Trimatrix {B}
//! Artifact Creature — Borg, 1/1
//!
//! Tap three untapped artifact creatures you control: You draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread fe388c6f8730, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::CollationTrimatrix
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
