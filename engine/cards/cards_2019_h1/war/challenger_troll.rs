// Generated from the card store by `just card header`: notes go below the end marker.
//! Challenger Troll {4}{G}
//! Creature — Troll, 6/5
//!
//! Each creature you control with power 4 or greater can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 5a8b4f5bf7ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChallengerTroll
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            power_at_least(4),
        ])),
        BlockedBy::AtMost(1),
    ))])
    .card();
