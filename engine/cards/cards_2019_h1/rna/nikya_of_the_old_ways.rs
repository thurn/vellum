// Generated from the card store by `just card header`: notes go below the end marker.
//! Nikya of the Old Ways {3}{R}{G}
//! Legendary Creature — Centaur Druid, 5/5
//!
//! You can't cast noncreature spells.
//! Whenever you tap a land for mana, add one mana of any type that land produced.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NikyaOfTheOldWays
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
            when: When::Never,
        }),
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Types(Types::LAND)),
            Added::TypeProduced,
        )),
    ])
    .card();
