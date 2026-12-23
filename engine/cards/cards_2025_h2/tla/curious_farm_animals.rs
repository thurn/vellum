// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Farm Animals {W}
//! Creature — Boar Elk Bird Ox, 1/1
//!
//! When this creature dies, you gain 3 life.
//! {2}, Sacrifice this creature: Destroy up to one target artifact or enchantment.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuriousFarmAnimals
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            ))
            .effect(&destroy(target())),
    ])
    .card();
