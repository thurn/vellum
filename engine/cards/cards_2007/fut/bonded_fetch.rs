// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonded Fetch {2}{U}
//! Creature — Homunculus, 0/2
//!
//! Defender, haste
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 8d1694965340, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondedFetch
    .keywords(Keywords::DEFENDER.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
    ])
    .card();
