// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Melee {4}{U}
//! Enchantment
//!
//! Instant and sorcery spells cost {2} less to cast.
// End of the generated card header.
// Provisional (unread c5abf0a6f956, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneMelee
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        SpellCost::Less(2),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testonbattlefield")
        .titled("Arcane Melee reduces the cost of an instant or sorcery spell")
        .interaction(&["Flow of Ideas"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &["Island", "Island", "Island", "Island", "Arcane Melee"],
        )
        .hand(P0, &["Flow of Ideas"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Flow of Ideas"),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 4,
            }),
        ])];
}
