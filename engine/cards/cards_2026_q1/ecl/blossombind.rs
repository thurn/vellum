// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossombind {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature can't become untapped and can't have counters put on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blossombind
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantUntap(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::AttachedTo,
                rule: PermanentRule::CantGetAnyCounters,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLOSSOMBIND: &str = Card::Blossombind;
    const ROT: &str = Card::BlightRot;
    const CREATURE: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Blossombind taps the enchanted creature, keeps it tapped, and prevents counters",
    )
    .interaction(&[ROT])
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .hand(P0, &[BLOSSOMBIND, ROT])
    .battlefield(P1, &[CREATURE])
    .actions(&[
        ME.casts(BLOSSOMBIND),
        Resolve,
        Resolve,
        THEM.tapped(CREATURE, 1),
        ME.casts(ROT),
        Resolve,
        THEM.controls(CREATURE, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.tapped(CREATURE, 1),
    ])];
}
