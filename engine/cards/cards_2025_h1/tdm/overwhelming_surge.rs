// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Surge {2}{R}
//! Instant
//!
//! Choose one or both —
//! • Overwhelming Surge deals 3 damage to target creature.
//! • Destroy target noncreature artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingSurge
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    noncreature(),
                ]))],
            ),
        ],
        spree: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::OverwhelmingSurge;
    const UNSUMMON: &str = Card::Unsummon;
    const ARTIFACT: &str = Prop::Artifact;
    const CREATURE: &str = Prop::GreenWhiteCreature;
    const LANDS: &[&str] = &[Card::Mountain; 3];

    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, LANDS)
        .battlefield(P1, &[ARTIFACT, CREATURE]);

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Overwhelming Surge kills a 3/3 and destroys an artifact")
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                mode(1),
                Resolve,
                THEM.controls(CREATURE, 0),
                THEM.controls(ARTIFACT, 0),
            ]),
        BASE.titled("Overwhelming Surge can choose only the artifact")
            .actions(&[
                ME.casts(SPELL),
                mode(1),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                THEM.controls(CREATURE, 1),
                THEM.controls(ARTIFACT, 0),
            ]),
        BASE.titled("With no artifact, Overwhelming Surge can only damage the creature")
            .battlefield(P1, &[CREATURE])
            .actions(&[ME.casts(SPELL), Resolve, THEM.controls(CREATURE, 0)]),
        BASE.titled("With no creature, Overwhelming Surge destroys the artifact alone")
            .battlefield(P1, &[ARTIFACT])
            .actions(&[ME.casts(SPELL), Resolve, THEM.controls(ARTIFACT, 0)]),
        // The creature mode's target is illegal as the spell resolves, so that mode does
        // nothing, and the artifact mode still happens.
        BASE.titled("Overwhelming Surge destroys the artifact after its creature is bounced")
            .interaction(&[UNSUMMON])
            .battlefield(P1, &[Card::Island, ARTIFACT, CREATURE])
            .hand(P1, &[UNSUMMON])
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                mode(1),
                THEM.casts(UNSUMMON),
                Resolve,
                THEM.has(Zone::Hand, CREATURE, 1),
                THEM.controls(ARTIFACT, 0),
            ]),
    ];
}
