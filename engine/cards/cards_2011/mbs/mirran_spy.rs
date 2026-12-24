// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Spy {2}{U}
//! Creature — Drone, 1/3
//!
//! Flying
//! Whenever you cast an artifact spell, you may untap target creature.
// End of the generated card header.
// Provisional (unread 71925822f0ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirranSpy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .target(&TargetSpec::creature())
    .effect(&may(you(), &Effect::Untap(target())))])
    .card();
