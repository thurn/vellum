// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Blueprints {6}
//! Artifact
//!
//! Echo {6} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {T}: Draw a card.
// End of the generated card header.
// Phase draft 7b75eeec6cd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasBlueprints
    .abilities(&[
        Ability::echo(mana("{6}")),
        Ability::activated(Cost::TAP).effect(&draw(you(), 1)),
    ])
    .card();
