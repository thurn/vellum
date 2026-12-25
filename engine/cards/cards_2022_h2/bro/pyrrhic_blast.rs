// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrrhic Blast {3}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Pyrrhic Blast deals damage equal to the sacrificed creature's power to any target. Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PyrrhicBlast
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
