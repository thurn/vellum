// Generated from the card store by `just card header`: notes go below the end marker.
//! Leader's Talent {1}{W}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever you attack, put a +1/+1 counter on target attacking creature.
//! {2}{W}: Level 2
//! Whenever a creature you control leaves the battlefield, if it had a counter on it, you gain 2
//! life.
//! {3}{W}: Level 3
//! Whenever you cast a spell, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LeadersTalent
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::level(2, Cost::mana(mana("{2}{W}"))),
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .at_class_level(2)
            .effect(&gain_life(you(), 2)),
        Ability::level(3, Cost::mana(mana("{3}{W}"))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .at_class_level(3)
            .effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            )),
    ])
    .wordings(&[Wording::of(2)
        .says_a_counter()
        .refers(&[(0, Reference::It)])])
    .card();
