// Generated from the card store by `just card header`: notes go below the end marker.
//! Conjured Currency {5}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may exchange control of this enchantment and target
//! permanent you neither own nor control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_MINE: Filter = Filter::All(&[
    Filter::Not(&Filter::Owned(&Players::You)),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::ConjuredCurrency
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::permanent(NOT_MINE))
            .effect(&may(you(), &exchange_control(this(), target()))),
    ])
    .card();
