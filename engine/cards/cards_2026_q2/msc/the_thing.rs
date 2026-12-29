// Generated from the card store by `just card header`: notes go below the end marker.
//! The Thing {5}{G}
//! Legendary Creature — Human Hero, 5/5
//!
//! Trample
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put four
//! +1/+1 counters on The Thing.
//! Whenever The Thing attacks, you may pay {R}{G}{W}{U}. When you do, double the number of each
//! kind of counter on any number of target permanents you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheThing
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 4)),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay(you(), mana("{R}{G}{W}{U}")),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(yours()).range(0, u8::MAX))
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card();
