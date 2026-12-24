// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Guildmage {U/B}{U/B}
//! Creature — Human Wizard, 2/2
//!
//! ({U/B} can be paid with either {U} or {B}.)
//! {3}{U}: Target player draws a card. Activate only as a sorcery.
//! {3}{B}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread d64737b1cf0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
        Ability::activated(Cost::mana(mana("{3}{B}")))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
