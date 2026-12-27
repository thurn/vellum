// Generated from the card store by `just card header`: notes go below the end marker.
//! Glass Asp {1}{G}{G}
//! Creature — Snake, 2/1
//!
//! Whenever this creature deals combat damage to a player, that player loses 2 life at the
//! beginning of their next draw step unless they pay {2} before that step.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlassAsp
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&delay_about(1, Players::ThatPlayer)),
        Ability::triggered(
            &Trigger::step(TurnStep::Draw, Players::ThatPlayer)
                .next()
                .cancelable_by(mana("{2}")),
        )
        .effect(&lose_life(Players::ThatPlayer, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASP: &str = Card::GlassAsp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The damaged player loses 2 life at their next draw step")
            .battlefield(P0, &[ASP])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.attacks_with(ASP),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                THEM.life(18),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Draw,
                },
                Resolve,
                THEM.life(16),
            ]),
        Scenario::new("Paying {2} before that draw step stops the life loss")
            .battlefield(P0, &[ASP])
            .battlefield(P1, &[Card::Island, Card::Island])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.attacks_with(ASP),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                THEM.pays_to_stop(ASP),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                THEM.life(18),
            ]),
    ];
}
