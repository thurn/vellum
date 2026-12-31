// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornscape Battlemage {2}{G}
//! Creature — Elf Wizard, 2/2
//!
//! Kicker {R} and/or {W} (You may pay an additional {R} and/or {W} as you cast this spell.)
//! When this creature enters, if it was kicked with its {R} kicker, it deals 2 damage to any
//! target.
//! When this creature enters, if it was kicked with its {W} kicker, destroy target artifact.
// End of the generated card header.

use crate::prelude::*;

/// Implemented to test two distinct kicker costs (`CastingKind::Kicker` and
/// `CastingKind::SecondKicker`) across Vellum, `XMage`, and Forge.
pub static CARD: CardDef = Printed::ThornscapeBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{R}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{W}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BATTLEMAGE: &str = Card::ThornscapeBattlemage;
    const THOPTER: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A cast trigger sees that a two-kicker creature was kicked")
            .interaction(&["Hallar, the Firefletcher"])
            .seed(0)
            .battlefield(
                P0,
                &[
                    "Forest",
                    "Forest",
                    "Forest",
                    "Mountain",
                    "Hallar, the Firefletcher",
                ],
            )
            .hand(P0, &["Thornscape Battlemage"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: "Thornscape Battlemage",
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Hallar, the Firefletcher",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
        Scenario::new("Thornscape Battlemage allows its artifact target to regenerate")
            .hand(P0, &[BATTLEMAGE])
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Plains],
            )
            .battlefield(P1, &[THOPTER, Card::Plains])
            .hand(P1, &[Prop::Regeneration])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: BATTLEMAGE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(1),
                },
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Regeneration),
                THEM.targets(THOPTER),
                Resolve,
                THEM.controls(THOPTER, 1),
                THEM.tapped(THOPTER, 1),
            ]),
        Scenario::new("Double-kicked Thornscape Battlemage does not trigger on a later creature")
            .hand(P0, &[BATTLEMAGE, Prop::Vanilla])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Artifact, THOPTER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: BATTLEMAGE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0).with(1),
                },
                Resolve,
                Action::order_trigger(P0, BATTLEMAGE, 1),
                ME.targets(Prop::Artifact),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(THOPTER, 1),
            ]),
    ];
}
