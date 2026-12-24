// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Battlemaster {3}{G}{G}
//! Creature — Centaur Warrior, 3/3
//!
//! Heroic — Whenever you cast a spell that targets this creature, put three +1/+1 counters on this
//! creature.
// End of the generated card header.
// Phase draft 43a89a3d1be1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurBattlemaster
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 3)),
    ])
    .card();
