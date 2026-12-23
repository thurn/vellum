// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenging Huntbonder {3}{W}{W}
//! Creature — Human Warrior, 3/3
//!
//! Double strike
//! Whenever this creature attacks, put a double strike counter on another target attacking
//! creature.
// End of the generated card header.
// Phase draft 15408c43ec95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvengingHuntbonder
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::DoubleStrike, 1))])
    .card();
