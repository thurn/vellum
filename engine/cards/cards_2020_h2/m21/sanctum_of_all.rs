// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of All {W}{U}{B}{R}{G}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, you may search your library and/or graveyard for a Shrine card
//! and put it onto the battlefield. If you search your library this way, shuffle.
//! If a triggered ability of another Shrine you control triggers while you control six or more
//! Shrines, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHRINE: Filter = Filter::Subtype(Subtype::Shrine);
const YOUR_SHRINES: Filter = Filter::All(&[Filter::Whose(&Players::You), SHRINE]);

pub static CARD: CardDef = Printed::SanctumOfAll
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: SHRINE,
                count: Amount::Fixed(1),
                found: Found::OntoBattlefield,
                either: true,
            },
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(YOUR_SHRINES),
                cause: TriggerCause::Any,
                spells: false,
                another: true,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(YOUR_SHRINES)),
            Comparison::AtLeast,
            Amount::Fixed(6),
        )),
    ])
    .card();
