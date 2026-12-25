// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Maze {G}
//! Enchantment
//!
//! Artifacts and lands enter tapped.
// End of the generated card header.
// Provisional (unread f30be8c11068, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootMaze
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(
        &Filter::Types(Types::ARTIFACT.union(Types::LAND)),
    ))])
    .card();
