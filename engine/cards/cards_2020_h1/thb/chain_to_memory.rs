// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain to Memory {U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn. Scry 2.
// End of the generated card header.
// Provisional (unread ae5c7271026b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainToMemory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            scry(you(), 2),
        ]))])
    .card();
