// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Razerunners {2}{R}{R}
//! Creature — Goblin Warrior, 3/4
//!
//! {1}{R}, Sacrifice a land: Put a +1/+1 counter on this creature.
//! At the beginning of your end step, you may have this creature deal damage equal to the number of
//! +1/+1 counters on it to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 134b8eac9a08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoblinRazerunners
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
                },
            )),
    ])
    .card();
