// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent Brontodon {5}{G}{W}
//! Creature — Dinosaur, 4/6
//!
//! Each creature you control assigns combat damage equal to its toughness rather than its power.
// End of the generated card header.
// Provisional (unread 55d4bde7b0be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelligerentBrontodon
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        },
        Assigns::Toughness,
    ))])
    .card();
