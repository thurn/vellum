// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Silencer {3}
//! Artifact Creature — Robot Assassin, 2/3
//!
//! Whenever a nontoken artifact creature you control deals combat damage to a player, that player
//! gets two poison counters. (A player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VirulentSilencer
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            nontoken(),
            Filter::Types(Types::ARTIFACT),
            creature(),
            yours(),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&add_player_counters(that_player(), CounterKind::Poison, 2))])
    .card();
