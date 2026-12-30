// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Crescendo {3}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! {R}, Sacrifice this enchantment: Destroy up to X target lands, where X is the number of verse
//! counters on this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumblingCrescendo
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::up_to_amount(
                &Amount::Counters(Objects::This, CounterKind::Verse),
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
