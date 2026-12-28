// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen Mother Ramonda {3}{W}{W}
//! Legendary Creature — Human Noble, 3/5
//!
//! When Queen Mother Ramonda enters, you become the monarch.
//! As long as you're the monarch, creatures with power 2 or less can't attack you.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PlayerDesignation;

static WEAK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYou(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        power_at_most(2),
    ]))),
    when: When::Never,
};

pub static CARD: CardDef = Printed::QueenMotherRamonda
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::rule_change(&WEAK)
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
