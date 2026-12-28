// Generated from the card store by `just card header`: notes go below the end marker.
//! Puca's Covenant {2}{G}
//! Enchantment
//!
//! Whenever a creature you control with a counter on it dies, you may return another target
//! permanent card with mana value less than or equal to the number of counters on that creature
//! from your graveyard to your hand. Do this only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a creature you control with a counter on it dies".
const COUNTERED_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[creature(), yours(), with_any_counter()])),
);

pub static CARD: CardDef = Printed::PucasCovenant
    .abilities(&[Ability::triggered(&COUNTERED_CREATURE_DIES)
        .target(
            &TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                yours(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::AllCounters(&Objects::TriggeredOn)),
                ),
            ]))
            .other_than_that(),
        )
        .effect(&may(you(), &return_to_hand(target())))
        .do_only_once_each_turn()])
    .card();
