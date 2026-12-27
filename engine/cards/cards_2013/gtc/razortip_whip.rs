// Generated from the card store by `just card header`: notes go below the end marker.
//! Razortip Whip {2}
//! Artifact
//!
//! {1}, {T}: This artifact deals 1 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread 2faf937184a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazortipWhip
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
