// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Wolf {1}{G}
//! Creature — Wolf, 2/1
//!
//! Creatures with power less than this creature's power can't block it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingWolf
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::LesserPower,
    ))])
    .card();
