// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Shade {1}{B}{R}
//! Creature — Shade, 1/1
//!
//! {B}: This creature gets +1/+1 until end of turn.
//! {R}, Sacrifice this creature: It deals damage equal to its power to target creature.
// End of the generated card header.
// Provisional (unread 4ce80e4966cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderShade
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
