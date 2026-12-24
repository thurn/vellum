// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Ichor {1}{B}
//! Sorcery
//!
//! Target creature gets -4/-4 until end of turn. Proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 87b579833d49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownInIchor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            ),
            Effect::Proliferate,
        ]))])
    .card();
