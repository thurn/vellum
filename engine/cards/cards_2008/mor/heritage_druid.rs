// Generated from the card store by `just card header`: notes go below the end marker.
//! Heritage Druid {G}
//! Creature — Elf Druid, 1/1
//!
//! Tap three untapped Elves you control: Add {G}{G}{G}.
// End of the generated card header.
// Provisional (unread 47ebb5c0389b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HeritageDruid
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
                other: false,
                measure: Measure::Count(3),
            },
        )]),
        ManaSet::of(ManaColor::Green, 3),
    )])
    .card();
