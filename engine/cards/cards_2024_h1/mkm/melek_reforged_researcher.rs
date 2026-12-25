// Generated from the card store by `just card header`: notes go below the end marker.
//! Melek, Reforged Researcher {3}{U}{R}
//! Legendary Creature — Weird Detective, */*
//!
//! Melek's power and toughness are each equal to twice the number of instant and sorcery cards in
//! your graveyard.
//! The first instant or sorcery spell you cast each turn costs {3} less to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MelekReforgedResearcher
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Times(
                    2,
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                ),
                &Amount::Times(
                    2,
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                ),
            )],
        }),
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::Less(3),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
