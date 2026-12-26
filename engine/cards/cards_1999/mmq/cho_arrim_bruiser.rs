// Generated from the card store by `just card header`: notes go below the end marker.
//! Cho-Arrim Bruiser {5}{W}
//! Creature — Ogre Rebel, 3/4
//!
//! Whenever this creature attacks, you may tap up to two target creatures.
// End of the generated card header.
// Provisional (unread 80ba74d0c5ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChoArrimBruiser
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
