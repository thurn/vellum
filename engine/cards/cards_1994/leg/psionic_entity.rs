// Generated from the card store by `just card header`: notes go below the end marker.
//! Psionic Entity {4}{U}
//! Creature — Illusion, 2/2
//!
//! {T}: This creature deals 2 damage to any target and 3 damage to itself.
// End of the generated card header.
// Provisional (unread 2289f5613d5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsionicEntity
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            Effect::DealDamage {
                to: Recipients::Permanents(this()),
                amount: Amount::Fixed(3),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
