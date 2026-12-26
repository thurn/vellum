// Generated from the card store by `just card header`: notes go below the end marker.
//! Dormant Grove {3}{G}
//! Enchantment
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
//! Then if that creature has toughness 6 or greater, transform this enchantment.
//!
//! Gnarled Grovestrider
//! Creature — Treefolk, 3/6
//!
//! Vigilance
//! Other creatures you control have vigilance.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::DormantGrove,
    PrintedShape::DormantGrove,
    &[
        Printed::DormantGrove
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::BeginningOfCombat,
                Players::You,
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::Is(Objects::Target(SpecIx::new(0)), toughness_at_least(6)),
                    &transform(this()),
                ),
            ]))])
            .wordings(&[Wording::of(0)
                .joined(&[Join::StopThen])
                .refers(&[(0, Reference::That(ReferenceNoun::Creature))])]),
        Printed::GnarledGrovestrider
            .keywords(Keywords::VIGILANCE)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
            })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
