// Generated from the card store by `just card header`: notes go below the end marker.
//! Firestorm Hellkite {4}{U}{R}
//! Creature — Dragon, 6/6
//!
//! Flying, trample
//! Cumulative upkeep {U}{R} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (unread 9e7b443474ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirestormHellkite
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{U}{R}")))])
    .card();
