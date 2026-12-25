// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiger-Tribe Hunter {3}{R}{R}
//! Creature — Human Barbarian, 4/4
//!
//! Trample
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, you may sacrifice another creature. When you do, this creature deals
//! damage equal to the sacrificed creature's power to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigerTribeHunter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        pack_tactics(&sequence(&[
            may(you(), &sacrifice_another(you(), creature())),
            reflexive_carrying(Condition::Did, 1, &Amount::Power(Objects::Sacrificed)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature()))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
    ])
    .card();
