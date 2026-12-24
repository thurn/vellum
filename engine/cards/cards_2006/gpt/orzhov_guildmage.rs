// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Guildmage {W/B}{W/B}
//! Creature — Human Wizard, 2/2
//!
//! {2}{W}: Target player gains 1 life.
//! {2}{B}: Each player loses 1 life.
// End of the generated card header.
// Provisional (unread e4c09b3f0226, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::player())
            .effect(&gain_life(target_player(), 1)),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&lose_life(each_player(), 1)),
    ])
    .card();
