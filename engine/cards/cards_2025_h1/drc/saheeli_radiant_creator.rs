// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, Radiant Creator {1}{G}{U}{R}
//! Legendary Creature — Human Artificer, 4/4
//!
//! Whenever you cast an Artificer or artifact spell, you get {E} (an energy counter).
//! At the beginning of combat on your turn, you may pay {E}{E}{E}. When you do, create a token
//! that's a copy of target permanent you control, except it's a 5/5 artifact creature in addition
//! to its other types and has haste. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaheeliRadiantCreator
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Artificer),
                Filter::Types(Types::ARTIFACT),
            ]),
        ))
        .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCounters(CounterKind::Energy, 3)],
                    ),
                ),
                reflexive(Condition::Did, 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                delay_with(3, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(5, 5),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
        CopyChange::AddKeywords(Keywords::HASTE),
    ])])
    .card();
