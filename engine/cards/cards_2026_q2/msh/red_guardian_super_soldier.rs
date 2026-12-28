// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Guardian, Super-Soldier {2}{W}
//! Legendary Creature — Human Soldier Villain, 2/2
//!
//! Flash
//! When Red Guardian enters, destroy target creature an opponent controls that dealt damage this
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedGuardianSuperSoldier
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::DealtDamageAsSourceThisTurn,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
