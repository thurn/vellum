// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull from Tomorrow {X}{U}{U}
//! Instant
//!
//! Draw X cards, then discard a card.
// End of the generated card header.
// Provisional (unread fd21214009dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullFromTomorrow
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        discard(you(), 1),
    ]))])
    .card();
