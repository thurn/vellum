// Generated from the card store by `just card header`: notes go below the end marker.
//! Roalesk, Apex Hybrid {2}{G}{G}{U}
//! Legendary Creature — Human Mutant, 4/5
//!
//! Flying, trample
//! When Roalesk enters, put two +1/+1 counters on another target creature you control.
//! When Roalesk dies, proliferate, then proliferate again. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there. Then do it again.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoaleskApexHybrid
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::triggered(&Trigger::DIES)
            .effect(&sequence(&[Effect::Proliferate, Effect::Proliferate])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
