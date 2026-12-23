// Generated from the card store by `just card header`: notes go below the end marker.
//! Reputable Merchant {2/W}{2/B}{2/G}
//! Creature — Human Citizen, 2/2
//!
//! When this creature enters or dies, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTER: Effect = add_counters(target(), CounterKind::PlusOne, 1);
static CREATURE_YOU_CONTROL: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
);

pub static CARD: CardDef = Printed::ReputableMerchant
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&CREATURE_YOU_CONTROL)
            .effect(&COUNTER),
        Ability::triggered(&Trigger::DIES)
            .target(&CREATURE_YOU_CONTROL)
            .effect(&COUNTER)
            .in_paragraph_before(),
    ])
    .card();
