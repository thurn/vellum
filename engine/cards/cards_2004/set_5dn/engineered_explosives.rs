// Generated from the card store by `just card header`: notes go below the end marker.
//! Engineered Explosives {X}
//! Artifact
//!
//! Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast
//! it.)
//! {2}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number
//! of charge counters on this artifact.
// End of the generated card header.
// Provisional (unread db2e6ddf059c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngineeredExplosives
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&destroy(
            permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Charge)),
                ),
            ])),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
