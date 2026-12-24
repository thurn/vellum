// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Skirmisher {2}{W}
//! Creature — Human Soldier, 3/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, you may tap target creature.
// End of the generated card header.
// Provisional (unread 32a41df4d50f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteSkirmisher
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
    ])
    .card();
