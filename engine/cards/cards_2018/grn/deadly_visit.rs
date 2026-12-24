// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Visit {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread a5161fbad988, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyVisit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), surveil(you(), 2)]))])
    .card();
