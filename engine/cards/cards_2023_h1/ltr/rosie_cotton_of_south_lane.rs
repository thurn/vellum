// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosie Cotton of South Lane {2}{W}
//! Legendary Creature — Halfling Peasant, 1/1
//!
//! When Rosie Cotton enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Whenever you create a token, put a +1/+1 counter on target creature you control other than Rosie
//! Cotton.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

const CREATES_TOKEN: Trigger = Trigger::creates_token(Players::You, Filter::Any);
const OTHER_CREATURE_YOU_CONTROL: TargetSpec =
    TargetSpec::permanent(creature_you_control()).other();

pub static CARD: CardDef = Printed::RosieCottonOfSouthLane
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&CREATES_TOKEN)
            .target(&OTHER_CREATURE_YOU_CONTROL)
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&FOOD]);
