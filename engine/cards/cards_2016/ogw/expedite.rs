// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedite {R}
//! Instant
//!
//! Target creature gains haste until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread a3b1b10a7eb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Expedite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
