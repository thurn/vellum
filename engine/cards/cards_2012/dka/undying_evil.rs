// Generated from the card store by `just card header`: notes go below the end marker.
//! Undying Evil {B}
//! Instant
//!
//! Target creature gains undying until end of turn. (When it dies, if it had no +1/+1 counters on
//! it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 94967f9e93cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndyingEvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::undying()])
    .card();
