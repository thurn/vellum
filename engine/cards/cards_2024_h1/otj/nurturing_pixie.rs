// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurturing Pixie {W}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! When this creature enters, return up to one target non-Faerie, nonland permanent you control to
//! its owner's hand. If a permanent was returned this way, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NurturingPixie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Subtype(Subtype::Faerie)),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();
