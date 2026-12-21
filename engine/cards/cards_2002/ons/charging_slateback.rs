// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Slateback {4}{R}
//! Creature — Beast, 4/3
//!
//! This creature can't block.
//! Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft e36bc78cd0ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingSlateback
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{R}")))])
    .card();
