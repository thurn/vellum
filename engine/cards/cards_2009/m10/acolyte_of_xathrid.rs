// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte of Xathrid {B}
//! Creature — Human Cleric, 0/1
//!
//! {1}{B}, {T}: Target player loses 1 life.
// End of the generated card header.
// Phase draft 787aa201f93f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcolyteOfXathrid
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
    ])
    .card();
