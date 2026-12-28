// Generated from the card store by `just card header`: notes go below the end marker.
//! Budding Insurgent {2}{G}
//! Creature — Dryad Scout, 3/3
//!
//! Vigilance
//! Sacrifice this creature: Destroy target artifact or enchantment. If that permanent was a
//! legendary enchantment, draw a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuddingInsurgent
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ),
            &sequence(&[destroy(target()), draw(you(), 1)]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
