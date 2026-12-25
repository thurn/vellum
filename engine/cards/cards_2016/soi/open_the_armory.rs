// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Armory {1}{W}
//! Sorcery
//!
//! Search your library for an Aura or Equipment card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 5f060f95074f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenTheArmory
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
        ]),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
