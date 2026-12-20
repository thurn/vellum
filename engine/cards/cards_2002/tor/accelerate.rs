// Generated from the card store by `just card header`: notes go below the end marker.
//! Accelerate {1}{R}
//! Instant
//!
//! Target creature gains haste until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft acf12ba7f1e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Accelerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
