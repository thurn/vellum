// Generated from the card store by `just card header`: notes go below the end marker.
//! Depressurize {1}{B}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn. Then if that creature's power is 0 or less,
//! destroy it.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Depressurize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Power(target()),
                    Comparison::AtMost,
                    Amount::Fixed(0),
                ),
                &destroy(target()),
            ),
        ]))])
    .card();
