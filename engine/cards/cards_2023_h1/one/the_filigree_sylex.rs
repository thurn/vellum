// Generated from the card store by `just card header`: notes go below the end marker.
//! The Filigree Sylex {2}
//! Legendary Artifact
//!
//! {T}: Put an oil counter on The Filigree Sylex.
//! {T}, Sacrifice The Filigree Sylex: Destroy each nonland permanent with mana value equal to the
//! number of oil counters on The Filigree Sylex.
//! {T}, Remove ten oil counters from among permanents you control and sacrifice The Filigree Sylex:
//! It deals 10 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFiligreeSylex
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Oil, 1)),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&destroy(permanents(Filter::All(&[
            nonland(),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Oil)),
            ),
        ])))),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[
                CostPart::TAP,
                CostPart::remove_counters_among(CounterKind::Oil, 10, Filter::Any),
                CostPart::SACRIFICE,
            ],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(10)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
