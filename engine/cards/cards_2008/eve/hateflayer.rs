// Generated from the card store by `just card header`: notes go below the end marker.
//! Hateflayer {5}{R}{R}
//! Creature — Elemental, 5/5
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! {2}{R}, {Q}: This creature deals damage equal to its power to any target. ({Q} is the untap
//! symbol.)
// End of the generated card header.
// Provisional (unread 2d9e85a80adc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Hateflayer
    .keywords(Keywords::WITHER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
