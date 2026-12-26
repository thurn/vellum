// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathless Knight {1}{W}{B}
//! Creature — Spirit Knight, 2/2
//!
//! Flying, lifelink
//! Whenever this creature or another creature you control enters, if that creature entered from a
//! graveyard or you cast it from a graveyard, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BreathlessKnight
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard),
        Subject::ThisOr(creature_you_control()),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
