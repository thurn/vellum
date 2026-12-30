// Generated from the card store by `just card header`: notes go below the end marker.
//! Volunteer Reserves {1}{W}
//! Creature — Human Soldier, 2/4
//!
//! Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are
//! blocked as a group. If any creatures with banding you control are blocking or being blocked by a
//! creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolunteerReserves
    .keywords(Keywords::BANDING)
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{1}")))])
    .card();
