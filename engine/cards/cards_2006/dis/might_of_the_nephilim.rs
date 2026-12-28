// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Nephilim {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn for each of its colors.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWICE: Amount = Amount::Times(2, &Amount::ColorsOf(target()));

pub static CARD: CardDef = Printed::MightOfTheNephilim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&TWICE, &TWICE)],
            Duration::EndOfTurn,
        ))])
    .card();
