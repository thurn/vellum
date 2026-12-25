// Generated from the card store by `just card header`: notes go below the end marker.
//! Matt Murdock, Justice Seeker {1}{W}
//! Legendary Creature — Human Advisor Hero, 2/2
//!
//! At the beginning of combat on your turn, you may pay {1}. When you do, put a +1/+1 counter on
//! target creature you control.
//! Each creature you control with a counter on it has ward {1}. (Whenever it becomes the target of
//! a spell or ability an opponent controls, counter it unless that player pays {1}.)
// End of the generated card header.
// Provisional (unread e2f1d3fb1c87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MattMurdockJusticeSeeker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[may_pay(you(), mana("{1}")), reflexive(Condition::Did, 1)]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
