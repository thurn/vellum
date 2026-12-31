// Generated from the card store by `just card header`: notes go below the end marker.
//! Unerring Sling {3}
//! Artifact
//!
//! {3}, {T}, Tap an untapped creature you control: This artifact deals damage equal to the tapped
//! creature's power to target attacking or blocking creature with flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::attacking_or_blocking;

pub static CARD: CardDef = Printed::UnerringSling
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: creature(),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ],
    ))
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        attacking_or_blocking(),
        Filter::Keywords(Keywords::FLYING),
    ])))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Power(Objects::Paid(CostAction::Tap)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
