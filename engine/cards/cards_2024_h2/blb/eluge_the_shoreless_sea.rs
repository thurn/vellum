// Generated from the card store by `just card header`: notes go below the end marker.
//! Eluge, the Shoreless Sea {1}{U}{U}{U}
//! Legendary Creature — Elemental Fish, */*
//!
//! Eluge's power and toughness are each equal to the number of Islands you control.
//! Whenever Eluge enters or attacks, put a flood counter on target land. It's an Island in addition
//! to its other types for as long as it has a flood counter on it.
//! The first instant or sorcery spell you cast each turn costs {U} (or {1}) less to cast for each
//! land you control with a flood counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);
static ISLANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Island),
    yours(),
])));
static BLUE_FOR_EACH_FLOODED: (ManaCost, Amount) = (
    mana("{U}"),
    Amount::Count(&permanents(Filter::All(&[
        land(),
        yours(),
        with_counter(CounterKind::Flood),
    ]))),
);

pub static CARD: CardDef = Printed::ElugeTheShorelessSea
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&ISLANDS, &ISLANDS)],
        }),
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Flood, 1),
                modify(
                    target(),
                    &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                        Subtype::Island,
                    ))],
                    Duration::WhileAffectedHas(CounterKind::Flood),
                ),
            ])),
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            instant_or_sorcery(),
            SpellCost::LessManaForEach(&BLUE_FOR_EACH_FLOODED),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
