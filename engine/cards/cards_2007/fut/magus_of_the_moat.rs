// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Moat {2}{W}{W}
//! Creature — Human Wizard, 0/3
//!
//! Creatures without flying can't attack.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheMoat
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            unless_defender_controls: None,
        },
        when: When::Never,
    })])
    .card();
