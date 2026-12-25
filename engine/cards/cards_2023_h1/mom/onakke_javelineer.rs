// Generated from the card store by `just card header`: notes go below the end marker.
//! Onakke Javelineer {4}{R}
//! Creature — Ogre Spirit, 5/4
//!
//! Reach
//! {T}: This creature deals 2 damage to target player or battle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnakkeJavelineer
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::BATTLE),
        ))
        .effect(&deal_damage_to_any_target(2))])
    .card();
