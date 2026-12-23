// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Subordinate {2}{B}
//! Creature — Zombie, 3/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, each
//! opponent loses 3 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalSubordinate
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&YOU_CONTROL_YOUR_COMMANDER)
            .effect(&lose_life(each_opponent(), 3))
            .lieutenant(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUBORDINATE: &str = Card::LoyalSubordinate;
    const MINE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::GreenCreature;
    const THEIRS: &str = Prop::Flier;

    /// A three-seat Commander game in P0's first main phase, with Loyal Subordinate on P0's
    /// side and P0's two commanders in the command zone.
    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[MINE, OTHER])
        .command_zone(P1, &[THEIRS])
        .command_zone(P2, &[THEIRS])
        .battlefield(P0, &[SUBORDINATE, Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        // CR 702.124e: "If an effect refers to your commander while you have two commanders, it
        // refers to either one."
        POD.titled("controlling one of two commanders is controlling your commander")
            .actions(&[
                ME.casts(MINE),
                Resolve,
                ME.has(Zone::Command, OTHER, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.life(37),
                Player(P2).life(37),
                ME.life(40),
            ]),
        POD.titled("commanders in the command zone are not controlled")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(0),
                THEM.life(40),
                Player(P2).life(40),
            ]),
    ];
}
