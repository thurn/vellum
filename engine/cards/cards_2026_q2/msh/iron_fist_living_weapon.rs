// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Fist, Living Weapon {2}{R}
//! Legendary Creature — Human Warrior Hero, 2/3
//!
//! Whenever you cast a spell that targets a creature you control, Iron Fist gains "{T}: Iron Fist
//! deals damage equal to his power to any other target" until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::IronFistLivingWeapon
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(permanents(creature_you_control())),
            only: false,
        },
    ))
    .effect(&modify(
        this(),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target().other())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::This),
        })])
    .card();
