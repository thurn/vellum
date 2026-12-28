// Generated from the card store by `just card header`: notes go below the end marker.
//! Yosei, the Morning Star {4}{W}{W}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying
//! When Yosei dies, target player skips their next untap step. Tap up to five target permanents
//! that player controls.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YoseiTheMorningStar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(5, TargetKind::Permanent, Filter::Any).controlled_with_target(0),
        ])
        .effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipUntapStep(
                target_player(),
            ))),
            Effect::Tap(nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DYING: Scenario = Scenario::new("Yosei dies")
        .interaction(&[Card::Murder])
        .hand(P0, &[Card::Murder]);
    const COPIED: Scenario = DYING.interaction(&[Card::Murder, Card::LithoformEngine]);
    const S: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        DYING
            .titled("the player's targets are tapped and stay so through their next turn")
            .battlefield(P0, &[Card::YoseiTheMorningStar, S, S, S])
            .battlefield(P1, &[Prop::Flier, Card::Island, Card::Forest])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Card::YoseiTheMorningStar),
                Resolve,
                ME.targets_player(THEM),
                ME.target_count(2),
                ME.targets(Prop::Flier),
                ME.targets(Card::Island),
                Resolve,
                THEM.tapped(Prop::Flier, 1),
                THEM.tapped(Card::Island, 1),
                THEM.tapped(Card::Forest, 0),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(Prop::Flier, 1),
                THEM.tapped(Card::Island, 1),
            ]),
        COPIED
            .titled("a copy moves to a player with a permanent for each target")
            .battlefield(
                P0,
                &[
                    Card::YoseiTheMorningStar,
                    Card::LithoformEngine,
                    S,
                    S,
                    S,
                    Card::Forest,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::Murder),
                Resolve,
                ME.targets_player(ME),
                ME.target_count(2),
                ME.targets(Card::Forest),
                ME.targets(Card::Mountain),
                ME.activates(Card::LithoformEngine, 0),
                Resolve,
                ME.targets_player(THEM),
                // The two Islands are alike, so nothing asks which each target becomes.
                Resolve,
                THEM.tapped(Card::Island, 2),
            ]),
        // P1 controls one permanent for the two targets, so the copy can't move there.
        COPIED
            .titled("a copy can't move to a player with too few permanents")
            .battlefield(
                P0,
                &[
                    Card::YoseiTheMorningStar,
                    Card::LithoformEngine,
                    S,
                    S,
                    S,
                    Card::Forest,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Card::YoseiTheMorningStar),
                Resolve,
                ME.targets_player(ME),
                ME.target_count(2),
                ME.targets(Card::Forest),
                ME.targets(Card::Mountain),
                ME.activates(Card::LithoformEngine, 0),
                Resolve,
                ME.targets(S),
                ME.targets(S),
                Resolve,
                THEM.tapped(Prop::Flier, 0),
            ]),
    ];
}
