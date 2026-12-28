// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Reversal {1}{W}
//! Instant
//!
//! You gain 3 life for each creature attacking you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AttackingPlayer(&Players::You),
])));
pub static CARD: CardDef = Printed::BlessedReversal
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(3, &ATTACKERS),
    })])
    .card();
