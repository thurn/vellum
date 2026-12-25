// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Entry {1}{R}
//! Sorcery
//!
//! Destroy up to one target artifact. Put a +1/+1 counter on up to one target creature.
// End of the generated card header.
// Provisional (unread 00e3c77b1e7c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveEntry
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            destroy(target()),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .card();
