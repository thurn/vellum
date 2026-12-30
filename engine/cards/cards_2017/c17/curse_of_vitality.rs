// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Vitality {2}{W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player is attacked, you gain 2 life. Each opponent attacking that player does
//! the same.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::OPPONENTS_ATTACKING_THAT_PLAYER;

pub static CARD: CardDef = Printed::CurseOfVitality
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&sequence(&[
            gain_life(you(), 2),
            gain_life(OPPONENTS_ATTACKING_THAT_PLAYER, 2),
        ])),
    ])
    .card();
