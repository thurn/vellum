// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Lit Raider {2}{R}
//! Creature — Spirit, 2/1
//!
//! {2}{R}, {T}: This creature deals 2 damage to target creature.
//! Channel — {3}{R}, Discard this card: It deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 8f8e6e4f4d61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostLitRaider
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
        Ability::channel(mana("{3}{R}"))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
