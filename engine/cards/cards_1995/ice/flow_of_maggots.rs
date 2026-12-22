// Generated from the card store by `just card header`: notes go below the end marker.
//! Flow of Maggots {2}{B}
//! Creature — Insect, 2/2
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! This creature can't be blocked by non-Wall creatures.
// End of the generated card header.
// Phase draft 011774fe94a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowOfMaggots
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Not(&Filter::Subtype(Subtype::Wall))),
        )),
    ])
    .card();
