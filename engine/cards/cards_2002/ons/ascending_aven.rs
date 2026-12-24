// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascending Aven {2}{U}{U}
//! Creature — Bird Soldier, 3/2
//!
//! Flying
//! This creature can block only creatures with flying.
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread e3d516c61e06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendingAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
