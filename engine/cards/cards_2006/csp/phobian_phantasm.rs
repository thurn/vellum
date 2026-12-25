// Generated from the card store by `just card header`: notes go below the end marker.
//! Phobian Phantasm {1}{B}{B}
//! Creature — Illusion, 3/3
//!
//! Flying; fear (This creature can't be blocked except by artifact creatures and/or black
//! creatures.)
//! Cumulative upkeep {B} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (unread 343396172d9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhobianPhantasm
    .keywords(Keywords::FEAR.union(Keywords::FLYING))
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{B}")))])
    .card();
