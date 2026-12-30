// Generated from the card store by `just card header`: notes go below the end marker.
//! Isperia's Skywatch {5}{U}
//! Creature — Vedalken Knight, 3/3
//!
//! Flying
//! When this creature enters, detain target creature an opponent controls. (Until your next turn,
//! that creature can't attack or block and its activated abilities can't be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::IsperiasSkywatch
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(THEIRS))
        .effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Detain(target()),
        )))])
    .card();
