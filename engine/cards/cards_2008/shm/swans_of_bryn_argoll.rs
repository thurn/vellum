// Generated from the card store by `just card header`: notes go below the end marker.
//! Swans of Bryn Argoll {2}{W/U}{W/U}
//! Creature — Bird Spirit, 4/3
//!
//! Flying
//! If a source would deal damage to this creature, prevent that damage. The source's controller
//! draws cards equal to the damage prevented this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwansOfBrynArgoll
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::prevents_damage_and_source_controller_draws(),
    )])
    .card();
