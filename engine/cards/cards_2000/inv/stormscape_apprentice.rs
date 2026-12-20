// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormscape Apprentice {U}
//! Creature — Human Wizard, 1/1
//!
//! {W}, {T}: Tap target creature.
//! {B}, {T}: Target player loses 1 life.
// End of the generated card header.
// Phase draft 97d4d2f2535e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormscapeApprentice
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
    ])
    .card();
