// Generated from the card store by `just card header`: notes go below the end marker.
//! Charge Through {G}
//! Instant
//!
//! Target creature gains trample until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread fd30a9546dad, rulings, ui): `just set debt` says what is left to settle.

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
