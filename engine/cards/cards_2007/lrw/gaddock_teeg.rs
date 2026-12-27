// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaddock Teeg {G}{W}
//! Legendary Creature — Kithkin Advisor, 2/2
//!
//! Noncreature spells with mana value 4 or greater can't be cast.
//! Noncreature spells with {X} in their mana costs can't be cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Mana value 4 or greater", said as not 3 or less: a casting prohibition may compare a mana
/// value only that way. A larger X can't let a spell past the rule, since the other ability
/// stops every spell with {X}.
const AT_MOST_THREE: Filter = mana_value_at_most(3);

pub static CARD: CardDef = Printed::GaddockTeeg
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&AT_MOST_THREE),
            ])),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::ManaCostHasX,
            ])),
            when: When::Never,
        }),
    ])
    .card();
