// Generated from the card store by `just card header`: notes go below the end marker.
//! Glenn, the Voice of Calm {1}{W}{U}
//! Legendary Creature — Human Advisor, 1/3
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! Whenever Glenn deals combat damage to a player, draw cards equal to his power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlennTheVoiceOfCalm
    .keywords(Keywords::SKULK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Power(Objects::This),
        }),
    ])
    .card();
