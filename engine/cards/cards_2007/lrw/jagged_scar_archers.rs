// Generated from the card store by `just card header`: notes go below the end marker.
//! Jagged-Scar Archers {1}{G}{G}
//! Creature — Elf Archer, */*
//!
//! Jagged-Scar Archers's power and toughness are each equal to the number of Elves you control.
//! {T}: This creature deals damage equal to its power to target creature with flying.
// End of the generated card header.
// Provisional (unread 3c7895f30c08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaggedScarArchers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
