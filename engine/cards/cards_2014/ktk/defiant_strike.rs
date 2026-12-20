// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Strike {W}
//! Instant
//!
//! Target creature gets +1/+0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 640b6dcacc98: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
