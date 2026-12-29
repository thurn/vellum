// Generated from the card store by `just card header`: notes go below the end marker.
//! Alibou, Ancient Witness {3}{R}{W}
//! Legendary Artifact Creature — Golem, 4/5
//!
//! Other artifact creatures you control have haste.
//! Whenever one or more artifact creatures you control attack, Alibou deals X damage to any target
//! and you scry X, where X is the number of tapped artifacts you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    Declared::at_least(1),
);

pub static CARD: CardDef = Printed::AlibouAncientWitness
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&TRIGGER_0)
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::Tapped,
                    ]))),
                },
                Effect::Scry {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::Tapped,
                    ]))),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALIBOU: &str = Card::AlibouAncientWitness;
    const ORNITHOPTER: &str = Card::OrnithopterOfParadise;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Attacking with an artifact creature counts tapped artifacts for damage and scry")
            .interaction(&[ORNITHOPTER])
            .battlefield(P0, &[ALIBOU, ORNITHOPTER])
            .library(P0, &[Card::Plains, Card::Mountain, Card::Forest])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ALIBOU),
                ME.attacks_with(ORNITHOPTER),
                ME.targets_player(THEM),
                ME.tapped(ALIBOU, 1),
                ME.tapped(ORNITHOPTER, 1),
                // Two tapped artifacts (Alibou and Ornithopter) -> deal 2 damage, then scry 2.
                Resolve,
                // Choose 0 cards for the bottom, then order the top card.
                ME.done_picking(),
                ME.chooses(DecisionKind::ChooseObject, Card::Plains),
                stack(0),
                // 2 damage from Alibou's trigger (two tapped artifacts) + 4 combat damage from Alibou.
                THEM.life(14),
            ]),
        Scenario::new("Illegal sole target makes Alibou's trigger not resolve and skip scry")
            .interaction(&[BOLT])
            .battlefield(P0, &[ALIBOU, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[BOLT])
            .library(P0, &[Card::Plains, Card::Mountain, Card::Forest])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ALIBOU),
                ME.targets(Prop::Vanilla),
                ME.casts(BOLT),
                ME.targets(Prop::Vanilla),
                Resolve,
                // Prop::Vanilla died, so Alibou's trigger has no legal target and does not scry.
                Resolve,
                stack(0),
                THEM.controls(Prop::Vanilla, 0),
                THEM.life(20),
            ]),
    ];
}
