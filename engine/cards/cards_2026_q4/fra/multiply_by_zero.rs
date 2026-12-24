// Generated from the card store by `just card header`: notes go below the end marker.
//! Multiply by Zero {1}{B}
//! Instant
//!
//! Target creature has base power and toughness 0/0 until end of turn.
// End of the generated card header.
// Provisional (unread a4cb8d1c3dc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultiplyByZero
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Fixed(0),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
