// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of the Ages {2}
//! Artifact
//!
//! {2}: Prevent the next 1 damage that would be dealt to you this turn.
// End of the generated card header.
// Phase draft 22b373359b77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldOfTheAges
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .effect(&prevent_next_damage(Recipients::Players(you()), 1))])
    .card();
