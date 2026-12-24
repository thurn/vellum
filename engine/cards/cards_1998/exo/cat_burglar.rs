// Generated from the card store by `just card header`: notes go below the end marker.
//! Cat Burglar {3}{B}
//! Creature — Kor Rogue Minion, 2/2
//!
//! {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 1ab2e7bea2e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatBurglar
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
