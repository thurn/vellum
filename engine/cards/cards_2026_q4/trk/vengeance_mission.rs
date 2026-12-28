// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeance Mission {2}{B}
//! Enchantment
//!
//! Whenever a creature dies, put a quest counter on this enchantment. Target opponent loses 1 life.
//! That player loses 2 life instead if there are seven or more quest counters on this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANY_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::VengeanceMission
    .abilities(&[
        Ability::triggered(&ANY_DIES)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 1),
            if_else(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Quest),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
                &lose_life(target_player(), 2),
                &lose_life(target_player(), 1),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
