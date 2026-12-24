// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Strike {W}
//! Instant
//!
//! Target creature gets +1/+0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 640b6dcacc98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
