// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfire Infusion {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! {R}, Sacrifice enchanted creature: This Aura deals damage equal to the sacrificed creature's
//! power to each creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfireInfusion
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE_ENCHANTED])).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(creature())),
                amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
        ),
    ])
    .card();
