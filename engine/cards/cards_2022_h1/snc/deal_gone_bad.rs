// Generated from the card store by `just card header`: notes go below the end marker.
//! Deal Gone Bad {3}{B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn. Target player mills three cards. (They put the top
//! three cards of their library into their graveyard.)
// End of the generated card header.
// Phase draft f97aa5aa3962: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DealGoneBad
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::player()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            mill(nth_target_player(1), 3),
        ]))])
    .card();
