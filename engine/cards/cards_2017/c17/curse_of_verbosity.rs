// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Verbosity {2}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player is attacked, you draw a card. Each opponent attacking that player does
//! the same.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::OPPONENTS_ATTACKING_THAT_PLAYER;

pub static CARD: CardDef = Printed::CurseOfVerbosity
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&sequence(&[
            draw(you(), 1),
            draw(OPPONENTS_ATTACKING_THAT_PLAYER, 1),
        ])),
    ])
    .card();
