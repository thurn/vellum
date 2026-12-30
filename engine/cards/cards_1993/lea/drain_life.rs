// Generated from the card store by `just card header`: notes go below the end marker.
//! Drain Life {X}{1}{B}
//! Sorcery
//!
//! Spend only black mana on X.
//! Drain Life deals X damage to any target. You gain life equal to the damage dealt, but not more
//! life than the player's life total before the damage was dealt, the planeswalker's loyalty before
//! the damage was dealt, or the creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

// What the target's player, planeswalker or creature had before the damage. Only the one that the
// target is adds anything but 0.
const HAD_BEFORE: &Amount = &Amount::Sum(
    &Amount::Life(Players::Target(SpecIx::new(0))),
    &Amount::Sum(
        &Amount::Toughness(Objects::Target(SpecIx::new(0))),
        &Amount::Sum(
            &Amount::Counters(Objects::Target(SpecIx::new(0)), CounterKind::Loyalty),
            // A battle has no such cap, so it saves far more than can be dealt to it.
            &Amount::Times(
                255,
                &Amount::Counters(Objects::Target(SpecIx::new(0)), CounterKind::Defense),
            ),
        ),
    ),
);

pub static CARD: CardDef = Printed::DrainLife
    .additional_cost(&[CostPart::SpendOnlyOnX(ManaColor::Black)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&with_saved_count(
            HAD_BEFORE,
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
                // The lesser of the damage dealt and what was saved: what was dealt less what it
                // was dealt over that.
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Difference(
                        &Amount::ThatMany,
                        &Amount::Difference(&Amount::ThatMany, &Amount::Carried),
                    ),
                },
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
