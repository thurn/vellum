// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunrise Cavalier {1}{R}{W}
//! Creature — Human Knight, 3/3
//!
//! Trample, haste
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, put a +1/+1 counter on target creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunriseCavalier
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
