// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge Devil {R}
//! Creature — Devil, 1/1
//!
//! When this creature enters, it deals 1 damage to target creature and 1 damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgeDevil
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Permanents(target()), Amount::Fixed(1)),
                (Recipients::Players(you()), Amount::Fixed(1)),
            ],
        }))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
