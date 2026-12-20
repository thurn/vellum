// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Subtraction {1}{U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Phase draft c05010af2a63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneSubtraction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            learn(),
        ]))])
    .card();
