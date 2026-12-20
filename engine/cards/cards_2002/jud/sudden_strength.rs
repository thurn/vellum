// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Strength {3}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft a69e979a1ced: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
