// Generated from the card store by `just card header`: notes go below the end marker.
//! Powder Keg {2}
//! Artifact
//!
//! At the beginning of your upkeep, you may put a fuse counter on this artifact.
//! {T}, Sacrifice this artifact: Destroy each artifact and creature with mana value equal to the
//! number of fuse counters on this artifact.
// End of the generated card header.
// Provisional (unread c2a92af615b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowderKeg
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Fuse, 1))),
        Ability::activated(tap_and_sacrifice()).effect(&destroy(permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Fuse)),
            ),
        ])))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
