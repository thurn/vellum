// Generated from the card store by `just card header`: notes go below the end marker.
//! Safewright Quest {G/W}
//! Sorcery
//!
//! Search your library for a Forest or Plains card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 9445c59da2c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafewrightQuest
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Plains),
        ]),
        Found::RevealToHand,
    ))])
    .card();
