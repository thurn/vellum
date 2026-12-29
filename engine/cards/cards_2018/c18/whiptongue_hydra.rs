// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiptongue Hydra {5}{G}
//! Creature — Lizard Hydra, 4/4
//!
//! Reach
//! When this creature enters, destroy all creatures with flying. Put a +1/+1 counter on this
//! creature for each creature destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiptongueHydra
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::DestroyedThisWay,
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card();
