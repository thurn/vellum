// Generated from the card store by `just card header`: notes go below the end marker.
//! The First Doctor {1}{W}{U}
//! Legendary Creature — Time Lord Doctor, 2/2
//!
//! When The First Doctor enters, search your library and/or graveyard for a card named TARDIS,
//! reveal it, and put it into your hand. If you search your library this way, shuffle.
//! Whenever you cast a spell with cascade, put a +1/+1 counter on target artifact or creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFirstDoctor
    .abilities(&[
        when_enters(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("TARDIS"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::HasCascade))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                creature(),
            ])))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::And, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
