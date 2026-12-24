// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Green Dragon {3}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! This creature can't attack unless defending player controls a creature with flying.
// End of the generated card header.
// Provisional (unread ef366fe497a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingGreenDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])),
        },
        when: When::Never,
    })])
    .card();
