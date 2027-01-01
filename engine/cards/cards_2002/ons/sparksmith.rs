// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparksmith {1}{R}
//! Creature — Goblin, 1/1
//!
//! {T}: This creature deals X damage to target creature and X damage to you, where X is the number
//! of Goblins on the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sparksmith
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (
                    Recipients::Permanents(target()),
                    Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
                ),
                (
                    Recipients::Players(you()),
                    Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
                ),
            ],
        }))])
    .card();
