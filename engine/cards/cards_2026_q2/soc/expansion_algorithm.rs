// Generated from the card store by `just card header`: notes go below the end marker.
//! Expansion Algorithm {X}{U}{U}
//! Sorcery
//!
//! Proliferate X times. (To proliferate, choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 8201d1b98bd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpansionAlgorithm
    .abilities(&[Ability::spell().effect(&do_times(&Amount::X, &Effect::Proliferate))])
    .card();
