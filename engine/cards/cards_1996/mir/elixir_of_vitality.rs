// Generated from the card store by `just card header`: notes go below the end marker.
//! Elixir of Vitality {4}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}, Sacrifice this artifact: You gain 4 life.
//! {8}, {T}, Sacrifice this artifact: You gain 8 life.
// End of the generated card header.
// Phase draft 05f9905b2902: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElixirOfVitality
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&gain_life(you(), 4)),
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 8)),
    ])
    .card();
