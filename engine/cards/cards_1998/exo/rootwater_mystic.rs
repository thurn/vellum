// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Mystic {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {1}{U}: Look at the top card of target player's library.
// End of the generated card header.
// Provisional (unread 70fa3cf3a8c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterMystic
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::player())
        .effect(&look_at(you(), top_of_library(&target_player(), 1)))])
    .card();
