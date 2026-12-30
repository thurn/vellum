// Generated from the card store by `just card header`: notes go below the end marker.
//! Klauth's Will {X}{R}{R}{G}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Breathe Flame — Klauth's Will deals X damage to each creature without flying.
//! • Smash Relics — Destroy up to X target artifacts and/or enchantments.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KlauthsWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::All(&[
                        creature(),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]))),
                    amount: Amount::X,
                },
                &[],
            )
            .costed(ManaCost::NONE, Some("Breathe Flame")),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::up_to_x(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                )],
            )
            .costed(ManaCost::NONE, Some("Smash Relics")),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILL: &str = Card::KlauthsWill;
    const LANDS: &[&str] = &[
        Prop::Vanilla,
        Prop::GreenCreature,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
    ];

    const fn mode(index: u64) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: index })
    }

    const LED: Scenario = Scenario::setup()
        .format(GameFormat::Commander)
        .command_zone(P1, &[Prop::ColorlessCreature])
        .battlefield(P0, LANDS)
        .battlefield(P1, &[Prop::Flier, Prop::Equipment])
        .hand(P0, &[WILL]);

    pub const SCENARIOS: &[Scenario] = &[
        LED.titled("with a commander, X damage spares a flier and X artifacts are destroyed")
            .command_zone(P0, &[])
            .commander(P0, Prop::Vanilla)
            .actions(&[
                ME.casts(WILL),
                mode(0),
                mode(1),
                ME.x(2),
                ME.target_count(1),
                Resolve,
                ME.yes(),
                ME.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Flier, 1),
                THEM.controls(Prop::Equipment, 0),
            ]),
        LED.titled("with the commander in the command zone only one mode is chosen")
            .command_zone(P0, &[Prop::ColorlessCreature])
            .actions(&[
                ME.casts(WILL),
                mode(0),
                ME.x(2),
                Resolve,
                ME.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Equipment, 1),
            ]),
    ];
}
