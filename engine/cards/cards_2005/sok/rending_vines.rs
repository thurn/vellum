// Generated from the card store by `just card header`: notes go below the end marker.
//! Rending Vines {1}{G}{G}
//! Instant — Arcane
//!
//! Destroy target artifact or enchantment if its mana value is less than or equal to the number of
//! cards in your hand.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RendingVines
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::Count(&hand_of(&Players::You))),
                    ),
                ),
                &destroy(target()),
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
