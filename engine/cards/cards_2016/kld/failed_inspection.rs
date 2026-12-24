// Generated from the card store by `just card header`: notes go below the end marker.
//! Failed Inspection {2}{U}{U}
//! Instant
//!
//! Counter target spell. Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread bbcfdef92aaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FailedInspection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            draw(you(), 1),
            discard(you(), 1),
        ]))])
    .card();
