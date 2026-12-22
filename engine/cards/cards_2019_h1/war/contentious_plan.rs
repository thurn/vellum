// Generated from the card store by `just card header`: notes go below the end marker.
//! Contentious Plan {1}{U}
//! Sorcery
//!
//! Proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
//! Draw a card.
// End of the generated card header.
// Phase draft 2427415eba76: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContentiousPlan
    .abilities(&[Ability::spell().effect(&sequence(&[Effect::Proliferate, draw(you(), 1)]))])
    .card();
