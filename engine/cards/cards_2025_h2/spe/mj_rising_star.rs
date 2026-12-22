// Generated from the card store by `just card header`: notes go below the end marker.
//! MJ, Rising Star {2}{W}
//! Legendary Creature — Human Performer, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Whenever you gain life, put a +1/+1 counter on MJ.
// End of the generated card header.
// Phase draft 7e5ada39e8bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MjRisingStar
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
