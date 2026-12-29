// Generated from the card store by `just card header`: notes go below the end marker.
//! Valgavoth, Harrower of Souls {2}{B}{R}
//! Legendary Creature — Elder Demon, 4/4
//!
//! Flying
//! Ward—Pay 2 life.
//! Whenever an opponent loses life for the first time during each of their turns, put a +1/+1
//! counter on Valgavoth and draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValgavothHarrowerOfSouls
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(2)])),
        Ability::triggered(&Trigger::loses_life(each_opponent()))
            .first_time_each_turn()
            .triggers_while(&Condition::TurnOf(Players::ThatPlayer))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
