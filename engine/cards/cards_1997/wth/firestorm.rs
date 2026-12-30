// Generated from the card store by `just card header`: notes go below the end marker.
//! Firestorm {R}
//! Instant
//!
//! As an additional cost to cast this spell, discard X cards.
//! Firestorm deals X damage to each of X targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Firestorm
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::PermanentOrPlayer,
            Filter::Types(
                Types::CREATURE
                    .union(Types::PLANESWALKER)
                    .union(Types::BATTLE),
            ),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
