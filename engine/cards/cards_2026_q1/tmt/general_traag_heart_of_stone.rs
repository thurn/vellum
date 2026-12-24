// Generated from the card store by `just card header`: notes go below the end marker.
//! General Traag, Heart of Stone {3}{R}{R}
//! Legendary Artifact Creature — Elemental Soldier, 4/3
//!
//! Trample
//! When General Traag enters, you may sacrifice another artifact. When you do, General Traag deals
//! 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 6998a07be0b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeneralTraagHeartOfStone
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::ARTIFACT)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
