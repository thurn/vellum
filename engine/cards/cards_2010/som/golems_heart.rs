// Generated from the card store by `just card header`: notes go below the end marker.
//! Golem's Heart {2}
//! Artifact
//!
//! Whenever a player casts an artifact spell, you may gain 1 life.
// End of the generated card header.
// Phase draft e688ee0a7d9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolemsHeart
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
