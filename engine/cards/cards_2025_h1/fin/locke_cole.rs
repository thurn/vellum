// Generated from the card store by `just card header`: notes go below the end marker.
//! Locke Cole {1}{U}{B}
//! Legendary Creature — Human Rogue, 2/3
//!
//! Deathtouch, lifelink
//! Whenever Locke Cole deals combat damage to a player, draw a card, then discard a card.
// End of the generated card header.
// Phase draft c44d61c88c62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LockeCole
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
