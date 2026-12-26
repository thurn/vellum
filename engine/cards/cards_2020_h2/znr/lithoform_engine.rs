// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithoform Engine {4}
//! Legendary Artifact
//!
//! {2}, {T}: Copy target activated or triggered ability you control. You may choose new targets for
//! the copy.
//! {3}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the
//! copy.
//! {4}, {T}: Copy target permanent spell you control. (The copy becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOU_CONTROL: Filter = Filter::Whose(&Players::You);

pub static CARD: CardDef = Printed::LithoformEngine
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Ability, YOU_CONTROL))
            .effect(&copy_spell(target())),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), YOU_CONTROL]),
            ))
            .effect(&copy_spell(target())),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[Filter::Types(Types::PERMANENT), YOU_CONTROL]),
            ))
            .effect(&copy_spell_keeping_targets(target())),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop]),
        Wording::of(1).joined(&[Join::Stop]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENGINE: &str = Card::LithoformEngine;
    const COMPANION: &str = Card::SpiritedCompanion;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lithoform Engine copies a triggered ability")
            .interaction(&[COMPANION])
            .battlefield(
                P0,
                &[
                    ENGINE,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[COMPANION])
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(COMPANION),
                Resolve,
                ME.activates(ENGINE, 0),
                Resolve,
                stack(2),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 2),
            ]),
        Scenario::new("Lithoform Engine copies a sorcery and can change its target")
            .battlefield(
                P0,
                &[
                    ENGINE,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .hand(P0, &[Prop::Sorcery])
            .library(P1, &[Card::Forest])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::GreenCreature),
                ME.activates(ENGINE, 1),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Lithoform Engine copies a permanent spell as a token")
            .battlefield(
                P0,
                &[
                    ENGINE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                ME.activates(ENGINE, 2),
                Resolve,
                Resolve,
                ME.token_pt(Prop::Vanilla, 2, 1),
                Resolve,
                ME.controls(Prop::Vanilla, 2),
            ]),
    ];
}
