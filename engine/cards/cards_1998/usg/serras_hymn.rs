// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Hymn {W}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! Sacrifice this enchantment: Prevent the next X damage that would be dealt this turn to any
//! number of targets, divided as you choose, where X is the number of verse counters on this
//! enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::SerrasHymn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .where_x()
            .target(&const { TargetSpec::any_target().range(0, u8::MAX) })
            .effect(&prevent_next_damage_divided(&Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::Counters(Objects::This, CounterKind::Verse)),
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
