// Generated from the card store by `just card header`: notes go below the end marker.
//! Square Up {1}{G/U}
//! Instant
//!
//! Target creature has base power and toughness 4/4 until end of turn.
// End of the generated card header.
// Provisional (unread 506836fd5f66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquareUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Fixed(4),
                &Amount::Fixed(4),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
