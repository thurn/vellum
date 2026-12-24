// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Fuel {4}{B}
//! Instant
//!
//! Target creature gets -6/-6 until end of turn. You gain 2 life.
// End of the generated card header.
// Provisional (unread 917077694d12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyphonFuel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-6, -6)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
