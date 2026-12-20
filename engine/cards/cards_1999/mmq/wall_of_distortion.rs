// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Distortion {2}{B}{B}
//! Creature — Wall, 1/3
//!
//! Defender (This creature can't attack.)
//! {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft a55527881062: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
