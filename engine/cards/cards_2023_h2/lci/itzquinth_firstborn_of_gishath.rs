// Generated from the card store by `just card header`: notes go below the end marker.
//! Itzquinth, Firstborn of Gishath {R}{G}
//! Legendary Creature — Dinosaur, 2/3
//!
//! Haste
//! When Itzquinth enters, you may pay {2}. When you do, target Dinosaur you control deals damage
//! equal to its power to another target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ItzquinthFirstbornOfGishath
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[Filter::Subtype(Subtype::Dinosaur), yours()])),
                TargetSpec::permanent(creature()).distinct(),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            })),
    ])
    .card();
