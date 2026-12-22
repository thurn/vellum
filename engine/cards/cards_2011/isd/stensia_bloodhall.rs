// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensia Bloodhall
//! Land
//!
//! {T}: Add {C}.
//! {3}{B}{R}, {T}: This land deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft 68752cda1842: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StensiaBloodhall
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}{B}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
