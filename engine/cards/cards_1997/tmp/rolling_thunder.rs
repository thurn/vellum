// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Thunder {X}{R}{R}
//! Sorcery
//!
//! Rolling Thunder deals X damage divided as you choose among any number of targets.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollingThunder
    .abilities(&[Ability::spell()
        .target(&TargetSpec {
            up_to_x: true,
            optional: true,
            ..TargetSpec::any_target()
        })
        .effect(&deal_x_divided())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THUNDER: &str = Card::RollingThunder;
    const BEAR: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;
    const FORK: &str = Card::Fork;
    const BASE: Scenario = Scenario::setup().hand(P0, &[THUNDER]);
    const REMOVAL: Scenario = BASE
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                BEAR,
            ],
        )
        .battlefield(P1, &[Card::Island; 6])
        .hand(P1, &[Prop::Removal; 2]);

    const fn share(n: u64) -> Action {
        ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Rolling Thunder splits four damage among three targets")
            .battlefield(P0, &[Card::Mountain; 6])
            .battlefield(P1, &[BEAR, FLIER, Prop::Artifact])
            .actions(&[
                ME.casts(THUNDER),
                ME.x(4),
                ME.target_count(3),
                ME.deciding(DecisionKind::Target, 4),
                ME.targets(BEAR),
                ME.targets(FLIER),
                ME.targets_player(THEM),
                share(2),
                Resolve,
                THEM.has(Zone::Graveyard, BEAR, 1),
                THEM.has(Zone::Graveyard, FLIER, 1),
                THEM.life(19),
            ]),
        BASE.titled("Rolling Thunder has no targets when X is zero")
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[FLIER])
            .actions(&[
                ME.casts(THUNDER),
                ME.x(0),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, THUNDER, 1),
                ME.life(20),
                THEM.life(20),
                THEM.controls(FLIER, 1),
            ]),
        REMOVAL
            .titled("Rolling Thunder keeps the legal target's share")
            .actions(&[
                ME.casts(THUNDER),
                ME.x(3),
                ME.target_count(2),
                ME.targets(BEAR),
                ME.targets_player(THEM),
                share(2),
                THEM.casts(Prop::Removal),
                THEM.targets(BEAR),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, BEAR, 1),
                THEM.life(19),
            ]),
        REMOVAL
            .titled("Rolling Thunder has no legal targets on resolution")
            .actions(&[
                ME.casts(THUNDER),
                ME.x(1),
                ME.target_count(1),
                ME.targets(BEAR),
                THEM.casts(Prop::Removal),
                THEM.targets(BEAR),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, THUNDER, 1),
                ME.has(Zone::Hand, BEAR, 1),
                THEM.life(20),
            ]),
        BASE.titled("A copy of Rolling Thunder keeps the original division")
            .interaction(&[FORK])
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[FLIER])
            .hand(P0, &[THUNDER, FORK])
            .actions(&[
                ME.casts(THUNDER),
                ME.x(3),
                ME.target_count(2),
                ME.targets_player(ME),
                ME.targets_player(THEM),
                share(2),
                ME.casts(FORK),
                Resolve,
                ME.targets_player(ME),
                ME.targets_player(THEM),
                Resolve,
                ME.life(18),
                THEM.life(19),
                Resolve,
                ME.life(16),
                THEM.life(18),
            ]),
    ];
}
