// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenging Huntbonder {3}{W}{W}
//! Creature — Human Warrior, 3/3
//!
//! Double strike
//! Whenever this creature attacks, put a double strike counter on another target attacking
//! creature.
// End of the generated card header.
// Provisional (unread 15408c43ec95, rulings, ui): `just set debt` says what is left to settle.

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
