// Generated from the card store by `just card header`: notes go below the end marker.
//! Leap {U}
//! Instant
//!
//! Target creature gains flying until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 90b911671dc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
