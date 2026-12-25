// Generated from the card store by `just card header`: notes go below the end marker.
//! Novablast Wurm {3}{G}{G}{W}{W}
//! Creature — Wurm, 7/7
//!
//! Whenever this creature attacks, destroy all other creatures.
// End of the generated card header.
// Provisional (unread c70b8dcc2fbd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovablastWurm
    .abilities(&[whenever_attacks(&destroy(Objects::Other(&permanents(
        Filter::Types(Types::CREATURE),
    ))))])
    .card();
