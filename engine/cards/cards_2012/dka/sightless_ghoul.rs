// Generated from the card store by `just card header`: notes go below the end marker.
//! Sightless Ghoul {3}{B}
//! Creature — Zombie Soldier, 2/2
//!
//! This creature can't block.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 4e2ed0470bc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SightlessGhoul
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::undying(),
    ])
    .card();
