// Generated from the card store by `just card header`: notes go below the end marker.
//! Finneas, Ace Archer {G}{W}
//! Legendary Creature — Rabbit Archer, 2/2
//!
//! Reach, vigilance
//! Whenever Finneas attacks, put a +1/+1 counter on each other creature you control that's a token
//! or a Rabbit. Then if creatures you control have total power 10 or greater, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOKENS_OR_RABBITS: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::AnyOf(&[Filter::Token, Filter::Subtype(Subtype::Rabbit)]),
]));

pub static CARD: CardDef = Printed::FinneasAceArcher
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        add_counters(Objects::Other(&TOKENS_OR_RABBITS), CounterKind::PlusOne, 1),
        if_then(
            Condition::Compare(
                Amount::Power(permanents(creature_you_control())),
                Comparison::AtLeast,
                Amount::Fixed(10),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();
