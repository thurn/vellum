// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildsize {2}{G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 3f85a56ce8a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wildsize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
