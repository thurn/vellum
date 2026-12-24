// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Grasp {4}{B}
//! Sorcery
//!
//! Target creature gets -5/-5 until end of turn.
// End of the generated card header.
// Provisional (unread 1ee2481a9309, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, -5)],
            Duration::EndOfTurn,
        ))])
    .card();
