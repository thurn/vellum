// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Racketeer {3}{R}
//! Creature — Goblin Rogue, 4/2
//!
//! Whenever this creature attacks, you may goad target creature defending player controls. (Until
//! your next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRacketeer
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&may(you(), &goad(target())))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RACKETEER: &str = Card::GoblinRacketeer;

    pub const SCENARIOS: &[Scenario] = &[
        // Only a player who isn't defending has a creature, so the ability has no target.
        Scenario::new("Goblin Racketeer can't goad a creature of a player it isn't attacking")
            .seats(3)
            .battlefield(P0, &[RACKETEER])
            .battlefield(P2, &[Prop::Vanilla])
            .library(P0, &[Card::Mountain; 2])
            .library(P1, &[Card::Mountain; 2])
            .library(P2, &[Card::Mountain; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RACKETEER),
                Player(P0).answers(
                    DecisionKind::AttackTarget,
                    Pick::Player { player: P1 },
                ),
                stack(0),
            ]),
    ];
}
