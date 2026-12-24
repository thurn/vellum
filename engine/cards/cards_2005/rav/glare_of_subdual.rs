// Generated from the card store by `just card header`: notes go below the end marker.
//! Glare of Subdual {2}{G}{W}
//! Enchantment
//!
//! Tap an untapped creature you control: Tap target artifact or creature.
// End of the generated card header.
// Provisional (unread a3053b1ead3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GlareOfSubdual
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]),
    ))
    .effect(&Effect::Tap(target()))])
    .card();
