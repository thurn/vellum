// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Radgull {1}{U}
//! Creature — Bird Mutant, 1/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player gets two rad counters if
//! they don't have any rad counters. Otherwise, proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingRadgull
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&if_else(
            Condition::Compare(
                Amount::PlayerCounters(that_player(), CounterKind::Rad),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &add_player_counters(that_player(), CounterKind::Rad, 2),
            &Effect::Proliferate,
        )),
    ])
    .card();
