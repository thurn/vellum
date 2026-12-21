// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of the Pack {4}{G}{G}
//! Sorcery
//!
//! Put two +1/+1 counters on each creature you control.
// End of the generated card header.
// Phase draft 6dd4f55bc6ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfThePack
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        2,
    ))])
    .card();
