// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulcerate {B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn. You lose 3 life.
// End of the generated card header.
// Phase draft fa48f3a06b61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ulcerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            lose_life(you(), 3),
        ]))])
    .card();
