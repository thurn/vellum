// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Spy {R}
//! Creature — Orc Rogue, 1/1
//!
//! {T}: Look at the top three cards of target player's library.
// End of the generated card header.
// Provisional (unread 7b21f48dc236, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishSpy
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&look_at(you(), top_of_library(&target_player(), 3)))])
    .card();
