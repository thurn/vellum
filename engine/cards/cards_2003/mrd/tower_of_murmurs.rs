// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Murmurs {4}
//! Artifact
//!
//! {8}, {T}: Target player mills eight cards.
// End of the generated card header.
// Phase draft f38e27ff1bc2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfMurmurs
    .abilities(
        &[Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 8))],
    )
    .card();
