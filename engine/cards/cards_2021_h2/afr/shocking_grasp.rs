// Generated from the card store by `just card header`: notes go below the end marker.
//! Shocking Grasp {1}{U}
//! Instant
//!
//! Target creature gets -2/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 5c75c26c99cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShockingGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
