// Generated from the card store by `just card header`: notes go below the end marker.
//! Stun Sniper {R}{W}
//! Creature — Human Archer, 1/1
//!
//! {1}, {T}: This creature deals 1 damage to target creature. Tap that creature.
// End of the generated card header.
// Provisional (unread 95a6d7600e1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StunSniper
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                Effect::Tap(target()),
            ]))],
    )
    .card();
