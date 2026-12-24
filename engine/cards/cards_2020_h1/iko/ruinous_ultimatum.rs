// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Ultimatum {R}{R}{W}{W}{W}{B}{B}
//! Sorcery
//!
//! Destroy all nonland permanents your opponents control.
// End of the generated card header.
// Provisional (unread 412796130753, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousUltimatum
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Whose(&Players::EachOpponent),
    ]))))])
    .card();
