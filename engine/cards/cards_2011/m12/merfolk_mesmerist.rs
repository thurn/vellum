// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Mesmerist {1}{U}
//! Creature — Merfolk Wizard, 1/2
//!
//! {U}, {T}: Target player mills two cards.
// End of the generated card header.
// Phase draft d589c39018a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkMesmerist
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2))],
    )
    .card();
