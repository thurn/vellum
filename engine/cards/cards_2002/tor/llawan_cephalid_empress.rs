// Generated from the card store by `just card header`: notes go below the end marker.
//! Llawan, Cephalid Empress {3}{U}
//! Legendary Creature — Octopus Noble, 2/3
//!
//! When Llawan enters, return all blue creatures your opponents control to their owners' hands.
//! Your opponents can't cast blue creature spells.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlawanCephalidEmpress
    .abilities(&[
        when_enters(&return_to_hand(permanents(Filter::All(&[
            creature(),
            Filter::Colors(Colors::BLUE),
            Filter::Whose(&Players::EachOpponent),
        ])))),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::All(&[creature(), Filter::Colors(Colors::BLUE)])),
            when: When::Never,
        }),
    ])
    .card();
