// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Dagger {1}{U}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: This creature deals 1 damage to target player or planeswalker. You
//! draw a card."
// End of the generated card header.
// Provisional (unread bccd3e4c7d5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverDagger
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[
        Wording::of(1).says_you().joined(&[Join::Stop]),
        Wording::of_grant(0).says_you(),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[deal_damage_to_any_target(1), draw(you(), 1)]))])
    .card();
