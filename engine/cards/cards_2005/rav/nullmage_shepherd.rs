// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullmage Shepherd {3}{G}
//! Creature — Elf Shaman, 2/4
//!
//! Tap four untapped creatures you control: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 599eb56bb18a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::NullmageShepherd
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(4),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
