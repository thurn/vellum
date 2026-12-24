// Generated from the card store by `just card header`: notes go below the end marker.
//! Oroku Saki, Shredder Rising {2}{B}
//! Legendary Creature — Human Ninja, 3/1
//!
//! Sneak {1}{B} (You may cast this spell for {1}{B} if you also return an unblocked attacker you
//! control to hand during the declare blockers step. He enters tapped and attacking.)
//! Whenever Oroku Saki deals combat damage to a player, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread 324ad15f0a5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrokuSakiShredderRising
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{B}"))])
    .card();
