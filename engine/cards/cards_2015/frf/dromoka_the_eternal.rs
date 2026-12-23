// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka, the Eternal {3}{G}{W}
//! Legendary Creature — Dragon, 5/5
//!
//! Flying
//! Whenever a Dragon you control attacks, bolster 2. (Choose a creature with the least toughness
//! among creatures you control and put two +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 1c945acc4fa4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DromokaTheEternal
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&bolster(2))])
    .card();
