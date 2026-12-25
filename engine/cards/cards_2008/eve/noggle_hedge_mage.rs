// Generated from the card store by `just card header`: notes go below the end marker.
//! Noggle Hedge-Mage {2}{U/R}
//! Creature — Noggle Wizard, 2/2
//!
//! When this creature enters, if you control two or more Islands, you may tap two target
//! permanents.
//! When this creature enters, if you control two or more Mountains, you may have this creature deal
//! 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread eca34d34e3d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoggleHedgeMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any))
            .effect(&may(you(), &Effect::Tap(target()))),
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
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&may(you(), &deal_damage_to_any_target(2))),
    ])
    .card();
