// Generated from the card store by `just card header`: notes go below the end marker.
//! Vent Sentinel {3}{R}
//! Creature — Elemental, 2/4
//!
//! Defender
//! {1}{R}, {T}: This creature deals damage to target player or planeswalker equal to the number of
//! creatures you control with defender.
// End of the generated card header.
// Provisional (unread bffd4f6e4fee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::VentSentinel
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .recipient_first()
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::DEFENDER),
                ]))),
            }),
    ])
    .card();
