// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Guildmage {U/B}{U/B}
//! Creature — Human Wizard, 2/2
//!
//! ({U/B} can be paid with either {U} or {B}.)
//! {3}{U}: Target player draws a card. Activate only as a sorcery.
//! {3}{B}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft d64737b1cf0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
