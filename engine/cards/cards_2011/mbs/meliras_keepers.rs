// Generated from the card store by `just card header`: notes go below the end marker.
//! Melira's Keepers {4}{G}
//! Creature — Human Warrior, 4/4
//!
//! This creature can't have counters put on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MelirasKeepers
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: this(),
            rule: PermanentRule::CantGetAnyCounters,
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEEPERS: &str = Card::MelirasKeepers;
    const FOREST: &str = Card::Forest;
    const SWAMP: &str = Card::Swamp;
    const INFECTION: &str = Card::InstillInfection;
    const PARAGON: &str = Card::BramblewoodParagon;
    const ELF: &str = Card::GlistenerElf;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "Damage from a source with infect has no effect on Melira's Keepers. No -1/-1
        // counters are placed on it, and no damage is marked on it."
        Scenario::new("Damage from a creature with infect puts no counter on it")
            .interaction(&[ELF])
            .battlefield(P0, &[ELF])
            .battlefield(P1, &[KEEPERS])
            .actions(&[
                ME.attacks_with(ELF),
                THEM.chooses(DecisionKind::Blocker, KEEPERS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ELF, 0),
                THEM.counters(KEEPERS, CounterKind::MinusOne, 0),
                THEM.pt(KEEPERS, 4, 4),
            ]),
        Scenario::new("It gets no counter from a spell, and another creature does")
            .interaction(&[INFECTION])
            .hand(P0, &[INFECTION, INFECTION])
            .library(P0, &[SWAMP, SWAMP, SWAMP])
            .battlefield(P0, &[SWAMP; 8])
            .battlefield(P1, &[KEEPERS, Prop::GreenCreature])
            .actions(&[
                ME.casts(INFECTION),
                ME.targets(KEEPERS),
                Resolve,
                THEM.counters(KEEPERS, CounterKind::MinusOne, 0),
                ME.casts(INFECTION),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.counters(Prop::GreenCreature, CounterKind::MinusOne, 1),
            ]),
        // Ruling: "If Melira's Keepers would enter with a counter on it, it simply enters without
        // that counter."
        Scenario::new("It enters without the additional counter that Warriors get")
            .interaction(&[PARAGON])
            .hand(P0, &[KEEPERS])
            .battlefield(P0, &[PARAGON, FOREST, FOREST, FOREST, FOREST, FOREST])
            .actions(&[
                ME.casts(KEEPERS),
                Resolve,
                ME.counters(KEEPERS, CounterKind::PlusOne, 0),
                ME.pt(KEEPERS, 4, 4),
            ]),
    ];
}
