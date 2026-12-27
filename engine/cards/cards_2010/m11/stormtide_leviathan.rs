// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormtide Leviathan {5}{U}{U}{U}
//! Creature — Leviathan, 8/8
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! All lands are Islands in addition to their other types.
//! Creatures without flying or islandwalk can't attack.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormtideLeviathan
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(land()),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Island)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::AnyOf(&[
                    Filter::Keywords(Keywords::FLYING),
                    Filter::Keywords(Keywords::ISLANDWALK),
                ])),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
