// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Gambit {3}{U/P}
//! Sorcery
//!
//! ({U/P} can be paid with either {U} or 2 life.)
//! Draw two cards, then proliferate. (Choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 34fc4fa7bb44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsGambit
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), Effect::Proliferate]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
