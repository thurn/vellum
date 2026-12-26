// Generated from the card store by `just card header`: notes go below the end marker.
//! The Magic Mirror {6}{U}{U}{U}
//! Legendary Artifact
//!
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
//! You have no maximum hand size.
//! At the beginning of your upkeep, put a knowledge counter on The Magic Mirror, then draw a card
//! for each knowledge counter on The Magic Mirror.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMagicMirror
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
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Knowledge, 1),
            Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Knowledge),
            },
        ])),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
