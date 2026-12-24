// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Blueprints {6}
//! Artifact
//!
//! Echo {6} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {T}: Draw a card.
// End of the generated card header.
// Provisional (unread 7b75eeec6cd4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasBlueprints
    .abilities(&[
        Ability::echo(mana("{6}")),
        Ability::activated(Cost::TAP).effect(&draw(you(), 1)),
    ])
    .card();
