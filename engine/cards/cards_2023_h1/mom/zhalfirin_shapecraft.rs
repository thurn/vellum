// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Shapecraft {1}{U}
//! Instant
//!
//! Target creature has base power and toughness 4/3 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 106d0f1a1249: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhalfirinShapecraft
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(4),
                    &Amount::Fixed(3),
                )],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
