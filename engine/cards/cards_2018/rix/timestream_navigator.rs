// Generated from the card store by `just card header`: notes go below the end marker.
//! Timestream Navigator {1}{U}
//! Creature — Human Pirate Wizard, 1/1
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! {2}{U}{U}, {T}, Put this creature on the bottom of its owner's library: Take an extra turn after
//! this one. Activate only if you have the city's blessing.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimestreamNavigator
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}{U}"),
        &[CostPart::TAP, CostPart::BOTTOM],
    ))
    .only_if(&Condition::Holds(
        Players::You,
        PlayerDesignation::CitysBlessing,
    ))
    .effect(&extra_turn(you()))])
    .card();
