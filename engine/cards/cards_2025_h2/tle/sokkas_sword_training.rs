// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka's Sword Training {1}{W}
//! Instant — Lesson
//!
//! Target creature gets +2/+2 until end of turn.
//! Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread eceb99a4be47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::SokkasSwordTraining
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &CLUE, 1),
        ]))])
    .card()
    .creating(&[&CLUE]);
