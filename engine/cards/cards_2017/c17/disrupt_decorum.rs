// Generated from the card store by `just card header`: notes go below the end marker.
//! Disrupt Decorum {2}{R}{R}
//! Sorcery
//!
//! Goad all creatures you don't control. (Until your next turn, those creatures attack each combat
//! if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (unread 1631269e319a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptDecorum
    .abilities(&[Ability::spell().effect(&goad(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Whose(&Players::You)),
    ]))))])
    .card();
