// Generated from the card store by `just card header`: notes go below the end marker.
//! Gudul Lurker {U}
//! Creature — Salamander, 1/1
//!
//! This creature can't be blocked.
//! Megamorph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread b08860bcd5e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GudulLurker
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{U}")))])
    .card();
