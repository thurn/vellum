// Generated from the card store by `just card header`: notes go below the end marker.
//! Primo, the Unbounded {X}{G}{G}{U}
//! Legendary Creature — Fractal Wolf, 0/0
//!
//! Trample
//! Primo enters with twice X +1/+1 counters on it.
//! Whenever one or more creatures you control with base power 0 deal combat damage to a player,
//! create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal
//! to the damage dealt.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::PrimoTheUnbounded
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &Amount::X),
        )),
        // Counters leave the base power at 0. The number is the damage those creatures dealt
        // that player together, and damage any other creature dealt at the same time is not in it.
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[creature(), yours(), base_power_is(0)]),
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ])),
    ])
    .card()
    .creating(&[&FRACTAL]);
