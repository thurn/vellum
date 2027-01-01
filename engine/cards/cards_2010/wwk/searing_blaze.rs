// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Blaze {R}{R}
//! Instant
//!
//! Searing Blaze deals 1 damage to target player or planeswalker and 1 damage to target creature
//! that player or that planeswalker's controller controls.
//! Landfall — If you had a land enter the battlefield under your control this turn, Searing Blaze
//! deals 3 damage to that player or planeswalker and 3 damage to that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SearingBlaze
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ),
            TargetSpec::creature().controlled_with_target(0),
        ])
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::target(SpecIx::new(0)), Amount::Fixed(3)),
                    (Recipients::Permanents(nth_target(1)), Amount::Fixed(3)),
                ],
            }),
            &Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::target(SpecIx::new(0)), Amount::Fixed(1)),
                    (Recipients::Permanents(nth_target(1)), Amount::Fixed(1)),
                ],
            }),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Landfall")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
