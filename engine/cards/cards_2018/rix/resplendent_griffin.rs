// Generated from the card store by `just card header`: notes go below the end marker.
//! Resplendent Griffin {1}{W}{U}
//! Creature — Griffin, 2/2
//!
//! Flying
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Whenever this creature attacks, if you have the city's blessing, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 26c6b9c8dd90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResplendentGriffin
    .keywords(Keywords::ASCEND.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
