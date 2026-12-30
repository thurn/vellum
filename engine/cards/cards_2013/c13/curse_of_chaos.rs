// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Chaos {2}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a player attacks enchanted player with one or more creatures, that attacking player may
//! discard a card. If the player does, they draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfChaos
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&sequence(&[
            may(ATTACKING_PLAYER, &discard(ATTACKING_PLAYER, 1)),
            if_then(if_you_do(), &draw(ATTACKING_PLAYER, 1)),
        ])),
    ])
    .card();
