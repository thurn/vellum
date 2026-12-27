// Generated from the card store by `just card header`: notes go below the end marker.
//! Duergar Hedge-Mage {2}{R/W}
//! Creature — Dwarf Shaman, 2/2
//!
//! When this creature enters, if you control two or more Mountains, you may destroy target
//! artifact.
//! When this creature enters, if you control two or more Plains, you may destroy target
//! enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuergarHedgeMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&may(you(), &destroy(target()))),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&may(you(), &destroy(target()))),
    ])
    .card();
