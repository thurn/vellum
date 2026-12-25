// Generated from the card store by `just card header`: notes go below the end marker.
//! Telethopter {4}
//! Artifact Creature — Thopter, 3/1
//!
//! Tap an untapped creature you control: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 9e5da1f2a9d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::Telethopter
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
