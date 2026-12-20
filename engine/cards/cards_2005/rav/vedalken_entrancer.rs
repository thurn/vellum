// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Entrancer {3}{U}
//! Creature — Vedalken Wizard, 1/4
//!
//! {U}, {T}: Target player mills two cards.
// End of the generated card header.
// Phase draft 418fc57fb75b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenEntrancer
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2))],
    )
    .card();
