// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparksmith {1}{R}
//! Creature — Goblin, 1/1
//!
//! {T}: This creature deals X damage to target creature and X damage to you, where X is the number
//! of Goblins on the battlefield.
// End of the generated card header.
// Provisional (unread 4b9629122e69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sparksmith
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
            },
            Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
            },
        ]))])
    .card();
