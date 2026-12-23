// Generated from the card store by `just card header`: notes go below the end marker.
//! Bulette {3}{G}
//! Creature — Beast, 3/3
//!
//! At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Phase draft a267757715cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bulette
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
