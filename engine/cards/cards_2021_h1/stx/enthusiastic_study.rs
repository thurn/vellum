// Generated from the card store by `just card header`: notes go below the end marker.
//! Enthusiastic Study {2}{R}
//! Instant
//!
//! Target creature gets +3/+1 and gains trample until end of turn.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Phase draft 6be18c1719aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnthusiasticStudy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(3, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            learn(),
        ]))])
    .card();
