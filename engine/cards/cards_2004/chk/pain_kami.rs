// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain Kami {2}{R}
//! Creature — Spirit, 2/2
//!
//! {X}{R}, Sacrifice this creature: It deals X damage to target creature.
// End of the generated card header.
// Provisional (unread 58c8b4b7923e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainKami
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
    ])
    .card();
