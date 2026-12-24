// Generated from the card store by `just card header`: notes go below the end marker.
//! Clock of Omens {4}
//! Artifact
//!
//! Tap two untapped artifacts you control: Untap target artifact.
// End of the generated card header.
// Provisional (unread 0a68a5c85bb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ClockOfOmens
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&Effect::Untap(target()))])
    .card();
