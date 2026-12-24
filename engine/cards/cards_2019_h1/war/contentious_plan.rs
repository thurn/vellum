// Generated from the card store by `just card header`: notes go below the end marker.
//! Contentious Plan {1}{U}
//! Sorcery
//!
//! Proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 2427415eba76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContentiousPlan
    .abilities(&[Ability::spell().effect(&sequence(&[Effect::Proliferate, draw(you(), 1)]))])
    .card();
