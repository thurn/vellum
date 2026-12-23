// Generated from the card store by `just card header`: notes go below the end marker.
//! Attuned Hunter {2}{G}
//! Creature — Human Ranger, 3/3
//!
//! Trample
//! Whenever one or more cards leave your graveyard during your turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttunedHunter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::leaves_graveyard(Players::You, Filter::Any).batched())
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
