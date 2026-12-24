// Generated from the card store by `just card header`: notes go below the end marker.
//! Salt Road Packbeast {5}{W}
//! Creature — Beast, 4/3
//!
//! Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltRoadPackbeast
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(creature_you_control()),
        ))),
        when_enters(&draw(you(), 1)),
    ])
    .card();
