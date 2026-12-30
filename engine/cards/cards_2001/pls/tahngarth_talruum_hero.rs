// Generated from the card store by `just card header`: notes go below the end marker.
//! Tahngarth, Talruum Hero {3}{R}{R}
//! Legendary Creature — Minotaur Warrior, 4/4
//!
//! Vigilance
//! {1}{R}, {T}: Tahngarth deals damage equal to its power to target creature. That creature deals
//! damage equal to its power to Tahngarth.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TahngarthTalruumHero
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Power(Objects::This),
                },
                damage_from(
                    target(),
                    &Recipients::Permanents(this()),
                    Amount::Power(target()),
                ),
            ])),
    ])
    .card();
