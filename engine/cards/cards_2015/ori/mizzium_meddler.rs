// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzium Meddler {2}{U}
//! Creature — Vedalken Wizard, 1/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, you may change a target of target spell or ability to this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MizziumMeddler
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::spell_or_ability())
        .effect(&may(
            you(),
            &Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeOneTo(Objects::This),
            }),
        ))])
    .card();
