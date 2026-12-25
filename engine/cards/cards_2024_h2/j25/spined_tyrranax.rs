// Generated from the card store by `just card header`: notes go below the end marker.
//! Spined Tyrranax {4}{G}
//! Creature — Dinosaur Beast, 5/5
//!
//! At the beginning of combat on your turn, you may pay {2}{G}. When you do, put a +1/+1 counter on
//! target creature. That creature gains trample until end of turn. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread b8673fa77620, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinedTyrranax
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[may_pay(you(), mana("{2}{G}")), reflexive(Condition::Did, 1)]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
