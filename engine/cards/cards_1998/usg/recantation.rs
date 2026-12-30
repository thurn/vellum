// Generated from the card store by `just card header`: notes go below the end marker.
//! Recantation {3}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! {U}, Sacrifice this enchantment: Return up to X target permanents to their owners' hands, where
//! X is the number of verse counters on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recantation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::up_to_amount(
                &Amount::Counters(Objects::This, CounterKind::Verse),
                TargetKind::Permanent,
                Filter::Any,
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
