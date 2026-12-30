// Generated from the card store by `just card header`: notes go below the end marker.
//! Colfenor, the Last Yew {3}{W}{B}{G}
//! Legendary Creature — Treefolk Shaman, 3/7
//!
//! Reach, vigilance
//! Whenever Colfenor or another creature you control dies, return up to one other target creature
//! card with lesser toughness from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Colfenor or another creature you control dies".
const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::ColfenorTheLastYew
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&DIES)
        .target(
            &TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
                Filter::stat(
                    Stat::Toughness,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::Toughness(Objects::TriggeredOn)),
                ),
            ]))
            .range(0, 1)
            .other_than_that(),
        )
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
