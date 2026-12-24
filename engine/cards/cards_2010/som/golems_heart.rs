// Generated from the card store by `just card header`: notes go below the end marker.
//! Golem's Heart {2}
//! Artifact
//!
//! Whenever a player casts an artifact spell, you may gain 1 life.
// End of the generated card header.
// Provisional (unread e688ee0a7d9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolemsHeart
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
