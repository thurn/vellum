// Generated from the card store by `just card header`: notes go below the end marker.
//! Trap Essence {G}{U}{R}
//! Instant
//!
//! Counter target creature spell. Put two +1/+1 counters on up to one target creature.
// End of the generated card header.
// Provisional (unread d94151e522e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapEssence
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Spell, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            counter(target()),
            add_counters(nth_target(1), CounterKind::PlusOne, 2),
        ]))])
    .card();
