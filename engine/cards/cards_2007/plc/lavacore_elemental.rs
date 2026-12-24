// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavacore Elemental {2}{R}
//! Creature — Elemental, 5/3
//!
//! Vanishing 1 (This creature enters with a time counter on it. At the beginning of your upkeep,
//! remove a time counter from it. When the last is removed, sacrifice it.)
//! Whenever a creature you control deals combat damage to a player, put a time counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 3791af990aff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::LavacoreElemental
    .abilities(&[
        Ability::vanishing(1),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(this(), CounterKind::Time, 1)),
    ])
    .card();
