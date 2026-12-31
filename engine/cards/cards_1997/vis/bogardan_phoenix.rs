// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Phoenix {2}{R}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying
//! When this creature dies, exile it if it had a death counter on it. Otherwise, return it to the
//! battlefield under your control and put a death counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&if_else(
        Condition::Is(Objects::TriggeredOn, with_counter(CounterKind::Death)),
        &exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        &sequence(&[
            put_onto_battlefield(&onto_battlefield_under(
                Objects::TriggeredOnIn(Zone::Graveyard),
                you(),
            )),
            add_counters(those(), CounterKind::Death, 1),
        ]),
    ))])
    .card();
