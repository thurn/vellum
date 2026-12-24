// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar of Baghdad
//! Land
//!
//! {T}: Draw two cards, then discard three cards.
// End of the generated card header.
// Provisional (unread 8aac661a6317, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BazaarOfBaghdad
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 2), discard(you(), 3)]))
    ])
    .card();
