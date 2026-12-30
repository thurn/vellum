// Generated from the card store by `just card header`: notes go below the end marker.
//! Scandalmonger {3}{B}
//! Creature — Boar Monger, 3/3
//!
//! {2}: Target player discards a card. Any player may activate this ability but only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scandalmonger
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .as_a_sorcery()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .card();
