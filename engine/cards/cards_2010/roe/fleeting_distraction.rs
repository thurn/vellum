// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Distraction {U}
//! Instant
//!
//! Target creature gets -1/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread f5742a3c646c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingDistraction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
