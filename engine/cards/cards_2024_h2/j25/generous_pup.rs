// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Pup {1}{W}
//! Creature — Dog, 2/2
//!
//! Vigilance
//! Whenever one or more +1/+1 counters are put on this creature, put a +1/+1 counter on each other
//! creature you control. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 7612324137ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenerousPup
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This).batched()
        },
    )
    .triggers_once_each_turn()
    .effect(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
