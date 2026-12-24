// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Souleater {3}
//! Artifact Creature — Phyrexian Cleric, 1/3
//!
//! {W/P}, {T}: Tap target creature. ({W/P} can be paid with either {W} or 2 life.)
// End of the generated card header.
// Phase draft 5b5bbdd6340b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingSouleater
    .abilities(&[
        Ability::activated(Cost::of(mana("{W/P}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
