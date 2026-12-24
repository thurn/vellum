// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbor Serpent {4}{U}{U}
//! Creature — Serpent, 5/5
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! This creature can't attack unless there are five or more Islands on the battlefield.
// End of the generated card header.
// Provisional (unread 2387b49e6fff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarborSerpent
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: None,
        },
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Island),
            Filter::InZone(Zone::Battlefield),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(5),
    )))])
    .card();
