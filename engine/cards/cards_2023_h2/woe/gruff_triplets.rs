// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruff Triplets {3}{G}{G}{G}
//! Creature — Satyr Warrior, 3/3
//!
//! Trample
//! When this creature enters, if it isn't a token, create two tokens that are copies of it.
//! When this creature dies, put a number of +1/+1 counters equal to its power on each creature you
//! control named Gruff Triplets.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruffTriplets
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Not(&Condition::Token(this())))
            .effect(&create_copies_arriving(
                you(),
                this(),
                Amount::Fixed(2),
                None,
                &Arrival::NONE,
            )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::AddCounters {
            objects: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Named("Gruff Triplets"),
            ])),
            kind: CounterKind::PlusOne,
            count: Amount::Power(Objects::This),
        }),
    ])
    .card();
