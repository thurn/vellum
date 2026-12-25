// Generated from the card store by `just card header`: notes go below the end marker.
//! Speed, Young Avenger {1}{R}
//! Legendary Creature — Mutant Hero, 2/2
//!
//! Haste
//! Whenever you cast a noncreature spell, you may pay {1}. When you do, target creature with haste
//! can't be blocked this turn except by creatures with haste.
// End of the generated card header.
// Provisional (unread a7537a1e735e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpeedYoungAvenger
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::HASTE),
                ]),
            ))
            .effect(&change_rule(
                &blocked_by(
                    target(),
                    BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::HASTE)),
                ),
                Duration::EndOfTurn,
            )),
    ])
    .card();
