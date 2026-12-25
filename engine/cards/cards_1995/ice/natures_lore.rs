// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Lore {1}{G}
//! Sorcery
//!
//! Search your library for a Forest card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 9987229d9957, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesLore
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Subtype(Subtype::Forest),
        Found::ThatCardOntoBattlefield,
    ))])
    .card();
