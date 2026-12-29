// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of Greed {3}
//! Artifact
//!
//! Whenever a player plays a land, that player draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::HornOfGreed
    .abilities(&[Ability::triggered(
        &Trigger::of(TriggerEvent::PlaysLand, Subject::A(Filter::Any)).whose(Players::EachPlayer),
    )
    .effect(&draw(Players::ThatPlayer, 1))])
    .card();
