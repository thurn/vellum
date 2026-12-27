// Generated from the card store by `just card header`: notes go below the end marker.
//! Servant of the Scale {G}
//! Creature — Human Soldier, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature dies, put X +1/+1 counters on target creature you control, where X is the
//! number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ServantOfTheScale
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card();
