// Generated from the card store by `just card header`: notes go below the end marker.
//! Charge Through {G}
//! Instant
//!
//! Target creature gains trample until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft fd30a9546dad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargeThrough
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
