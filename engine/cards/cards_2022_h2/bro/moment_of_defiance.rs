// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Defiance {2}{B}
//! Instant
//!
//! Target creature gets +2/+1 and gains lifelink until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 92f42b9b25ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfDefiance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 1),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
