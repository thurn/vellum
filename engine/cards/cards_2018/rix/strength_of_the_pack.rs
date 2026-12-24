// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of the Pack {4}{G}{G}
//! Sorcery
//!
//! Put two +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (unread 6dd4f55bc6ad, rulings, ui): `just set debt` says what is left to settle.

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
