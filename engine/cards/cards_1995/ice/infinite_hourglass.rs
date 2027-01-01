// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Hourglass {4}
//! Artifact
//!
//! At the beginning of your upkeep, put a time counter on this artifact.
//! All creatures get +1/+0 for each time counter on this artifact.
//! {3}: Remove a time counter from this artifact. Any player may activate this ability but only
//! during any upkeep step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::InfiniteHourglass
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Time, 1)),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::Types(Types::CREATURE)),
                condition: None,
                modifications: &[Modification::pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Time),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                )],
            }),
            Ability::activated(Cost::mana(mana("{3}")))
                .effect(&Effect::Counters(CounterEffect::RemoveCounters {
                    objects: this(),
                    kind: Some(CounterKind::Time),
                    count: Amount::Fixed(1),
                    up_to: false,
                }))
                .any_player()
                .only_if(&during(None, TurnPoint::Step(TurnStep::Upkeep))),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
