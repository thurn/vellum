// Generated from the card store by `just card header`: notes go below the end marker.
//! Grenzo's Ruffians {2}{R}{R}
//! Creature — Goblin, 2/2
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Whenever this creature deals combat damage to an opponent, it deals that much damage to each
//! other opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other opponent": every one but the opponent dealt combat damage.
const OTHER_OPPONENTS: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::GrenzosRuffians
    .abilities(&[
        Ability::MELEE,
        Ability::triggered(
            &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Players(OTHER_OPPONENTS),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RUFFIANS: &str = Card::GrenzosRuffians;

    pub const SCENARIOS: &[Scenario] = &[
        // Melee makes it 3/3 for the one opponent attacked. The player it damaged takes no
        // more, you take none, and the third player takes the same 3.
        Scenario::new("Grenzo's Ruffians damage each other opponent")
            .seats(3)
            .battlefield(P0, &[RUFFIANS])
            .library(P0, &[Card::Mountain; 2])
            .library(P1, &[Card::Mountain; 2])
            .library(P2, &[Card::Mountain; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RUFFIANS),
                Player(P0).answers(
                    DecisionKind::AttackTarget,
                    Pick::Player { player: P1 },
                ),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(17),
                Player(P2).life(17),
                ME.life(20),
            ]),
    ];
}
