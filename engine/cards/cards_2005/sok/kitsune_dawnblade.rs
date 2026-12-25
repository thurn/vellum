// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Dawnblade {4}{W}
//! Creature — Fox Samurai, 2/3
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! When this creature enters, you may tap target creature.
// End of the generated card header.
// Provisional (unread 4139c1523ab4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsuneDawnblade
    .abilities(&[
        Ability::bushido(1),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
    ])
    .card();
