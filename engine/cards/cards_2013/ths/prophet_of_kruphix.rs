// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophet of Kruphix {3}{G}{U}
//! Creature — Human Wizard, 2/3
//!
//! Untap all creatures and lands you control during each other player's untap step.
//! You may cast creature spells as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Untap all creatures and lands you control during each other player's untap step."
static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
            Filter::Whose(&Players::You),
        ])),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ProphetOfKruphix
    .abilities(&[
        Ability::rule_change(&UNTAPS),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
            when: When::AsInstant,
        }),
    ])
    .card();
