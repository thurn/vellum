// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathforge Shaman {4}{R}
//! Creature — Ogre Shaman, 4/3
//!
//! Multikicker {R} (You may pay an additional {R} any number of times as you cast this spell.)
//! When this creature enters, it deals damage to target player or planeswalker equal to twice the
//! number of times it was kicked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathforgeShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: Amount::Times(2, &Amount::TimesKicked),
        })])
    .casting(&[CastingOption::Multikicker(mana("{R}"))])
    .card();
