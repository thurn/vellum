// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man, Colony Commander {1}{G}{U}
//! Legendary Creature — Human Rogue Hero, 2/2
//!
//! Whenever Ant-Man attacks, you may pay {1}. When you do, put a +1/+1 counter on target creature.
//! Whenever you put a +1/+1 counter on a creature, create a 1/1 green Insect creature token. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ant-Man, Colony Commander
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::AntManColonyCommander
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::PlusOne),
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You)
            },
        )
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &INSECT, 1)),
    ])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
