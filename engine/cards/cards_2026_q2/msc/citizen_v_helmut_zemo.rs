// Generated from the card store by `just card header`: notes go below the end marker.
//! Citizen V, Helmut Zemo {2}{B}
//! Legendary Creature — Human Noble Villain, 2/2
//!
//! Lifelink
//! Whenever you gain life, put a +1/+1 counter on each Villain you control.
// End of the generated card header.
// Phase draft 09d4783315ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitizenVHelmutZemo
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
