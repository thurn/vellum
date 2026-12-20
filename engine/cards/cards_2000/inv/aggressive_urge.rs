// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggressive Urge {1}{G}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 8ebef8ac14ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AggressiveUrge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
