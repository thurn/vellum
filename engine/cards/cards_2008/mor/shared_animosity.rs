// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Animosity {2}{R}
//! Enchantment
//!
//! Whenever a creature you control attacks, it gets +1/+0 until end of turn for each other
//! attacking creature that shares a creature type with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KIN: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    Filter::Attacking,
    Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
])));
pub static CARD: CardDef = Printed::SharedAnimosity
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(creature_you_control()),
            )
        },
    )
    .effect(&modify(
        that_card(),
        &[Modification::plus_pt_by(&KIN, &Amount::Fixed(0))],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
