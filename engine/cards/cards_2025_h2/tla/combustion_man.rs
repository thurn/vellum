// Generated from the card store by `just card header`: notes go below the end marker.
//! Combustion Man {3}{R}{R}
//! Legendary Creature — Human Assassin, 4/6
//!
//! Whenever Combustion Man attacks, destroy target permanent unless its controller has Combustion
//! Man deal damage to them equal to his power.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombustionMan
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            may(
                controller_of(target()),
                &Effect::DealDamage {
                    to: Recipients::Players(controller_of(target())),
                    amount: Amount::Power(this()),
                },
            ),
            if_then(Condition::Not(&Condition::Did), &destroy(target())),
        ]))])
    .card();
