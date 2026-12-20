// Generated from the card store by `just card header`: notes go below the end marker.
//! Cat Burglar {3}{B}
//! Creature — Kor Rogue Minion, 2/2
//!
//! {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 1ab2e7bea2e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatBurglar
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
