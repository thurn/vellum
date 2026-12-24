// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensia Bloodhall
//! Land
//!
//! {T}: Add {C}.
//! {3}{B}{R}, {T}: This land deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 68752cda1842, rulings, ui): `just set debt` says what is left to settle.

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
