// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Maneuver {1}{R}
//! Instant
//!
//! Target creature gets +3/+1 until end of turn.
//! Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Phase draft 12afcff27957: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::CunningManeuver
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 1)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &CLUE, 1),
        ]))])
    .card()
    .creating(&[&CLUE]);
