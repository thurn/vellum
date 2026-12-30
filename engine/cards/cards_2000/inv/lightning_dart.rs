// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Dart {1}{R}
//! Instant
//!
//! Lightning Dart deals 1 damage to target creature. If that creature is white or blue, Lightning
//! Dart deals 4 damage to it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LightningDart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(
                Objects::Target(SpecIx::new(0)),
                Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLUE)]),
            ),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
