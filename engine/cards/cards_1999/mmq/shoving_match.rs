// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoving Match {2}{U}
//! Instant
//!
//! Until end of turn, all creatures gain "{T}: Tap target creature."
// End of the generated card header.
// Provisional (unread 4f15e8e9e86f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShovingMatch
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
