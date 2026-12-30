// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodlord {X}{3}{G}
//! Creature — Tyranid, 3/3
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Brood Telepathy — When this creature enters, distribute X +1/+1 counters among any number of
//! other target creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::Broodlord
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other()
                .range(0, u8::MAX),
            )
            .effect(&Effect::AddCounters {
                objects: Objects::Target(SpecIx::new(0)),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::X),
                },
            }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Brood Telepathy")])
    .card();
