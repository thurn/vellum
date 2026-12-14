// Generated from the card store by `just card header`: notes go below the end marker.
//! Farewell {4}{W}{W}
//! Sorcery
//!
//! Choose one or more —
//! • Exile all artifacts.
//! • Exile all creatures.
//! • Exile all enchantments.
//! • Exile all graveyards.
// End of the generated card header.

use crate::prelude::*;

/// "Exile all [kind]" on the battlefield.
const fn exile_all(types: Types) -> Effect {
    exile(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(types),
    })
}

pub static CARD: CardDef = Printed::Farewell
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 4),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&exile_all(Types::ARTIFACT), &[]),
            Mode::new(&exile_all(Types::CREATURE), &[]),
            Mode::new(&exile_all(Types::ENCHANTMENT), &[]),
            Mode::new(
                &exile(Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Any,
                }),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::Farewell;
    const ARTIFACT_CREATURE: &str = Card::ThoughtMonitor;
    const CREATURE: &str = Prop::GreenWhiteCreature;
    const ARTIFACT: &str = Prop::Artifact;
    const LANDS: &[&str] = &[Card::Plains; 6];

    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, LANDS)
        .battlefield(P1, &[ARTIFACT, CREATURE]);

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Farewell can exile creatures only")
            .actions(&[
                ME.casts(SPELL),
                mode(1),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                THEM.controls(CREATURE, 0),
                THEM.controls(ARTIFACT, 1),
            ]),
        BASE.titled("Farewell exiles artifacts, creatures, enchantments and graveyards")
            .graveyard(P1, &[Card::Island])
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                mode(1),
                mode(2),
                mode(3),
                Resolve,
                THEM.controls(CREATURE, 0),
                THEM.controls(ARTIFACT, 0),
                THEM.has(Zone::Graveyard, Card::Island, 0),
                THEM.has(Zone::Exile, Card::Island, 1),
            ]),
        // Modes resolve in printed order whatever order they were picked in, so the creature
        // exiled by the second mode is not in a graveyard for the fourth mode to exile.
        BASE.titled("Modes picked graveyards then creatures resolve creatures first")
            .actions(&[
                ME.casts(SPELL),
                mode(3),
                mode(1),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                THEM.controls(CREATURE, 0),
                THEM.has(Zone::Exile, CREATURE, 1),
            ]),
        BASE.titled("An artifact creature is exiled once by either of the first two modes")
            .interaction(&[ARTIFACT_CREATURE])
            .battlefield(P1, &[ARTIFACT_CREATURE])
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                mode(1),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                THEM.controls(ARTIFACT_CREATURE, 0),
                THEM.has(Zone::Exile, ARTIFACT_CREATURE, 1),
            ]),
    ];
}
