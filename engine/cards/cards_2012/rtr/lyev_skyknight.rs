// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyev Skyknight {1}{W}{U}
//! Creature — Human Knight, 3/1
//!
//! Flying
//! When this creature enters, detain target nonland permanent an opponent controls. (Until your
//! next turn, that permanent can't attack or block and its activated abilities can't be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::LyevSkyknight
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(THEIRS))
        .effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Detain(target()),
        )))])
    .card();
