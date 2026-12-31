// Generated from the card store by `just card header`: notes go below the end marker.
//! Sustaining Spirit {1}{W}
//! Creature — Angel Spirit, 0/3
//!
//! Cumulative upkeep {1}{W} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Damage that would reduce your life total to less than 1 reduces it to 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SustainingSpirit
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}{W}"))),
        Ability::replacing(&Replacement::damage_life_floor(1)),
    ])
    .card();
