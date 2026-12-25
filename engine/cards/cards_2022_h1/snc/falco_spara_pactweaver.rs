// Generated from the card store by `just card header`: notes go below the end marker.
//! Falco Spara, Pactweaver {1}{G}{W}{U}
//! Legendary Creature — Bird Demon, 3/3
//!
//! Flying, trample
//! Falco Spara enters with a shield counter on it.
//! You may look at the top card of your library any time.
//! You may cast spells from the top of your library by removing a counter from a creature you
//! control in addition to paying their other costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalcoSparaPactweaver
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopWithParts {
                spells: Filter::Any,
                parts: &[CostPart::remove_any_counter_from(creature())],
            },
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
