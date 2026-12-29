// Generated from the card store by `just card header`: notes go below the end marker.
//! Tester of the Tangential {1}{U}
//! Creature — Djinn Wizard, 1/1
//!
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! At the beginning of combat on your turn, you may pay {X}. When you do, move X +1/+1 counters
//! from this creature onto another target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TesterOfTheTangential
    .abilities(&[
        Ability::increment(),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay(you(), mana("{X}")),
                reflexive_carrying(if_you_do(), 2, &Amount::ThatMany),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature().other())
            .effect(&Effect::Keyword(&move_paid_counters(
                this(),
                target(),
                CounterKind::PlusOne,
            ))),
    ])
    .card();
