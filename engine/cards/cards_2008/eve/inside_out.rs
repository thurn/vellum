// Generated from the card store by `just card header`: notes go below the end marker.
//! Inside Out {1}{U/R}
//! Instant
//!
//! Switch target creature's power and toughness until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft c1b3bc0fa57a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsideOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::SwitchPt], Duration::EndOfTurn),
            draw(you(), 1),
        ]))])
    .card();
