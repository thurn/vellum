// Generated from the card store by `just card header`: notes go below the end marker.
//! Bewilder {2}{U}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft ce6e30a78991: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bewilder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
