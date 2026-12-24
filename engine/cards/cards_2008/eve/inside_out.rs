// Generated from the card store by `just card header`: notes go below the end marker.
//! Inside Out {1}{U/R}
//! Instant
//!
//! Switch target creature's power and toughness until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread c1b3bc0fa57a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsideOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::SwitchPt], Duration::EndOfTurn),
            draw(you(), 1),
        ]))])
    .card();
