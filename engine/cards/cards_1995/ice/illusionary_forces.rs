// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Forces {3}{U}
//! Creature — Illusion, 4/4
//!
//! Flying
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (unread 86edc51e01f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryForces
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{U}")))])
    .card();
