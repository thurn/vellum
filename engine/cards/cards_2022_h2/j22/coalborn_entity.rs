// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalborn Entity {4}{R}
//! Creature — Elemental, 4/4
//!
//! {2}{R}: This creature deals 1 damage to target creature token, player, or planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOKEN_OR_PLANESWALKER: Filter = Filter::AnyOf(&[
    Filter::All(&[creature(), Filter::Token]),
    Filter::Types(Types::PLANESWALKER),
]);

pub static CARD: CardDef = Printed::CoalbornEntity
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            TOKEN_OR_PLANESWALKER,
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
