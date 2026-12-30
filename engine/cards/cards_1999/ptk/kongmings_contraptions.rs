// Generated from the card store by `just card header`: notes go below the end marker.
//! Kongming's Contraptions {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! {T}: This creature deals 2 damage to target attacking creature. Activate only during the declare
//! attackers step and only if you've been attacked this step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KongmingsContraptions
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::All(&[
            during(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
            Condition::BeenAttackedThisStep(Players::You),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
