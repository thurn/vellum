// Generated from the card store by `just card header`: notes go below the end marker.
//! Martial Law {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, detain target creature an opponent controls. (Until your next
//! turn, that creature can't attack or block and its activated abilities can't be activated.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::MartialLaw
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::permanent(THEIRS))
            .effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::Detain(target()),
            ))),
    ])
    .card();
