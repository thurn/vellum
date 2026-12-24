// Generated from the card store by `just card header`: notes go below the end marker.
//! Befuddle {2}{U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 53c06872fd72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Befuddle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
