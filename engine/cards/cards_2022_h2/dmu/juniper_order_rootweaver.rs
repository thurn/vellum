// Generated from the card store by `just card header`: notes go below the end marker.
//! Juniper Order Rootweaver {1}{W}
//! Creature — Human Druid, 2/2
//!
//! Kicker {G} (You may pay an additional {G} as you cast this spell.)
//! When this creature enters, if it was kicked, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread b54a3a9dd0a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuniperOrderRootweaver
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
