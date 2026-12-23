// Generated from the card store by `just card header`: notes go below the end marker.
//! Jugan, the Rising Star {3}{G}{G}{G}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying
//! When Jugan dies, you may distribute five +1/+1 counters among any number of target creatures.
// End of the generated card header.
// Phase draft c0fd9c83e72d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuganTheRisingStar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature().range(0, 5))
        .effect(&may(you(), &distribute_counters(CounterKind::PlusOne, 5)))])
    .card();
