// Generated from the card store by `just card header`: notes go below the end marker.
//! Locke Cole {1}{U}{B}
//! Legendary Creature — Human Rogue, 2/3
//!
//! Deathtouch, lifelink
//! Whenever Locke Cole deals combat damage to a player, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread c44d61c88c62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LockeCole
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
