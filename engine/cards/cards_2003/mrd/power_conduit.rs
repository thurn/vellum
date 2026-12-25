// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Conduit {2}
//! Artifact
//!
//! {T}, Remove a counter from a permanent you control: Choose one —
//! • Put a charge counter on target artifact.
//! • Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 8c01aa142370, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, CostAction, Measure};

pub static CARD: CardDef = Printed::PowerConduit
    .abilities(&[Ability::activated_modal(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::RemoveCounter(None),
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]),
        &Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::Charge, 1),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
        ]),
    )])
    .card();
