// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Terror {6}{U}
//! Creature — Serpent, 5/5
//!
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianTerror
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            ))),
        ))
        .on_the_stack(),
        Ability::ward(Cost::mana(mana("{2}"))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
