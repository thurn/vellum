// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomebound Lich {1}{U}{B}
//! Creature — Zombie Wizard, 1/3
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Whenever this creature enters or deals combat damage to a player, draw a card, then discard a
//! card.
// End of the generated card header.
// Provisional (unread 90da89b7cd6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = sequence(&[draw(you(), 1), discard(you(), 1)]);

pub static CARD: CardDef = Printed::TomeboundLich
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
