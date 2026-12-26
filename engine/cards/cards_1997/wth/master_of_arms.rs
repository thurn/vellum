// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Arms {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! First strike
//! {1}{W}: Tap target creature blocking this creature.
// End of the generated card header.
// Provisional (unread 2057a809f357, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfArms
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
