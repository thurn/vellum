// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidar Kondo of Jamuraa {2}{G}{W}
//! Legendary Creature — Human Knight, 2/5
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! Creatures your opponents control without flying or reach can't block creatures with power 2 or
//! less.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidarKondoOfJamuraa
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Not(&Filter::AnyOf(&[
                        Filter::Keywords(Keywords::FLYING),
                        Filter::Keywords(Keywords::REACH),
                    ])),
                ])),
                attackers: &Filter::Not(&power_at_most(2)),
            },
            when: When::AsUsual,
        }),
        Ability::commander_keyword(CommanderKeyword::Partner),
        Ability::flanking(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
