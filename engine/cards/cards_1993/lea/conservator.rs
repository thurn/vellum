// Generated from the card store by `just card header`: notes go below the end marker.
//! Conservator {4}
//! Artifact
//!
//! {3}, {T}: Prevent the next 2 damage that would be dealt to you this turn.
// End of the generated card header.
// Phase draft 86f4b3e26911: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Conservator
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .effect(&prevent_next_damage(Recipients::Players(you()), 2))],
    )
    .card();
