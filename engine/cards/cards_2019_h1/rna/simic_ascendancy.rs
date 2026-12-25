// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Ascendancy {G}{U}
//! Enchantment
//!
//! {1}{G}{U}: Put a +1/+1 counter on target creature you control.
//! Whenever one or more +1/+1 counters are put on a creature you control, put that many growth
//! counters on this enchantment.
//! At the beginning of your upkeep, if this enchantment has twenty or more growth counters on it,
//! you win the game.
// End of the generated card header.
// Provisional (unread 2a1b85fe1399, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::SimicAscendancy
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Growth,
            count: Amount::Carried,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Growth),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ))
            .effect(&win_game(you())),
    ])
    .card();
