// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Grass {G}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Black creatures can't attack you.
//! Nonblack creatures can't attack you unless their controller pays {2} for each creature they
//! control that's attacking you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElephantGrass
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYou(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]))),
            when: When::Never,
        }),
        // Black creatures can't attack you at all, so this cost only ever falls on the others.
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCost(ManaCost::generic(2)),
            when: When::AsUsual,
        }),
    ])
    .card();
