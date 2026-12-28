// Generated from the card store by `just card header`: notes go below the end marker.
//! Graft Surgeon {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature dies, put its counters on up to one target creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraftSurgeon
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&put_counters_of(this(), target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
