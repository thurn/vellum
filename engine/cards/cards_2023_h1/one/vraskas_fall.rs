// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Fall {2}{B}
//! Instant
//!
//! Each opponent sacrifices a creature or planeswalker of their choice and gets a poison counter.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature or planeswalker".
const CREATURE_OR_PLANESWALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = Printed::VraskasFall
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_opponent(), CREATURE_OR_PLANESWALKER, 1),
        add_player_counters(each_opponent(), CounterKind::Poison, 1),
    ]))])
    .card();
