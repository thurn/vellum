// Generated from the card store by `just card header`: notes go below the end marker.
//! Unite the Coalition {2}{W}{U}{B}{R}{G}
//! Instant
//!
//! Choose five. You may choose the same mode more than once.
//! • Target permanent phases out.
//! • Target player draws a card.
//! • Exile target player's graveyard.
//! • Unite the Coalition deals 2 damage to any target.
//! • Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UniteTheCoalition
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(5),
            &[
                Mode::new(&phase_out(target()), &[TargetSpec::permanent(Filter::Any)]),
                Mode::new(
                    &Effect::Draw {
                        player: target_player(),
                        count: Amount::Fixed(1),
                    },
                    &[TargetSpec::player()],
                ),
                Mode::new(
                    &exile(graveyard_of(&target_player())),
                    &[TargetSpec::player()],
                ),
                Mode::new(&deal_damage_to_any_target(2), &[TargetSpec::any_target()]),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(
                        Types::ARTIFACT.union(Types::ENCHANTMENT),
                    ))],
                ),
            ],
        )
        .repeating(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Repeated draws and damage take separate targets")
            .hand(P0, &[Card::UniteTheCoalition])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Card::Ornithopter])
            .library(P0, &[Card::Plains, Card::Island, Card::Swamp])
            .actions(&[
                ME.casts(Card::UniteTheCoalition),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 4 }),
                ME.targets_player(ME),
                ME.targets_player(ME),
                ME.targets_player(THEM),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                THEM.life(18),
                THEM.has(Zone::Graveyard, Card::Ornithopter, 1),
            ]),
        Scenario::new("A creature that left does not stop the other modes")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::UniteTheCoalition])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Card::Mountain, Prop::Vanilla])
            .hand(P1, &[Card::LightningBolt])
            .graveyard(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(Card::UniteTheCoalition),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.targets(Prop::Vanilla),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Prop::Vanilla),
                Resolve,
                THEM.life(14),
                THEM.has(Zone::Graveyard, Card::Swamp, 0),
            ]),
    ];
}
