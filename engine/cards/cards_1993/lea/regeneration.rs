// Generated from the card store by `just card header`: notes go below the end marker.
//! Regeneration {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! {G}: Regenerate enchanted creature. (The next time that creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regeneration
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AURA: &str = Card::Regeneration;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the enchanted creature survives lethal damage")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[AURA])
            .battlefield(P0, &[BEARS, Card::Forest, Card::Forest, Card::Forest])
            .hand(P1, &[Card::LightningBolt])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                ME.activates(AURA, 1),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(BEARS),
                ME.controls(BEARS, 1),
                ME.controls(AURA, 1),
            ]),
        Scenario::new("only green mana activates it")
            .hand(P0, &[AURA])
            .battlefield(P0, &[BEARS, Card::Forest, Card::Forest, Card::Island])
            .actions(&[ME.casts(AURA), Resolve, ME.can_activate(AURA, false)]),
        Scenario::new("Regeneration's shields do not follow a creature Cloudshift returns")
            .interaction(&[Card::LightningBolt, Card::Cloudshift])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::GrizzlyBears,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .hand(
                P0,
                &[
                    Card::Regeneration,
                    Card::LightningBolt,
                    Card::LightningBolt,
                    Card::LightningBolt,
                    Card::Cloudshift,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::Forest, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::Forest, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::Regeneration),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::Regeneration, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::Regeneration, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::Cloudshift),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GrizzlyBears,
                    count: 1,
                }),
                Action::cast(P0, Card::LightningBolt),
                Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::GrizzlyBears),
                    count: 1,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
            ]),
    ];
}
