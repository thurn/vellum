// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Drake {G}
//! Creature — Drake, 2/1
//!
//! Flying, haste
//! Echo {1}{G}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread d22526ead058, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiDrake
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::echo(mana("{1}{G}{G}"))])
    .card();
