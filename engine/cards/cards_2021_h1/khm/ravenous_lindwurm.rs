// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Lindwurm {4}{G}{G}
//! Creature — Wurm, 6/6
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread ac8bc11e0809, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousLindwurm
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
