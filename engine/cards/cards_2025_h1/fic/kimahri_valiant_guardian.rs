// Generated from the card store by `just card header`: notes go below the end marker.
//! Kimahri, Valiant Guardian {2}{G}{U}
//! Legendary Creature — Cat Warrior, 3/3
//!
//! Vigilance
//! Ronso Rage — At the beginning of combat on your turn, put a +1/+1 counter on Kimahri and tap
//! target creature an opponent controls. Then you may have Kimahri become a copy of that creature,
//! except its name is Kimahri, Valiant Guardian and it has vigilance and this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KimahriValiantGuardian
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                Effect::Tap(target()),
                may(
                    you(),
                    &become_copy_except(this(), target(), ExceptIx::new(0)),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::StopThen])
        .refers(&[
            (1, Reference::Name),
            (2, Reference::That(ReferenceNoun::Creature)),
            (3, Reference::It),
            (4, Reference::Name),
            (5, Reference::It),
        ])])
    .flavor_words(&[FlavorWord::new(0, "Ronso Rage")])
    .excepts(&[CopyException(&[
        CopyChange::Name("Kimahri, Valiant Guardian"),
        CopyChange::AddKeywords(Keywords::VIGILANCE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                Effect::Tap(target()),
                may(
                    you(),
                    &become_copy_except(this(), target(), ExceptIx::new(0)),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
