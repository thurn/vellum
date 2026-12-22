// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Tower Referee {2}
//! Artifact Creature — Construct, 2/1
//!
//! Whenever you cast a multicolored spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 1c68e4f91c72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageTowerReferee
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
