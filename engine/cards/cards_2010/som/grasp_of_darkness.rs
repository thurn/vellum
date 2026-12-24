// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasp of Darkness {B}{B}
//! Instant
//!
//! Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Provisional (unread 5970af121366, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspOfDarkness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        ))])
    .card();
