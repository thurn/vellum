// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzix of the Izmagnus {2}{U}{R}
//! Legendary Creature — Goblin Wizard, 2/2
//!
//! Whenever you cast an instant or sorcery spell with mana value greater than the number of
//! experience counters you have, you get an experience counter.
//! Instant and sorcery spells you cast cost {1} less to cast for each experience counter you have.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);

pub static CARD: CardDef = Printed::MizzixOfTheIzmagnus
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::MoreThan,
                    StatValue::Amount(&EXPERIENCE),
                ),
            ]),
        ))
        .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::LessBy(&EXPERIENCE),
        )),
    ])
    .card();
