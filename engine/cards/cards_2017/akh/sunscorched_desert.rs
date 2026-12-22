// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscorched Desert
//! Land — Desert
//!
//! When this land enters, it deals 1 damage to target player or planeswalker.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft bff2887f0fd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscorchedDesert
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
