// Generated from the card store by `just card header`: notes go below the end marker.
//! Axis of Mortality {4}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, you may have two target players exchange life totals.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxisOfMortality
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
            .effect(&may(you(), &Effect::ExchangeLifeBetween(target_player()))),
    ])
    .card();
