// Generated from the card store by `just card header`: notes go below the end marker.
//! Sugar Rush {1}{B}
//! Instant
//!
//! Target creature gets +3/+0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft a022734f2f7f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SugarRush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
