// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyrider Patrol {2}{G}{U}
//! Creature — Elf Scout, 2/3
//!
//! Flying
//! At the beginning of combat on your turn, you may pay {G}{U}. When you do, put a +1/+1 counter on
//! another target creature you control, and that creature gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyriderPatrol
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[may_pay(you(), mana("{G}{U}")), reflexive(Condition::Did, 1)]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop, Join::And])
            .refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).joined(&[Join::Stop, Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
