// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuri, Wakandan Inventor {1}{U}
//! Legendary Creature — Human Artificer Hero, 2/1
//!
//! Artifact spells you cast cost {1} less to cast.
//! {1}, {T}: Target artifact you control becomes a copy of a second target artifact you control
//! until end of turn, except it isn't legendary. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuriWakandanInventor
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ARTIFACT),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                )
                .distinct(),
            ])
            .effect(&Effect::BecomeCopy {
                objects: target(),
                of: nth_target(1),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .wordings(&[Wording::of(1)
        .says_second_target()
        .refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
