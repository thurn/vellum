// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorjaw Oni {3}{B}
//! Creature — Demon Spirit, 4/5
//!
//! Black creatures can't block.
// End of the generated card header.
// Provisional (unread dedaaba88038, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorjawOni
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ]))),
        when: When::Never,
    })])
    .card();
