// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of the Triumvirate {5}{W}{U}
//! Creature — Archon, 4/5
//!
//! Flying
//! Whenever this creature attacks, detain up to two target nonland permanents your opponents
//! control. (Until your next turn, those permanents can't attack or block and their activated
//! abilities can't be activated.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::ArchonOfTheTriumvirate
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, THEIRS))
        .effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Detain(target()),
        )))])
    .card();
