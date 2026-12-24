// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Distortion {2}{B}{B}
//! Creature — Wall, 1/3
//!
//! Defender (This creature can't attack.)
//! {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread a55527881062, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfDistortion
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
