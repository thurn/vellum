// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandermare {1}{G}{W}
//! Creature — Horse, 3/3
//!
//! Whenever you cast a creature spell that has an Adventure, put a +1/+1 counter on this creature.
//! (It doesn't need to have gone on the adventure first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADVENTURE_CREATURE_SPELL: Filter =
    Filter::All(&[creature(), Filter::HasAdventure]);

pub static CARD: CardDef = Printed::Wandermare
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, ADVENTURE_CREATURE_SPELL) },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
