// Generated from the card store by `just card header`: notes go below the end marker.
//! Vashta Nerada {2}{B}
//! Creature — Alien Horror, 1/1
//!
//! Indestructible
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Morbid — At the beginning of each end step, if a creature died this turn, put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Provisional (unread 7a00e1e71dfe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VashtaNerada
    .keywords(Keywords::INDESTRUCTIBLE.union(Keywords::SHADOW))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
