// Generated from the card store by `just card header`: notes go below the end marker.
//! Puca's Mischief {3}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may exchange control of target nonland permanent you
//! control and target nonland permanent an opponent controls with equal or lesser mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PucasMischief
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[nonland(), yours()])),
                TargetSpec::permanent(Filter::All(&[
                    nonland(),
                    Filter::Whose(&Players::EachOpponent),
                ]))
                .with_mana_value_at_most_target(0),
            ])
            .effect(&may(you(), &exchange_control(target(), nth_target(1)))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
