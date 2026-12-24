// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazardous Conditions {2}{B}{G}
//! Sorcery
//!
//! Creatures with no counters on them get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread c6cd0f00c2eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazardousConditions
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&with_any_counter()),
        ])),
        &[Modification::ModifyPt(-2, -2)],
        Duration::EndOfTurn,
    ))])
    .card();
