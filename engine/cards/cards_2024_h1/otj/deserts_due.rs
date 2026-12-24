// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert's Due {1}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn. It gets an additional -1/-1 until end of turn for
//! each Desert you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each Desert you control".
const DESERTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Desert),
    yours(),
])));

pub static CARD: CardDef = Printed::DesertsDue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::minus_pt_by(&DESERTS, &DESERTS)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
