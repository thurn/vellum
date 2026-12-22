// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic of the Hidden Way {4}{U}
//! Creature — Human Monk, 3/2
//!
//! This creature can't be blocked.
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft fd22891fe6a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticOfTheHiddenWay
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
