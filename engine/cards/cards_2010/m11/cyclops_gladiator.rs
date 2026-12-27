// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclops Gladiator {1}{R}{R}{R}
//! Creature — Cyclops Warrior, 4/4
//!
//! Whenever this creature attacks, you may have it deal damage equal to its power to target
//! creature defending player controls. If you do, that creature deals damage equal to its power to
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopsGladiator
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::DefendingPlayer),
        ])))
        .effect(&sequence(&[
            may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Power(this()),
                },
            ),
            if_then(
                Condition::Did,
                &damage_from(
                    target(),
                    &Recipients::Permanents(this()),
                    Amount::Power(target()),
                ),
            ),
        ]))])
    .card();
