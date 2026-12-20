// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Spy {2}{U}
//! Creature — Drone, 1/3
//!
//! Flying
//! Whenever you cast an artifact spell, you may untap target creature.
// End of the generated card header.
// Phase draft 71925822f0ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
